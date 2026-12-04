//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `house_hash_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83073f3017bec0aa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x15 = [[0u8; 32]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z1; 3];
	let mut x12 = Z2;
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
		x11 = id6cb6480bc2e3961(l, lid0, live, arg1, arg0, arg2);
		let t11 = idb16c44b2d552bb4(l, lid0, live, x11);
		let t12 = splat(t11);
		let t13: R<1> = R([vcgeq_u32(t0[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(x11 as usize as u64);
			let t16 = Z1;
			let t17 = ida10d64194e4ab8c(l, lid0, live, t15, t0, t16);
			let t18: R<1> = R([t17[0]]);
			let t19 = splat64(arg0 as usize as u64);
			x12 = i46ba30499d95dd4a(l, lid0, live, t19, t18);
			let t20 = addrs_w(x12, live);
			let t21 = splat64(x11 as usize as u64);
			let t22 = splat(1u32);
			let t23 = ida10d64194e4ab8c(l, lid0, live, t21, t0, t22);
			x13 = R([t23[0]]);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(2u32);
			let t26 = ida10d64194e4ab8c(l, lid0, live, t24, t0, t25);
			x14 = R([t26[0]]);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t27[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words1(t29);
			stj_u32(live, t28, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words1(t29);
			stj_u32(live, t31, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words1(t29);
			stj_u32(live, t33, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words1(t29);
			stj_u32(live, t35, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words1(t29);
			stj_u32(live, t37, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words1(t29);
			stj_u32(live, t39, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words1(t29);
			stj_u32(live, t41, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words1(t29);
			stj_u32(live, t43, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46: R<1> = R([vaddq_u32(x14[0], t45[0])]);
			let t47 = splat(63u32);
			let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
			x16 = R([vshlq_u32(t48[0], vdupq_n_s32(-6))]);
			x17 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x17);
				let t51: R<1> = R([vcltq_u32(t50[0], x16[0])]);
				t49 = R([vandq_u32(t49[0], t51[0])]);
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
					let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						i59dc9adfdeb03ac8(l, lid0, t57, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x17);
					}
				} else {
					ieac529df256aa0ed(l, lid0, t49, x15.as_mut_ptr() as *const u8, 0u32, x12, x13, x14, x17);
				}
				let t58: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t59 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = 0u32;
			loop {
				if !(x19 < 8u32) { break; }
				x20 = 0u32;
				loop {
					if !(x20 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<1> = R([vshlq_u32(t61[0], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x20)) & 31) as i32)))]);
					let t63: R<1> = R([vandq_u32(t62[0], vdupq_n_u32(255))]);
					let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x19)).wrapping_add(x20)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
					let t65 = words1(t64);
					stj_u8(live, t63, |j| (x18 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x20;
					x20 = x20.wrapping_add(1u32);
				}
				let t67 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
}

/// `runs_sign`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i831f1dd950df02ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `wave_semi_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8322c2a3faed9bfc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z1; 2];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i566f639857e32893(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 3u32);
		let t12 = splat(4294967295u32);
		let t13: R<1> = R([vceqq_u32(x13[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i556270d6317fc0ac(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i1cf46c225a00a163(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 3u32);
			let t22 = splat(805306368u32);
			let t23: R<1> = R([vorrq_u32(t22[0], x15[0])]);
			let t24 = splat64(x12 as usize as u64);
			let t25 = splat(3u32);
			let t26 = i5eb6b67aede8ef98(l, lid0, live, t24, t0, t25);
			let t27 = words1(t26);
			stj_u32(live, t23, |j| (x12 as *mut u8).add(t27[j] as usize * 1));
		}
	}
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i832571e07e236597(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = i17d75b1609337e35(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `ch_fn_f`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8325e7d25dbae902(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(1u32);
	let t2 = ifd3afb788f5e3f41(l, lid0, live, t0, x1, t1);
	let t3 = splat(255u32);
	res = R([vandq_u32(t2[0], t3[0])]);
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i834f346c3d6670a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 200]; 8] {
	let mut x2 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 200));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(140u64 as usize) as *mut u8).add(t2[j] as usize * 200));
	let t3 = splat(4294967295u32);
	let t4 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(144u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(148u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = Z1;
	let t7 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	let t8 = splat(2u32);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(152u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(156u64 as usize) as *mut u8).add(t10[j] as usize * 200));
	let t11 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(160u64 as usize) as *mut u8).add(t11[j] as usize * 200));
	let t12 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(164u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(168u64 as usize) as *mut u8).add(t13[j] as usize * 200));
	let t14 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(172u64 as usize) as *mut u8).add(t14[j] as usize * 200));
	let t15 = splat64(0u64);
	let t16 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = splat64(0i64 as u64);
	let t19 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t19[j] as usize * 200));
	let t20 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t21[j] as usize * 200));
	let t22 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t23[j] as usize * 200));
	let t24 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t24[j] as usize * 200));
	let t25 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t25[j] as usize * 200));
	let t26 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t26[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83b9a2288b0dd3c6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 200] {
	let mut x2 = [0u8; 200];
	let mut live = k;
	let mut res: [u8; 200] = [0u8; 200];
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = bits(&live);
	if t1 != 0 { let j = 31 - t1.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8); }
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(4294967295u32);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 200]).read_unaligned();
	return res;
}

/// `wave_head_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83f656a06270983a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i840d29f75dba3f07(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i293d7a00d2d7d386(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 112);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t10, 112);
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vaddq_u32(t13[0], x3[0])]);
		let t15: R<1>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t15 = i34384edc517d1117(l, lid0, t8, x0, t14);
		}
		t9 = R([vbslq_u32(t8[0], t15[0], t9[0])]);
	}
	let mut t22 = Z1;
	let t23: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t24: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		t22 = R([vbslq_u32(t23[0], x3[0], t22[0])]);
	}
	{
		t22 = R([vbslq_u32(t24[0], t0[0], t22[0])]);
	}
	res = t22;
	return res;
}

/// `probe_past`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i841ace4ff1a53720(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, t4);
		let t8 = i9a821bfbf336214e(l, lid0, t4, x1b, x1i, x2, t7);
		let t9 = x0 + splat64(192u64);
		let t10 = lda_u64(t9, t4);
		let t11 = ge64s(t8, t10);
		t5 = R([vbslq_u32(t4[0], t11[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `k0_pass_docs_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i841c0e25bc2371bf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let [mut x22, mut x24, mut x26] = [Z1; 3];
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	let t15 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
	let t16 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z1;
	let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[0])]);
	if any(&t20) {
		let t21: R<2>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = core::mem::transmute::<[u32; 16], R<2>>(t23);
		let t27 = i29dfa8ef7b602867(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 7u32) { break; }
			let t28: R<1>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			let t33 = splat(7u32);
			let t34: R<1> = R([vsubq_u32(t28[0], t33[0])]);
			let t35 = splat(x20);
			let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
			let t37 = ia6b5768d1d484c62(l, lid0, t20, x17, t36);
			let t38: R<2>;
			let t39 = bits(&t20);
			let mut t40 = [0u32; 16];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t43 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t42);
				t40[j] = vgetq_lane_u32::<0>(t43[0]);
				t40[8 + j] = vgetq_lane_u32::<0>(t43[1]);
			}
			t38 = core::mem::transmute::<[u32; 16], R<2>>(t40);
			let t44: R<1>;
			let t45 = bits(&t20);
			let t46 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t50: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t49, t50, (t46[8 + j] as u64) << 32 | t46[j] as u64);
				t47[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
			x22 = t44;
			let t52 = splat(4294967295u32);
			let t53: R<1> = R([vceqq_u32(x22[0], t52[0])]);
			let mut t54 = Z1;
			let t55: R<1> = R([vandq_u32(t20[0], t53[0])]);
			let t56: R<1> = R([vbicq_u32(t20[0], t53[0])]);
			{
				t54 = R([vbslq_u32(t55[0], t18[0], t54[0])]);
			}
			{
				t54 = R([vbslq_u32(t56[0], x22[0], t54[0])]);
			}
			let t57: u32;
			if ((x20) == (6u32)) {
				t57 = 6u32;
			} else {
				t57 = x20.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
			}
			let t58 = bits(&t20);
			if t58 != 0 {
			    let j = 31 - t58.leading_zeros() as usize;
			    (x15.wrapping_add((388u32.wrapping_add(4u32.wrapping_mul(t57)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t54)[j]);
			}
			let t59 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t60: R<1>;
		let t61 = bits(&t20);
		let mut t62 = [0u32; 8];
		let mut t63 = t61;
		while t63 != 0 {
			let j = t63.trailing_zeros() as usize;
			t63 &= t63 - 1;
			let t64 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), x17);
			t62[j] = t64;
		}
		t60 = core::mem::transmute::<[u32; 8], R<1>>(t62);
		let t65 = splat(28u32);
		let t66: R<1> = R([vsubq_u32(t60[0], t65[0])]);
		let t67 = splat(7u32);
		let t68: R<1> = R([vaddq_u32(t66[0], t67[0])]);
		let t69 = ia6b5768d1d484c62(l, lid0, t20, x17, t68);
		let t70: R<2>;
		let t71 = bits(&t20);
		let mut t72 = [0u32; 16];
		let mut t73 = t71;
		while t73 != 0 {
			let j = t73.trailing_zeros() as usize;
			t73 &= t73 - 1;
			let t74: *const u8 = ((t69.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t75 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t74);
			t72[j] = vgetq_lane_u32::<0>(t75[0]);
			t72[8 + j] = vgetq_lane_u32::<0>(t75[1]);
		}
		t70 = core::mem::transmute::<[u32; 16], R<2>>(t72);
		let t76: R<1>;
		let t77 = bits(&t20);
		let t78 = core::mem::transmute::<R<2>, [u32; 16]>(t70);
		let mut t79 = [0u32; 8];
		let mut t80 = t77;
		while t80 != 0 {
			let j = t80.trailing_zeros() as usize;
			t80 &= t80 - 1;
			let t81: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t82: *const u8 = ((t69.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t83 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t81, t82, (t78[8 + j] as u64) << 32 | t78[j] as u64);
			t79[j] = vgetq_lane_u32::<0>(t83[0]);
		}
		t76 = core::mem::transmute::<[u32; 8], R<1>>(t79);
		x24 = t76;
		let t84 = splat(4294967295u32);
		let t85: R<1> = R([vceqq_u32(x24[0], t84[0])]);
		let mut t86 = Z1;
		let t87: R<1> = R([vandq_u32(t20[0], t85[0])]);
		let t88: R<1> = R([vbicq_u32(t20[0], t85[0])]);
		{
			t86 = R([vbslq_u32(t87[0], t18[0], t86[0])]);
		}
		{
			t86 = R([vbslq_u32(t88[0], x24[0], t86[0])]);
		}
		let t89 = bits(&t20);
		if t89 != 0 {
		    let j = 31 - t89.leading_zeros() as usize;
		    (x15.wrapping_add(416usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t86)[j]);
		}
	}
	let t90 = i0f3d26cd9a417fea(l, lid0, arg0, x16, x17, x13);
	x26 = t18;
	x27 = i8c2e34f872a36041(l, lid0, arg0, x16, x13);
	x28 = x9;
	loop {
		let t91 = iota(x28);
		let t92 = splat(x27);
		let t93: R<1> = R([vcltq_u32(t91[0], t92[0])]);
		if !all(&t93) { break; }
		let t94 = ib5666a7e303404ca(l, lid0, splat(u32::MAX), t90.as_ptr(), x28);
		let mut t95 = Z1;
		let t96: R<1> = R([vmvnq_u32(t94[0])]);
		{
			let t97 = splat(1u32);
			t95 = R([vbslq_u32(t94[0], t97[0], t95[0])]);
		}
		{
			t95 = R([vbslq_u32(t96[0], t18[0], t95[0])]);
		}
		x26 = R([vaddq_u32(x26[0], t95[0])]);
		x28 = x28.wrapping_add(x10);
	}
	let mut t98 = live;
	loop {
		let t99 = iota(x28);
		let t100 = splat(x27);
		let t101: R<1> = R([vcltq_u32(t99[0], t100[0])]);
		t98 = R([vandq_u32(t98[0], t101[0])]);
		if !any(&t98) { break; }
		let t102: R<1>;
		let t103 = bits(&t98);
		if t103.count_ones() <= 2 {
			let mut t104 = [0u32; 8];
			let mut t105 = t103;
			while t105 != 0 {
				let j = t105.trailing_zeros() as usize;
				t105 &= t105 - 1;
				let t106 = i98e3ad2f343f8c34(l, lid0, t90.as_ptr(), x28.wrapping_add(j as u32));
				t104[j] = vgetq_lane_u32::<0>(t106[0]);
			}
			t102 = core::mem::transmute::<[u32; 8], R<1>>(t104);
		} else {
			t102 = ib5666a7e303404ca(l, lid0, t98, t90.as_ptr(), x28);
		}
		let mut t107 = Z1;
		let t108: R<1> = R([vandq_u32(t98[0], t102[0])]);
		let t109: R<1> = R([vbicq_u32(t98[0], t102[0])]);
		{
			let t110 = splat(1u32);
			t107 = R([vbslq_u32(t108[0], t110[0], t107[0])]);
		}
		{
			t107 = R([vbslq_u32(t109[0], t18[0], t107[0])]);
		}
		let t111: R<1> = R([vaddq_u32(x26[0], t107[0])]);
		x26 = R([vbslq_u32(t98[0], t111[0], x26[0])]);
		let t112: R<1> = R([vandq_u32(t98[0], live[0])]);
		x28 = x28.wrapping_add(x10);
	}
	let t113 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x26, x9, x10, arg8);
	x26 = splat(t113);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t114: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
		{
			let t116 = bits(&t115);
			if t116 != 0 {
			    let j = 31 - t116.leading_zeros() as usize;
			    (x15.wrapping_add((420u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x26)[j]);
			}
		}
	}
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i843ec1208e80c34d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i7027bd2a5f43b330(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t5, t7, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t31);
			} else {
				t26 = i8662c43f4e55a1aa(l, lid0, t24, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					t46 = i22e1dc45614ecf98(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 16], R<2>>(t65);
				} else {
					t60 = i87ee83fcd475e0d9(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_outputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i850759f99ca1acbb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t4[0], t3[0])]);
		if any(&t5) {
			let t6 = bits(&t3);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i69f38b0511cbefe1(l, lid0, t3, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			t26 = ie87b9e27d1fb4d24(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ibfaa0988ede7b746(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = i14cc5beeebd280f1(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t39: R<1>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i5eb6b67aede8ef98(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = ie25ddbdbebf5c963(l, lid0, live, arg0, x2, x13, x3);
			let t49: R<2>;
			let t50 = bits(&live);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
				let mut t52 = [0u32; 16];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 16], R<2>>(t52);
			} else {
				t49 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t49;
			x16 = t32;
			let mut t56: bool = x10 == 1u32;
			if !t56 {
				t56 = x10 == 2u32;
			}
			if t56 {
				let t57: R<1>;
				let t58 = bits(&live);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t59[j]);
						t60[j] = t62;
					}
					t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
				} else {
					let t63 = splat64(x1 as usize as u64);
					t57 = iad5df55d7c5124bd(l, lid0, live, t63, x9);
				}
				x17 = t57;
				let t64: R<2>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
					let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t68 = [0u32; 16];
					let mut t69 = t65;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t71 = i1e231da4a0fd463c(l, lid0, x1, t70, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t71[0]);
						t68[8 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 16], R<2>>(t68);
				} else {
					let t72 = iota(0u32);
					let t73: R<1> = R([vmulq_u32(t72[0], vdupq_n_u32(168))]);
					let t74: R<1> = R([vmulhiq_u32(t72[0], vdupq_n_u32(168))]);
					let t75 = cat_w(lo(t73), lo(t74));
					let t76 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t75;
					let t77 = cat_w(lo(t76), hi(t76));
					t64 = ia6edcf8b6f2f322f(l, lid0, live, x1, t77, x15, x7, x8, x9);
				}
				x18 = t64;
				x19 = R([x18[0]]);
				let t78 = shr64(x18, 32u64 as u32);
				x20 = R([t78[0]]);
				let t79: R<1>;
				let t80 = bits(&live);
				if t80.count_ones() <= 2 {
					let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
					let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let mut t83 = [0u32; 8];
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t86 = ib71a3bf84a354104(l, lid0, splat(u32::MAX), t85, t81[j], t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t86[0]);
					}
					t79 = core::mem::transmute::<[u32; 8], R<1>>(t83);
				} else {
					let t87 = iota(0u32);
					let t88: R<1> = R([vmulq_u32(t87[0], vdupq_n_u32(168))]);
					let t89: R<1> = R([vmulhiq_u32(t87[0], vdupq_n_u32(168))]);
					let t90 = cat_w(lo(t88), lo(t89));
					let t91 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t90;
					let t92 = cat_w(lo(t91), hi(t91));
					t79 = ie4128d52277bfd6d(l, lid0, live, t92, x20, x19);
				}
				x21 = t79;
				let mut t93 = live;
				loop {
					let t94 = splat(4294967295u32);
					let t95: R<1> = R([vcneq_u32(x21[0], t94[0])]);
					t93 = R([vandq_u32(t93[0], t95[0])]);
					if !any(&t93) { break; }
					let t96: R<1>;
					let t97 = bits(&t93);
					if t97.count_ones() <= 2 {
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t101 = [0u32; 8];
						let mut t102 = t97;
						while t102 != 0 {
							let j = t102.trailing_zeros() as usize;
							t102 &= t102 - 1;
							let t103: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t104 = ic39340ef26c056a6(l, lid0, x1, t103, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t99[j], t100[j]);
							t101[j] = vgetq_lane_u32::<0>(t104[0]);
						}
						t96 = core::mem::transmute::<[u32; 8], R<1>>(t101);
					} else {
						let t105 = iota(0u32);
						let t106: R<1> = R([vmulq_u32(t105[0], vdupq_n_u32(168))]);
						let t107: R<1> = R([vmulhiq_u32(t105[0], vdupq_n_u32(168))]);
						let t108 = cat_w(lo(t106), lo(t107));
						let t109 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t108;
						let t110 = cat_w(lo(t109), hi(t109));
						t96 = ie18547a7c513ae79(l, lid0, t93, x1, t110, x15, x7, x8, x9, x21);
					}
					let t111: R<1> = R([vandq_u32(t93[0], t96[0])]);
					{
						let t112 = ne64(x11, splat64(0u64));
						let t113: R<1> = R([vandq_u32(t112[0], t111[0])]);
						if any(&t113) {
							let t114: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t115 = bits(&t111);
							if t115.count_ones() <= 2 {
								let t116 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
								let t117 = core::mem::transmute::<R<1>, [u32; 8]>(t114);
								let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
								let t119 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
								let mut t120 = t115;
								while t120 != 0 {
									let j = t120.trailing_zeros() as usize;
									t120 &= t120 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t117[j], 1i32, t118[j], t119[j]);
								}
							} else {
								let t121 = splat64(x7 as usize as u64);
								let t122 = iota(x8);
								let t123 = splat(1i32 as u32);
								i69f38b0511cbefe1(l, lid0, t111, t121, t122, x11, t114, t123, x17, x21);
							}
						}
						let t124 = x16;
						x16 = R([vsubq_u32(x16[0], t111[0])]);
					}
					let t125: R<1> = R([vandq_u32(t93[0], live[0])]);
					let t126: R<1>;
					let t127 = bits(&t125);
					if t127.count_ones() <= 2 {
						let t128 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
						let t129 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t131 = [0u32; 8];
						let mut t132 = t127;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t134 = i16b06a9db8e3491d(l, lid0, splat(u32::MAX), t133, t128[j], t129[j], t130[j]);
							t131[j] = vgetq_lane_u32::<0>(t134[0]);
						}
						t126 = core::mem::transmute::<[u32; 8], R<1>>(t131);
					} else {
						let t135 = iota(0u32);
						let t136: R<1> = R([vmulq_u32(t135[0], vdupq_n_u32(168))]);
						let t137: R<1> = R([vmulhiq_u32(t135[0], vdupq_n_u32(168))]);
						let t138 = cat_w(lo(t136), lo(t137));
						let t139 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t138;
						let t140 = cat_w(lo(t139), hi(t139));
						t126 = i96c3fe8efd2f0c40(l, lid0, t125, t140, x20, x19, x21);
					}
					x21 = t126;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t141: R<2>;
					let t142 = bits(&live);
					if t142.count_ones() <= 2 {
						let t143 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t145 = [0u32; 16];
						let mut t146 = t142;
						while t146 != 0 {
							let j = t146.trailing_zeros() as usize;
							t146 &= t146 - 1;
							let t147: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t148 = i1e231da4a0fd463c(l, lid0, x1, t147, ((t143[8 + j] as u64) << 32 | t143[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t144[j]);
							t145[j] = vgetq_lane_u32::<0>(t148[0]);
							t145[8 + j] = vgetq_lane_u32::<0>(t148[1]);
						}
						t141 = core::mem::transmute::<[u32; 16], R<2>>(t145);
					} else {
						let t149 = iota(0u32);
						let t150: R<1> = R([vmulq_u32(t149[0], vdupq_n_u32(168))]);
						let t151: R<1> = R([vmulhiq_u32(t149[0], vdupq_n_u32(168))]);
						let t152 = cat_w(lo(t150), lo(t151));
						let t153 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t152;
						let t154 = cat_w(lo(t153), hi(t153));
						t141 = ia6edcf8b6f2f322f(l, lid0, live, x1, t154, x15, x7, x8, x9);
					}
					x23 = t141;
					x24 = R([x23[0]]);
					let t155 = shr64(x23, 32u64 as u32);
					x25 = R([t155[0]]);
					let t156: R<1>;
					let t157 = bits(&live);
					if t157.count_ones() <= 2 {
						let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let mut t160 = [0u32; 8];
						let mut t161 = t157;
						while t161 != 0 {
							let j = t161.trailing_zeros() as usize;
							t161 &= t161 - 1;
							let t162: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t163 = ib71a3bf84a354104(l, lid0, splat(u32::MAX), t162, t158[j], t159[j]);
							t160[j] = vgetq_lane_u32::<0>(t163[0]);
						}
						t156 = core::mem::transmute::<[u32; 8], R<1>>(t160);
					} else {
						let t164 = iota(0u32);
						let t165: R<1> = R([vmulq_u32(t164[0], vdupq_n_u32(168))]);
						let t166: R<1> = R([vmulhiq_u32(t164[0], vdupq_n_u32(168))]);
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						t156 = ie4128d52277bfd6d(l, lid0, live, t169, x25, x24);
					}
					x26 = t156;
					let mut t170 = live;
					let mut t171 = Z1;
					loop {
						let t172 = splat(4294967295u32);
						let t173: R<1> = R([vcneq_u32(x26[0], t172[0])]);
						t170 = R([vandq_u32(vbicq_u32(t170[0], t171[0]), t173[0])]);
						if !any(&t170) { break; }
						let t174: R<1>;
						let t175 = bits(&t170);
						if t175.count_ones() <= 2 {
							let t176 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
							let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
							let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
							let mut t179 = [0u32; 8];
							let mut t180 = t175;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t182 = ic39340ef26c056a6(l, lid0, x1, t181, ((t176[8 + j] as u64) << 32 | t176[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t177[j], t178[j]);
								t179[j] = vgetq_lane_u32::<0>(t182[0]);
							}
							t174 = core::mem::transmute::<[u32; 8], R<1>>(t179);
						} else {
							let t183 = iota(0u32);
							let t184: R<1> = R([vmulq_u32(t183[0], vdupq_n_u32(168))]);
							let t185: R<1> = R([vmulhiq_u32(t183[0], vdupq_n_u32(168))]);
							let t186 = cat_w(lo(t184), lo(t185));
							let t187 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t186;
							let t188 = cat_w(lo(t187), hi(t187));
							t174 = ie18547a7c513ae79(l, lid0, t170, x1, t188, x15, x7, x8, x9, x26);
						}
						let t189: R<1> = R([vandq_u32(t170[0], t174[0])]);
						if any(&t189) {
							let t190 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t189[0], t190[0], x22[0])]);
							t171 = R([vorrq_u32(t171[0], t189[0])]);
						}
						let t191: R<1> = R([vbicq_u32(vandq_u32(t170[0], live[0]), t171[0])]);
						let t192: R<1>;
						let t193 = bits(&t191);
						if t193.count_ones() <= 2 {
							let t194 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
							let t195 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
							let t196 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
							let mut t197 = [0u32; 8];
							let mut t198 = t193;
							while t198 != 0 {
								let j = t198.trailing_zeros() as usize;
								t198 &= t198 - 1;
								let t199: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t200 = i16b06a9db8e3491d(l, lid0, splat(u32::MAX), t199, t194[j], t195[j], t196[j]);
								t197[j] = vgetq_lane_u32::<0>(t200[0]);
							}
							t192 = core::mem::transmute::<[u32; 8], R<1>>(t197);
						} else {
							let t201 = iota(0u32);
							let t202: R<1> = R([vmulq_u32(t201[0], vdupq_n_u32(168))]);
							let t203: R<1> = R([vmulhiq_u32(t201[0], vdupq_n_u32(168))]);
							let t204 = cat_w(lo(t202), lo(t203));
							let t205 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t204;
							let t206 = cat_w(lo(t205), hi(t205));
							t192 = i96c3fe8efd2f0c40(l, lid0, t191, t206, x25, x24, x26);
						}
						x26 = t192;
					}
					let t207: R<1>;
					let t208 = bits(&live);
					if t208.count_ones() <= 2 {
						let t209 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t210 = [0u32; 8];
						let mut t211 = t208;
						while t211 != 0 {
							let j = t211.trailing_zeros() as usize;
							t211 &= t211 - 1;
							let t212 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t209[j]);
							t210[j] = if t212 { u32::MAX } else { 0 };
						}
						t207 = core::mem::transmute::<[u32; 8], R<1>>(t210);
					} else {
						let t213 = splat64(x1 as usize as u64);
						t207 = i9b718872bf565273(l, lid0, live, t213, x9);
					}
					let t214: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t215: R<1> = R([vshrq_n_u32::<31>(t207[0])]);
					let t216: R<1> = R([vcneq_u32(t214[0], t215[0])]);
					let mut t217 = Z1;
					let t218: R<1> = R([vandq_u32(live[0], t216[0])]);
					let t219: R<1> = R([vbicq_u32(live[0], t216[0])]);
					{
						let t220 = splat(1u32);
						t217 = R([vbslq_u32(t218[0], t220[0], t217[0])]);
					}
					{
						t217 = R([vbslq_u32(t219[0], t32[0], t217[0])]);
					}
					x16 = t217;
				} else {
					let t221: R<1>;
					let t222 = bits(&live);
					if t222.count_ones() <= 2 {
						let t223 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t224 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t225 = [0u32; 8];
						let mut t226 = t222;
						while t226 != 0 {
							let j = t226.trailing_zeros() as usize;
							t226 &= t226 - 1;
							let t227: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t228 = i107d19e7a8ca1a04(l, lid0, x1, t227, ((t223[8 + j] as u64) << 32 | t223[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t224[j]);
							t225[j] = vgetq_lane_u32::<0>(t228[0]);
						}
						t221 = core::mem::transmute::<[u32; 8], R<1>>(t225);
					} else {
						let t229 = iota(0u32);
						let t230: R<1> = R([vmulq_u32(t229[0], vdupq_n_u32(168))]);
						let t231: R<1> = R([vmulhiq_u32(t229[0], vdupq_n_u32(168))]);
						let t232 = cat_w(lo(t230), lo(t231));
						let t233 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t232;
						let t234 = cat_w(lo(t233), hi(t233));
						t221 = iee78a9761896afa0(l, lid0, live, x1, t234, x15, x7, x8, x9);
					}
					let mut t235 = Z1;
					let t236: R<1> = R([vandq_u32(live[0], t221[0])]);
					let t237: R<1> = R([vbicq_u32(live[0], t221[0])]);
					{
						let t238 = splat(1u32);
						t235 = R([vbslq_u32(t236[0], t238[0], t235[0])]);
					}
					{
						t235 = R([vbslq_u32(t237[0], t32[0], t235[0])]);
					}
					x16 = t235;
				}
				let t239 = splat(1u32);
				let t240: R<1> = R([vceqq_u32(x16[0], t239[0])]);
				let t241 = ne64(x11, splat64(0u64));
				let t242: R<1> = R([vandq_u32(t240[0], t241[0])]);
				let t243: R<1> = R([vandq_u32(live[0], t242[0])]);
				{
					let t244 = bits(&t243);
					if t244.count_ones() <= 2 {
						let t245 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let t246 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t247 = t244;
						while t247 != 0 {
							let j = t247.trailing_zeros() as usize;
							t247 &= t247 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t245[8 + j] as u64) << 32 | t245[j] as u64) as usize as *const u8, t246[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t248 = splat64(x7 as usize as u64);
						let t249 = iota(x8);
						let t250 = splat(1i32 as u32);
						let t251 = splat(4294967295u32);
						i69f38b0511cbefe1(l, lid0, t243, t248, t249, x11, x12, t250, t251, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `po_added`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85081aa5721dca26(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 48);
	let t3 = splat64(65536u64);
	let t4 = i10d091c8a05d7d02(l, lid0, live, t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 48);
	let t7 = ifb0ed58d024ed8fa(l, lid0, live, t4, t6);
	let t8 = i20b42e3bc53d17de(l, lid0, live, x2, t7);
	let t9 = ifb0ed58d024ed8fa(l, lid0, live, x1, t8);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 48);
	let t12 = i10d091c8a05d7d02(l, lid0, live, t11, t3);
	res = ifb0ed58d024ed8fa(l, lid0, live, t9, t12);
	return res;
}

/// `po_cost`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8514cd365766357c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 48);
	let t3 = splat64(65536u64);
	let t4 = i10d091c8a05d7d02(l, lid0, live, t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
	res = ifb0ed58d024ed8fa(l, lid0, live, t4, t6);
	return res;
}

/// `runs_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85354f40b8bb50f2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	i111df4cd4a9c0e4d(l, lid0, live, x0, x1, x2);
}

/// `plan_lines_fold_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i856affea999b97de(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if (((arg2.wrapping_add(72usize) as *const u64).read_unaligned()) != (0u64)) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i3d7f4ce18a0168fa(l, lid0, live, t11, x10.wrapping_mul(1704u32).wrapping_add(336u32), 1704u32);
			return;
		}
		let t12 = i230c7944570ccdf1(l, lid0, live, arg0, arg2);
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		if69c0983f0b2b702(l, lid0, live, t12.as_ptr(), t13, t14, t15, x10);
	}
}

/// `sk_reading`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85aad59ef921ffa9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: &mut [R<2>; 3]) -> R<1> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let mut x18: u64 = 0;
	let mut x21: u64 = 0;
	let mut x24: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x5, mut x9, mut x11] = [Z1; 3];
	let [mut x6, mut x7, mut x8, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20, mut x22, mut x23, mut x25, mut x26, mut x27, mut x29, mut x30] = [Z2; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words1(t0);
	stj_u32(live, x2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words1(t0);
	stj_u8(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = ic6e841ff9eba1675(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x5 = ic6e841ff9eba1675(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[8 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t11 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x6 = t11;
		let t18 = splat64(0u64);
		x7 = t18;
		x8 = t18;
		let t19 = Z1;
		x9 = t19;
		x10 = 0u32;
		loop {
			if !(x10 < 256u32) { break; }
			x11 = ic6e841ff9eba1675(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			let t20: R<2>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i488fb76ad6429a6c(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t20 = i1ba7e7d4a9126123(l, lid0, live, x11);
			}
			x7 = x7 + t20;
			let t27: R<1> = R([vceqq_u32(x11[0], t19[0])]);
			let mut t28 = Z1;
			let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
			{
				t28 = R([vbslq_u32(t29[0], t7[0], t28[0])]);
			}
			{
				t28 = R([vbslq_u32(t30[0], t19[0], t28[0])]);
			}
			x9 = R([vaddq_u32(x9[0], t28[0])]);
			let t31 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 256u32) { break; }
			let t32: R<2>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 16];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t37 = i5ad7abb50c6bcaf2(l, lid0, t36);
					let t38: u64 = t37;
					t34[j] = t38 as u32;
					t34[8 + j] = (t38 >> 32) as u32;
				}
				t32 = core::mem::transmute::<[u32; 16], R<2>>(t34);
			} else {
				t32 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			}
			let t39: R<2>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(t32);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64);
					let t45: u64 = t44 as u64;
					t42[j] = t45 as u32;
					t42[8 + j] = (t45 >> 32) as u32;
				}
				t39 = core::mem::transmute::<[u32; 16], R<2>>(t42);
			} else {
				t39 = icf9216f333892545(l, lid0, live, t32);
			}
			let t46: R<1> = R([t39[0]]);
			x13 = sx64(t46);
			let t47 = lt64s(x13, splat64(0i64 as u64));
			let mut t48 = Z2;
			let t49: R<1> = R([vandq_u32(live[0], t47[0])]);
			let t50: R<1> = R([vbicq_u32(live[0], t47[0])]);
			{
				let t51 = splat64(0u64) - x13;
				t48 = R(core::array::from_fn(|r| vbslq_u32(t49[0], t51[r], t48[r])));
			}
			{
				t48 = R(core::array::from_fn(|r| vbslq_u32(t50[0], x13[r], t48[r])));
			}
			x14 = t48;
			let t52 = x14 * x14;
			let t53: R<2>;
			let t54 = bits(&live);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t52);
				let mut t57 = [0u32; 16];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					let t60: u64 = t59;
					t57[j] = t60 as u32;
					t57[8 + j] = (t60 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 16], R<2>>(t57);
			} else {
				t53 = ifb0ed58d024ed8fa(l, lid0, live, x8, t52);
			}
			x8 = t53;
			let t61 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t62: R<2>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let mut t64 = [0u32; 16];
			let mut t65 = t63;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t67 = i5ad7abb50c6bcaf2(l, lid0, t66);
				let t68: u64 = t67;
				t64[j] = t68 as u32;
				t64[8 + j] = (t68 >> 32) as u32;
			}
			t62 = core::mem::transmute::<[u32; 16], R<2>>(t64);
		} else {
			t62 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t62;
		x16 = t18;
		x17 = t18;
		let t69 = ix_on(live, t0);
		let t70 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t69, 24);
		let t71: R<1> = R([vceqzq_u32(t70[0])]);
		let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
		{
			let t73 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t72[0], t73[0], res[0])]);
			live = R([vbicq_u32(live[0], t72[0])]);
		}
		if any(&live) {
			let t74: R<1> = R([vceqq_u32(x5[0], t19[0])]);
			let t75: R<1> = R([vandq_u32(live[0], t74[0])]);
			if any(&t75) {
				let t76 = lt64(splat64(64u64), x15);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				{
					let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t77[0], t78[0], res[0])]);
					live = R([vbicq_u32(live[0], t77[0])]);
				}
				let t79: R<1> = R([vandq_u32(t75[0], live[0])]);
				if any(&t79) {
					x18 = 0u64;
					let mut t80 = t79;
					loop {
						let t81 = lt64(splat64(x18), x15);
						let t82 = ix_on(t80, t0);
						let t83 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t82, 24);
						let t84: R<1> = R([vtstq_u32(t83[0], t83[0])]);
						let t85: R<1> = R([vandq_u32(t81[0], t84[0])]);
						t80 = R([vandq_u32(t80[0], t85[0])]);
						if !any(&t80) { break; }
						let t86: R<2>;
						let t87 = bits(&t80);
						if t87.count_ones() <= 2 {
							let mut t88 = [0u32; 16];
							let mut t89 = t87;
							while t89 != 0 {
								let j = t89.trailing_zeros() as usize;
								t89 &= t89 - 1;
								let t90: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t91 = i5ad7abb50c6bcaf2(l, lid0, t90);
								let t92: u64 = t91;
								t88[j] = t92 as u32;
								t88[8 + j] = (t92 >> 32) as u32;
							}
							t86 = core::mem::transmute::<[u32; 16], R<2>>(t88);
						} else {
							t86 = i1420ba1b9add0390(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						let t93: R<2>;
						let t94 = bits(&t80);
						if t94.count_ones() <= 2 {
							let mut t95 = [0u32; 16];
							let mut t96 = t94;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t98 = i5ad7abb50c6bcaf2(l, lid0, t97);
								let t99: u64 = t98;
								t95[j] = t99 as u32;
								t95[8 + j] = (t99 >> 32) as u32;
							}
							t93 = core::mem::transmute::<[u32; 16], R<2>>(t95);
						} else {
							t93 = i1420ba1b9add0390(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x19 = t93;
						let t100 = lt64s(splat64(0i64 as u64), x19);
						let mut t101 = Z1;
						let t102: R<1> = R([vandq_u32(t80[0], t100[0])]);
						let t103: R<1> = R([vbicq_u32(t80[0], t100[0])]);
						{
							t101 = R([vbslq_u32(t102[0], t7[0], t101[0])]);
						}
						{
							t101 = R([vbslq_u32(t103[0], t19[0], t101[0])]);
						}
						let t104: R<1> = R([t101[0]]);
						let t105 = x16 + cat_w(t104, Z1);
						x16 = R(core::array::from_fn(|r| vbslq_u32(t80[0], t105[r], x16[r])));
						let t106 = x19 * x19;
						let t107 = x17 + t106;
						x17 = R(core::array::from_fn(|r| vbslq_u32(t80[0], t107[r], x17[r])));
						let t108: R<1> = R([vandq_u32(t80[0], live[0])]);
						let t109 = x18;
						x18 = x18.wrapping_add(1u64);
					}
				}
			}
			let t110: R<1> = R([vbicq_u32(live[0], t74[0])]);
			if any(&t110) {
				let t111: R<1> = R([vceqq_u32(x5[0], t7[0])]);
				let t112: R<1> = R([vandq_u32(t110[0], t111[0])]);
				if any(&t112) {
					let t113: R<2>;
					let t114 = bits(&t112);
					if t114.count_ones() <= 2 {
						let mut t115 = [0u32; 16];
						let mut t116 = t114;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t118 = i5ad7abb50c6bcaf2(l, lid0, t117);
							let t119: u64 = t118;
							t115[j] = t119 as u32;
							t115[8 + j] = (t119 >> 32) as u32;
						}
						t113 = core::mem::transmute::<[u32; 16], R<2>>(t115);
					} else {
						t113 = i1420ba1b9add0390(l, lid0, t112, x4.as_mut_ptr() as *const u8, 0u32);
					}
					x20 = t18;
					x21 = 0u64;
					let mut t120 = t112;
					loop {
						let t121 = lt64(splat64(x21), x15);
						let t122 = ix_on(t120, t0);
						let t123 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t122, 24);
						let t124: R<1> = R([vtstq_u32(t123[0], t123[0])]);
						let t125: R<1> = R([vandq_u32(t121[0], t124[0])]);
						t120 = R([vandq_u32(t120[0], t125[0])]);
						if !any(&t120) { break; }
						let t126: R<2>;
						let t127 = bits(&t120);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 16];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t131 = i5ad7abb50c6bcaf2(l, lid0, t130);
								let t132: u64 = t131;
								t128[j] = t132 as u32;
								t128[8 + j] = (t132 >> 32) as u32;
							}
							t126 = core::mem::transmute::<[u32; 16], R<2>>(t128);
						} else {
							t126 = i1420ba1b9add0390(l, lid0, t120, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x22 = t126;
						x20 = x20 + x22;
						let t133 = eq64(x22, splat64(0u64));
						let t134: R<1> = R([vandq_u32(vdupq_n_u32(if x21 > 0u64 { u32::MAX } else { 0 }), t133[0])]);
						let t135 = ge64(x20, splat64(4096u64));
						let t136: R<1> = R([vorrq_u32(t134[0], t135[0])]);
						let t137: R<1> = R([vandq_u32(t120[0], t136[0])]);
						{
							let t138 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t137[0], t138[0], res[0])]);
							live = R([vbicq_u32(live[0], t137[0])]);
						}
						let t139: R<1> = R([vandq_u32(t120[0], live[0])]);
						if any(&t139) {
							let t140: R<2>;
							let t141 = bits(&t139);
							if t141.count_ones() <= 2 {
								let mut t142 = [0u32; 16];
								let mut t143 = t141;
								while t143 != 0 {
									let j = t143.trailing_zeros() as usize;
									t143 &= t143 - 1;
									let t144: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t145 = i5ad7abb50c6bcaf2(l, lid0, t144);
									let t146: u64 = t145;
									t142[j] = t146 as u32;
									t142[8 + j] = (t146 >> 32) as u32;
								}
								t140 = core::mem::transmute::<[u32; 16], R<2>>(t142);
							} else {
								t140 = i1420ba1b9add0390(l, lid0, t139, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x23 = t140;
							let t147 = x23 * x23;
							let t148 = x17 + t147;
							x17 = R(core::array::from_fn(|r| vbslq_u32(t139[0], t148[r], x17[r])));
						}
						let t149: R<1> = R([vandq_u32(t120[0], live[0])]);
						let t150 = x21;
						x21 = x21.wrapping_add(1u64);
						t120 = R([vandq_u32(t120[0], live[0])]);
					}
					let t151: R<1> = R([vandq_u32(t112[0], live[0])]);
					if any(&t151) {
						x16 = R(core::array::from_fn(|r| vbslq_u32(t151[0], x15[r], x16[r])));
					}
				}
				let t152: R<1> = R([vbicq_u32(t110[0], t111[0])]);
				if any(&t152) {
					let t153 = splat(2u32);
					let t154: R<1> = R([vceqq_u32(x5[0], t153[0])]);
					let t155: R<1> = R([vandq_u32(t152[0], t154[0])]);
					if any(&t155) {
						x24 = 0u64;
						let mut t156 = t155;
						loop {
							let t157 = lt64(splat64(x24), x15);
							let t158 = ix_on(t156, t0);
							let t159 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t158, 24);
							let t160: R<1> = R([vtstq_u32(t159[0], t159[0])]);
							let t161: R<1> = R([vandq_u32(t157[0], t160[0])]);
							t156 = R([vandq_u32(t156[0], t161[0])]);
							if !any(&t156) { break; }
							let t162: R<2>;
							let t163 = bits(&t156);
							if t163.count_ones() <= 2 {
								let mut t164 = [0u32; 16];
								let mut t165 = t163;
								while t165 != 0 {
									let j = t165.trailing_zeros() as usize;
									t165 &= t165 - 1;
									let t166: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t167 = i5ad7abb50c6bcaf2(l, lid0, t166);
									let t168: u64 = t167;
									t164[j] = t168 as u32;
									t164[8 + j] = (t168 >> 32) as u32;
								}
								t162 = core::mem::transmute::<[u32; 16], R<2>>(t164);
							} else {
								t162 = i1420ba1b9add0390(l, lid0, t156, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x25 = t162;
							let t169: R<2>;
							let t170 = bits(&t156);
							if t170.count_ones() <= 2 {
								let mut t171 = [0u32; 16];
								let mut t172 = t170;
								while t172 != 0 {
									let j = t172.trailing_zeros() as usize;
									t172 &= t172 - 1;
									let t173: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t174 = i5ad7abb50c6bcaf2(l, lid0, t173);
									let t175: u64 = t174;
									t171[j] = t175 as u32;
									t171[8 + j] = (t175 >> 32) as u32;
								}
								t169 = core::mem::transmute::<[u32; 16], R<2>>(t171);
							} else {
								t169 = i1420ba1b9add0390(l, lid0, t156, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x26 = t169;
							let t176 = ge64(x25, splat64(4294967296u64));
							let t177: R<1> = R([vandq_u32(t156[0], t176[0])]);
							{
								let t178 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t177[0], t178[0], res[0])]);
								live = R([vbicq_u32(live[0], t177[0])]);
							}
							let t179: R<1> = R([vandq_u32(t156[0], live[0])]);
							if any(&t179) {
								let t180 = lt64(splat64(0u64), x26);
								let t181: R<1> = R([vandq_u32(t179[0], t180[0])]);
								{
									let t182 = x16 + splat64(1u64);
									let t183 = x16;
									x16 = R(core::array::from_fn(|r| vbslq_u32(t181[0], t182[r], x16[r])));
									let t184 = x26 * x26;
									let t185 = x17 + t184;
									x17 = R(core::array::from_fn(|r| vbslq_u32(t181[0], t185[r], x17[r])));
								}
							}
							let t186: R<1> = R([vandq_u32(t156[0], live[0])]);
							let t187 = x24;
							x24 = x24.wrapping_add(1u64);
							t156 = R([vandq_u32(t156[0], live[0])]);
						}
						let t188: R<1> = R([vandq_u32(t155[0], live[0])]);
						if any(&t188) {
							let t189 = lt64(splat64(1024u64), x15);
							let t190: R<1> = R([vandq_u32(t188[0], t189[0])]);
							{
								let t191 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t190[0], t191[0], res[0])]);
								live = R([vbicq_u32(live[0], t190[0])]);
							}
						}
					}
					let t192: R<1> = R([vbicq_u32(t152[0], t154[0])]);
					if any(&t192) {
						let t193 = splat(3u32);
						let t194: R<1> = R([vceqq_u32(x5[0], t193[0])]);
						let t195: R<1> = R([vandq_u32(t192[0], t194[0])]);
						if any(&t195) {
							x27 = t18;
							x28 = 0u64;
							let mut t196 = t195;
							loop {
								let t197 = lt64(splat64(x28), x15);
								let t198 = ix_on(t196, t0);
								let t199 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t198, 24);
								let t200: R<1> = R([vtstq_u32(t199[0], t199[0])]);
								let t201: R<1> = R([vandq_u32(t197[0], t200[0])]);
								t196 = R([vandq_u32(t196[0], t201[0])]);
								if !any(&t196) { break; }
								let t202: R<2>;
								let t203 = bits(&t196);
								if t203.count_ones() <= 2 {
									let mut t204 = [0u32; 16];
									let mut t205 = t203;
									while t205 != 0 {
										let j = t205.trailing_zeros() as usize;
										t205 &= t205 - 1;
										let t206: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
										let t207 = i5ad7abb50c6bcaf2(l, lid0, t206);
										let t208: u64 = t207;
										t204[j] = t208 as u32;
										t204[8 + j] = (t208 >> 32) as u32;
									}
									t202 = core::mem::transmute::<[u32; 16], R<2>>(t204);
								} else {
									t202 = i1420ba1b9add0390(l, lid0, t196, x4.as_mut_ptr() as *const u8, 0u32);
								}
								x29 = t202;
								x27 = x27 + x29;
								let t209 = eq64(x29, splat64(0u64));
								let t210: R<1> = R([vandq_u32(vdupq_n_u32(if x28 > 0u64 { u32::MAX } else { 0 }), t209[0])]);
								let t211 = ge64(x27, splat64(256u64.wrapping_mul(32u64)));
								let t212: R<1> = R([vorrq_u32(t210[0], t211[0])]);
								let t213: R<1> = R([vandq_u32(t196[0], t212[0])]);
								{
									let t214 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									res = R([vbslq_u32(t213[0], t214[0], res[0])]);
									live = R([vbicq_u32(live[0], t213[0])]);
								}
								let t215: R<1> = R([vandq_u32(t196[0], live[0])]);
								if any(&t215) {
									let t216: R<2>;
									let t217 = bits(&t215);
									if t217.count_ones() <= 2 {
										let mut t218 = [0u32; 16];
										let mut t219 = t217;
										while t219 != 0 {
											let j = t219.trailing_zeros() as usize;
											t219 &= t219 - 1;
											let t220: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
											let t221 = i5ad7abb50c6bcaf2(l, lid0, t220);
											let t222: u64 = t221;
											t218[j] = t222 as u32;
											t218[8 + j] = (t222 >> 32) as u32;
										}
										t216 = core::mem::transmute::<[u32; 16], R<2>>(t218);
									} else {
										t216 = i1420ba1b9add0390(l, lid0, t215, x4.as_mut_ptr() as *const u8, 0u32);
									}
								}
								let t223: R<1> = R([vandq_u32(t196[0], live[0])]);
								let t224 = x28;
								x28 = x28.wrapping_add(1u64);
								t196 = R([vandq_u32(t196[0], live[0])]);
							}
							let t225: R<1> = R([vandq_u32(t195[0], live[0])]);
							if any(&t225) {
								let t226: R<2>;
								let t227 = bits(&t225);
								if t227.count_ones() <= 2 {
									let t228 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
									let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
									let t230 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
									let mut t231 = [0u32; 16];
									let mut t232 = t227;
									while t232 != 0 {
										let j = t232.trailing_zeros() as usize;
										t232 &= t232 - 1;
										let t233 = i13b420b068968acb(l, lid0, splat(u32::MAX), (t228[8 + j] as u64) << 32 | t228[j] as u64, t229[j], (t230[8 + j] as u64) << 32 | t230[j] as u64);
										let t234: u64 = t233;
										t231[j] = t234 as u32;
										t231[8 + j] = (t234 >> 32) as u32;
									}
									t226 = core::mem::transmute::<[u32; 16], R<2>>(t231);
								} else {
									t226 = i9bbaa6425ba6f401(l, lid0, t225, x7, x9, x6);
								}
								x16 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t226[r], x16[r])));
								let t235: R<2>;
								let t236 = bits(&t225);
								if t236.count_ones() <= 2 {
									let t237 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
									let t238 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
									let mut t239 = [0u32; 16];
									let mut t240 = t236;
									while t240 != 0 {
										let j = t240.trailing_zeros() as usize;
										t240 &= t240 - 1;
										let t241 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t237[8 + j] as u64) << 32 | t237[j] as u64, (t238[8 + j] as u64) << 32 | t238[j] as u64);
										let t242: u64 = t241;
										t239[j] = t242 as u32;
										t239[8 + j] = (t242 >> 32) as u32;
									}
									t235 = core::mem::transmute::<[u32; 16], R<2>>(t239);
								} else {
									t235 = i10d091c8a05d7d02(l, lid0, t225, x6, x6);
								}
								x30 = t235;
								let t243 = lt64(x8, x6);
								let mut t244 = Z2;
								let t245: R<1> = R([vandq_u32(t225[0], t243[0])]);
								let t246: R<1> = R([vbicq_u32(t225[0], t243[0])]);
								{
									t244 = R(core::array::from_fn(|r| vbslq_u32(t245[0], x6[r], t244[r])));
								}
								{
									let t247 = lt64(x30, x8);
									let mut t248 = Z2;
									let t249: R<1> = R([vandq_u32(t246[0], t247[0])]);
									let t250: R<1> = R([vbicq_u32(t246[0], t247[0])]);
									{
										t248 = R(core::array::from_fn(|r| vbslq_u32(t249[0], x30[r], t248[r])));
									}
									{
										t248 = R(core::array::from_fn(|r| vbslq_u32(t250[0], x8[r], t248[r])));
									}
									t244 = R(core::array::from_fn(|r| vbslq_u32(t246[0], t248[r], t244[r])));
								}
								x17 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t244[r], x17[r])));
							}
						}
						let t251: R<1> = R([vbicq_u32(t192[0], t194[0])]);
						{
							let t252 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t251[0], t252[0], res[0])]);
							live = R([vbicq_u32(live[0], t251[0])]);
						}
					}
				}
			}
			if any(&live) {
				let t253 = ix_on(live, t0);
				let t254 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t253, 24);
				let t255: R<1> = R([vceqzq_u32(t254[0])]);
				let t256 = ix_on(live, t0);
				let t257 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t256, 24);
				let t258: R<1> = R([vcneq_u32(t257[0], x2[0])]);
				let t259: R<1> = R([vorrq_u32(t255[0], t258[0])]);
				let t260: R<1> = R([vandq_u32(live[0], t259[0])]);
				{
					let t261 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t260[0], t261[0], res[0])]);
					live = R([vbicq_u32(live[0], t260[0])]);
				}
				if any(&live) {
					(*x3)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x6[r], (*x3)[0][r])));
					(*x3)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], x16[r], (*x3)[1][r])));
					(*x3)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], x17[r], (*x3)[2][r])));
					let t262 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t262[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `room_of_room_of_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85c291d689c0386b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_enckeys_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85ccf83ce36e1740(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafca8c0ebc765a3d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i1c6c1f2643d7aea8(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `wv_xknown`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85d4cfe69b256139(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ifc74e0efb45e3bd0(l, lid0, live, x1, x2);
	x4 = (a0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
	if ((x4) == (1u32)) {
		let t0 = i49dba9cca4a1e8ab(l, lid0, live, x0, x2);
		let t1 = splat(4294967295u32);
		res = R([vcneq_u32(t0[0], t1[0])]);
		return res;
	}
	let mut t2: bool = x4 == 2u32;
	if t2 {
		t2 = ((a0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == a1;
	}
	if t2 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = id042711a209e12bd(l, lid0, live, a0, x3);
	res = splat(if t3 { u32::MAX } else { 0 });
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8606449c724b172b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i46ba30499d95dd4a(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i69fd804c4ed87f4a(l, lid0, live, x0);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t7 = words1(t2);
		stj_u8(t5, t6, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t7[j] as usize * 80));
		let t8 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11: R<1>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i096028717b329210(l, lid0, t5, x2);
		}
		let t17 = words1(t2);
		stj_u32(t5, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(t5, t2);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t20: R<1>;
		let t21 = bits(&t5);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i2caa2bd41f18fd1a(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t20 = i315cf881aa9a2649(l, lid0, t5, x0, t19);
		}
		let t27 = words1(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t27[j] as usize * 80));
		let t28 = ix_on(t5, t2);
		let t29 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t28, 80);
		let t30: R<1>;
		let t31 = bits(&t5);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
				t33[j] = t35;
			}
			t30 = core::mem::transmute::<[u32; 8], R<1>>(t33);
		} else {
			t30 = ifffd04008e69d207(l, lid0, t5, x2);
		}
		let t36: R<1> = R([vaddq_u32(t29[0], t30[0])]);
		let t37 = words1(t2);
		stj_u32(t5, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = x2 + splat64(344u64);
		let t39: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
		let t41 = words1(t2);
		stj_u32(t5, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t41[j] as usize * 80));
		let t42 = x2 + splat64(348u64);
		let t43: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
		let t45 = words1(t2);
		stj_u32(t5, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t45[j] as usize * 80));
		let t46 = x2 + splat64(344u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t48 = t46 + splat64(48u64);
		let t49: [usize; 8] = core::array::from_fn(|j| t47[j].wrapping_add(48u64 as u64 as usize));
		let t50 = words1(t2);
		stj_u64(t5, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t50[j] as usize * 80));
		let t51 = splat64(0u64);
		let t52 = words1(t2);
		stj_u64(t5, t51, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t52[j] as usize * 80));
		let t53 = Z1;
		let t54 = words1(t2);
		stj_u32(t5, t53, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t54[j] as usize * 80));
		let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t5);
		for j in 0..8 { if t55[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t56 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t57 = words1(t2);
		stj_u8(live, t56, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t57[j] as usize * 80));
		let t58 = x2 + splat64(336u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61 = x2 + t60;
		let t62 = words1(t2);
		stj_u64(live, t61, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t62[j] as usize * 80));
		let t63 = x2 + splat64(344u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = words1(t2);
		stj_u64(live, t66, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t67[j] as usize * 80));
		let t68 = x2 + splat64(352u64);
		let t69: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
		let t71 = x2 + t70;
		let t72 = words1(t2);
		stj_u64(live, t71, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t72[j] as usize * 80));
		let t73 = ix_on(live, t2);
		let t74 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t73, 80);
		let t75: R<1>;
		let t76 = bits(&live);
		if t76.count_ones() <= 2 {
			let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t74);
			let mut t78 = [0u32; 8];
			let mut t79 = t76;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8);
				t78[j] = t80;
			}
			t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
		} else {
			t75 = i802454d4e888592b(l, lid0, live, t74);
		}
		let t81 = words1(t2);
		stj_u32(live, t75, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t81[j] as usize * 80));
		let t82 = x2 + splat64(444u64);
		let t83: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t84 = ldj_u32(|j| (t83[j] as *const u8) as *const u8);
		let t85 = words1(t2);
		stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 80));
		let t86 = ix_on(live, t2);
		let t87 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t86, 80);
		let t88 = Z1;
		let t89: R<1> = R([vcneq_u32(t87[0], t88[0])]);
		let t90 = x2 + splat64(392u64);
		let t91: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t92 = ldj_u64(|j| (t91[j] as *const u8) as *const u8);
		let t93 = ne64(t92, splat64(0u64));
		let t94: R<1> = R([vandq_u32(t89[0], t93[0])]);
		let mut t95 = Z2;
		let t96: R<1> = R([vandq_u32(live[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(live[0], t94[0])]);
		{
			let t98 = x2 + splat64(392u64);
			let t99: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t100 = ldj_u64(|j| (t99[j] as *const u8) as *const u8);
			let t101 = x2 + t100;
			t95 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t101[r], t95[r])));
		}
		{
			let t102 = splat64(0u64);
			t95 = R(core::array::from_fn(|r| vbslq_u32(t97[0], t102[r], t95[r])));
		}
		let t103 = words1(t2);
		stj_u64(live, t95, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t103[j] as usize * 80));
		let t104: R<1>;
		let t105 = bits(&live);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t107 = [0u32; 8];
			let mut t108 = t105;
			while t108 != 0 {
				let j = t108.trailing_zeros() as usize;
				t108 &= t108 - 1;
				let t109 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
				t107[j] = t109;
			}
			t104 = core::mem::transmute::<[u32; 8], R<1>>(t107);
		} else {
			t104 = i0922cf7e065fdad3(l, lid0, live, x2);
		}
		let t110 = words1(t2);
		stj_u32(live, t104, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t110[j] as usize * 80));
		let t111 = ix_on(live, t2);
		let t112 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t111, 80);
		let t113 = t112 + splat64(4u64);
		let t114 = lda_u32(t113, live);
		let t115 = splat(64u32);
		let t116: R<1> = R([vandq_u32(t114[0], t115[0])]);
		let t117: R<1> = R([vcneq_u32(t116[0], t88[0])]);
		let mut t118 = Z1;
		let t119: R<1> = R([vandq_u32(live[0], t117[0])]);
		let t120: R<1> = R([vbicq_u32(live[0], t117[0])]);
		if any(&t119) {
			let t121 = ix_on(t119, t2);
			let t122 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t121, 80);
			let t123 = t122 + splat64(208u64);
			let t124 = lda_u32(t123, t119);
			t118 = R([vbslq_u32(t119[0], t124[0], t118[0])]);
		}
		{
			let t125 = splat(4294967295u32);
			t118 = R([vbslq_u32(t120[0], t125[0], t118[0])]);
		}
		let t126 = words1(t2);
		stj_u32(live, t118, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t126[j] as usize * 80));
		let t127 = x2 + splat64(432u64);
		let t128: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t129 = ldj_u32(|j| (t128[j] as *const u8) as *const u8);
		let t130 = words1(t2);
		stj_u32(live, t129, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t130[j] as usize * 80));
		let t131 = x2 + splat64(436u64);
		let t132: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t133 = ldj_u32(|j| (t132[j] as *const u8) as *const u8);
		let t134 = words1(t2);
		stj_u32(live, t133, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t134[j] as usize * 80));
		let t135 = x2 + splat64(432u64);
		let t136: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t137 = t135 + splat64(48u64);
		let t138: [usize; 8] = core::array::from_fn(|j| t136[j].wrapping_add(48u64 as u64 as usize));
		let t139 = words1(t2);
		stj_u64(live, t137, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t139[j] as usize * 80));
		let t140 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t140[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865fa900732b7e2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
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
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = (x7 as i32) as u32;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	x11 = x8.wrapping_mul(8u32);
	x12 = x10.wrapping_add(x11);
	x13 = x5;
	x14 = x13.wrapping_mul(120u32);
	x15 = x12.wrapping_add(x14);
	x16 = (x0.wrapping_add((x15.wrapping_add(40u32) as u64) as usize) as *const u32).read_unaligned();
	x17 = (x16 as i32) as u32;
	x18 = x15.wrapping_add(40u32);
	x19 = x18 & (18446744073709551612u64 as u32);
	x20 = x17.wrapping_mul(4u32);
	x21 = x19.wrapping_add(x20);
	x22 = x6;
	x23 = x22.wrapping_mul(4u32);
	x24 = x21.wrapping_add(x23);
	x25 = (x0.wrapping_add((x24 as u64) as usize) as *const u32).read_unaligned();
	res = x25;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8662c43f4e55a1aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i8cdcd4922b1d51e5(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `delta_sort_from`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i869658fcd4733343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z1;
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x3[0], t4[0])]);
	}
	{
		t4 = R([vbslq_u32(t6[0], x2[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86bd19840e42dfa3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
	let mut t3 = [0u32; 8];
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `kctx`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86bfd904adce98a5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z1; 2];
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}


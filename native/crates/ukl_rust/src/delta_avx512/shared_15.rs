//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideaff6cb6c5d4053(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i48ac1d62708cd6e7(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = idda4d72611322189(l, lid0, t2, &mut (*x0), x2);
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(t3);
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 3u32, ((t5[16 + j] as u64) << 32 | t5[j] as u64) as i64, ((t6[j] as usize).wrapping_mul(1) as u64) as i64, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as i64, 0i64, 0i64, 0i64);
			}
		} else {
			let t9 = cat_w(lo(x2), Z1);
			let t10 = splat64(0i64 as u64);
			i0f063624a8c4b0a8(l, lid0, t2, x1b, x1i, 3u32, (*x0)[21], t9, t3, 0i64, t10, t10);
		}
	}
	let t11: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t11) {
		let t12 = splat(46u32);
		let t13: R<1> = R([vceqq_u32(x4[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t11[0], t13[0])]);
		if any(&t14) {
			let t15 = i7ed83c152c484a34(l, lid0, t14, &mut (*x0), x2);
			let t16 = Z1;
			let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(t14[0], t17[0])]);
			if any(&t18) {
				let mut t19 = t18;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					res = R([vbslq_u32(t19[0], t16[0], res[0])]);
					live = R([vbicq_u32(live[0], t19[0])]);
					t19 = R([vandq_u32(t19[0], live[0])]);
					if any(&t19) {
						let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t19 = R([vandq_u32(t19[0], t20[0])]);
					}
					if !any(&t19) { break; }
				}
			}
			let t21: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t21) {
				let t22 = i7ed83c152c484a34(l, lid0, t21, &mut (*x0), x2);
				let t23 = bits(&t21);
				if t23.count_ones() <= 2 {
					let t24 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
					let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let t26 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
					let mut t27 = t23;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 4u32, ((t24[16 + j] as u64) << 32 | t24[j] as u64) as i64, ((t25[j] as usize).wrapping_mul(1) as u64) as i64, ((t26[j] as usize).wrapping_mul(1) as u64) as i64, 0i64, 0i64, 0i64);
					}
				} else {
					let t28 = cat_w(lo(x2), Z1);
					let t29 = cat_w(lo(t22), Z1);
					let t30 = splat64(0i64 as u64);
					i0f063624a8c4b0a8(l, lid0, t21, x1b, x1i, 4u32, (*x0)[21], t28, t29, 0i64, t30, t30);
				}
			}
		}
		let t31: R<1> = R([vbicq_u32(t11[0], t13[0])]);
		if any(&t31) {
			let t32 = splat(44u32);
			let t33: R<1> = R([vceqq_u32(x4[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t31[0], t33[0])]);
			if any(&t34) {
				let t35 = i02b39790db7bb77f(l, lid0, t34, &mut (*x0), x2, &mut x5);
				let t36: R<1> = R([vmvnq_u32(t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				if any(&t37) {
					let mut t38 = t37;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t39 = splat(1u32);
						res = R([vbslq_u32(t38[0], t39[0], res[0])]);
						live = R([vbicq_u32(live[0], t38[0])]);
						t38 = R([vandq_u32(t38[0], live[0])]);
						if any(&t38) {
							let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t38 = R([vandq_u32(t38[0], t40[0])]);
						}
						if !any(&t38) { break; }
					}
				}
				let t41: R<1> = R([vandq_u32(t34[0], live[0])]);
				if any(&t41) {
					let t42 = bits(&t41);
					if t42.count_ones() <= 2 {
						let t43 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
						let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let t45 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
						let mut t46 = t42;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 5u32, ((t43[16 + j] as u64) << 32 | t43[j] as u64) as i64, ((t44[j] as usize).wrapping_mul(1) as u64) as i64, ((t45[16 + j] as u64) << 32 | t45[j] as u64) as i64, 0i64, 0i64, 0i64);
						}
					} else {
						let t47 = cat_w(lo(x2), Z1);
						let t48 = splat64(0i64 as u64);
						i0f063624a8c4b0a8(l, lid0, t41, x1b, x1i, 5u32, (*x0)[21], t47, x5, 0i64, t48, t48);
					}
				}
			}
			let t49: R<1> = R([vbicq_u32(t31[0], t33[0])]);
			if any(&t49) {
				let t50 = splat(43u32);
				let t51: R<1> = R([vceqq_u32(x4[0], t50[0])]);
				let t52: R<1> = R([vandq_u32(t49[0], t51[0])]);
				if any(&t52) {
					let t53 = bits(&t52);
					if t53.count_ones() <= 2 {
						let t54 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
						let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t56 = t53;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 6u32, ((t54[16 + j] as u64) << 32 | t54[j] as u64) as i64, ((t55[j] as usize).wrapping_mul(1) as u64) as i64, 0i64, 0i64, 0i64, 0i64);
						}
					} else {
						let t57 = cat_w(lo(x2), Z1);
						let t58 = splat64(0i64 as u64);
						i0f063624a8c4b0a8(l, lid0, t52, x1b, x1i, 6u32, (*x0)[21], t57, t58, 0i64, t58, t58);
					}
				}
				let t59: R<1> = R([vbicq_u32(t49[0], t51[0])]);
				if any(&t59) {
					let mut t60 = t59;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t60[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t61 = splat(2u32);
						res = R([vbslq_u32(t60[0], t61[0], res[0])]);
						live = R([vbicq_u32(live[0], t60[0])]);
						t60 = R([vandq_u32(t60[0], live[0])]);
						if any(&t60) {
							let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t60 = R([vandq_u32(t60[0], t62[0])]);
						}
						if !any(&t60) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t63 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t63[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `docs_seal`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `square_map_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie158f7a90d1c9e66(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z2;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<2>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			t12 = R([t13.0, t13.1]);
		} else {
			let t14 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t14, 8);
		}
		x14 = t12;
		let t15 = x14 * x14;
		let t16 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t16 as *mut u32).add(0), Reg2(t15[0], t15[1]));
		} else {
			stj_u64(live, t15, |j| (t16 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie19e89d2597f780d(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = i53c03162cf6633c4(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
	return res;
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie25c15c8f4d8ca93(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i5802e7b0d3e1ca53(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `rr_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie31ab69257be1706(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = if9959241832f8d67(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i0b136280c447bdd3(l, lid0, splat(u32::MAX), x0, t5[j]);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat64(x0 as usize as u64);
			t3 = i2ff77367b1c1ed89(l, lid0, t0, t9, x3);
		}
		let t10 = splat(x2);
		let t11: R<1> = R([vceqq_u32(t3[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			res = R([vbslq_u32(t12[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t14: R<1>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), x0, x1, t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			let t21 = splat(x1);
			t14 = i9aa1d53949db50ef(l, lid0, t13, t20, t21, x3);
		}
		x3 = t14;
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_xpasses_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie45c1871702ddc8a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15: u32 = 0;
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
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7c59c0dbdd9200f0(l, lid0, live, t11.as_ptr());
		let t16 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t17 = if0f919d1e21f7900(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t15.as_ptr() as *const u32).read_unaligned().wrapping_mul(t16));
		let t18 = i31094903b6b44f74(l, lid0, live, t13.as_ptr());
		x15 = ia4a1ab86f8177c7b(l, lid0, live, (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, t18);
		let t19 = splat(x15);
		let t20: R<1> = R([vcltq_u32(t0[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = i8193aa3baa35a18f(l, lid0, t21, t13.as_ptr());
			let t23: R<1>;
			let t24 = bits(&t21);
			if t24.count_ones() <= 2 {
				let mut t25 = [0u32; 16];
				let mut t26 = t24;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t13.as_ptr());
					t25[j] = t27;
				}
				t23 = core::mem::transmute::<[u32; 16], R<1>>(t25);
			} else {
				let t28 = i31094903b6b44f74(l, lid0, t21, t13.as_ptr());
				t23 = splat(t28);
			}
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t23);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					ic391731326a70e7b(l, lid0, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t30[j], x10.wrapping_add(j as u32));
				}
			} else {
				i629872b4d62a17a5(l, lid0, t21, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t23, x10);
			}
		}
		let t32: R<1> = R([vbicq_u32(live[0], t20[0])]);
		if any(&t32) {
			let t33 = if5998b2119306dbb(l, lid0, t32, t11.as_ptr(), x13);
			let t34 = i35cd6110cd1705aa(l, lid0, t32, t17.as_ptr(), t33.as_ptr());
			let t35 = i7c59c0dbdd9200f0(l, lid0, t32, t11.as_ptr());
			let t36: R<1>;
			let t37 = bits(&t32);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 16];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ibb398414e703c345(l, lid0, splat(u32::MAX), t13.as_ptr());
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				let t41 = ibb398414e703c345(l, lid0, t32, t13.as_ptr());
				t36 = splat(t41);
			}
			let t42 = splat((t35.as_ptr() as *const u32).read_unaligned());
			let t43: R<1> = R([vmulq_u32(t42[0], t36[0])]);
			let t44 = bits(&t32);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					i2f456f3044f14153(l, lid0, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t45[j], x10.wrapping_sub(x15).wrapping_add(j as u32));
				}
			} else {
				ic269844a8aacb6cb(l, lid0, t32, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t43, x10.wrapping_sub(x15));
			}
		}
	}
}

/// `rr_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4743477d8f67540(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i01db6121af90ccc3(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i0b136280c447bdd3(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			t3 = i2ff77367b1c1ed89(l, lid0, t0, x0, x3);
		}
		let t10 = splat(x2);
		let t11: R<1> = R([vceqq_u32(t3[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			res = R([vbslq_u32(t12[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t14: R<1>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t14 = i9aa1d53949db50ef(l, lid0, t13, x0, x1, x3);
		}
		x3 = t14;
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_sg_inclusive_sum_total`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie48d075a382fb305(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = icd8e507a95feb1e1(l, lid0, live, x0, x1);
	let t0 = splat(15u32);
	let t1 = i598495a9c52a294f(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	res = x3;
	return res;
}

/// `scan_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4aed2f90196823d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, mut x3: R<1>) -> [[u8; 32]; 16] {
	let mut x11 = [[0u8; 56]; 16];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x4_26: u16 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [Z1; 13];
	let mut live = k;
	let mut res: [[u8; 32]; 16] = [[0u8; 32]; 16];
	if !any(&live) { return res; }
	x4_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x4_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x4_28 = t0;
	let t1: R<1> = R([vcltq_u32(x3[0], x2[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ie607bbebe758a2a0(l, lid0, t2, (x0.wrapping_add(24usize) as *const *const u8).read_unaligned(), x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 24);
		x4_0 = R([vbslq_u32(t2[0], t6[0], x4_0[0])]);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t7, 24);
		x4_4 = R([vbslq_u32(t2[0], t8[0], x4_4[0])]);
		let t9 = ix_on(t2, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		x4_8 = R([vbslq_u32(t2[0], t10[0], x4_8[0])]);
		let t11 = ix_on(t2, t4);
		let t12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t11, 24);
		x4_12 = R([vbslq_u32(t2[0], t12[0], x4_12[0])]);
		let t13 = ix_on(t2, t4);
		let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t13, 24);
		x4_16 = R([vbslq_u32(t2[0], t14[0], x4_16[0])]);
		let t15 = ix_on(t2, t4);
		let t16 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(20) as *const u8, t15, 24);
		x4_20 = R([vbslq_u32(t2[0], t16[0], x4_20[0])]);
		let mut t17 = [[0u8; 32]; 16];
		let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x4_0);
		let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x4_4);
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
		let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4_16);
		let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x4_20);
		let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
		let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x4_25);
		let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x4_28);
		for j in 0..16 { (t17[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t18[j]); (t17[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t17[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t22[j]); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t23[j]); (t17[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t24[j] != 0); (t17[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t25[j] != 0); (t17[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t17[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t26[j]); }
		let t27 = core::mem::transmute::<R<1>, [u32; 16]>(t2);
		for j in 0..16 { if t27[j] != 0 { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x3 = R([vsubq_u32(x3[0], x2[0])]);
		x5 = (x1.wrapping_add(344usize) as *const u32).read_unaligned();
		x6 = (x1.wrapping_add(348usize) as *const u32).read_unaligned();
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x3[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = i6e79adbd32c800ab(l, lid0, t30, x1, 488u32, 488u32.wrapping_add(x5));
			let t32 = splat((t31.as_ptr() as *const u32).read_unaligned());
			x4_0 = R([vbslq_u32(t30[0], t32[0], x4_0[0])]);
			let t33 = splat((t31.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x4_4 = R([vbslq_u32(t30[0], t33[0], x4_4[0])]);
			let t34 = splat((t31.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x4_8 = R([vbslq_u32(t30[0], t34[0], x4_8[0])]);
			let t35 = splat((t31.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x4_12 = R([vbslq_u32(t30[0], t35[0], x4_12[0])]);
			let t36 = splat((t31.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x4_16 = R([vbslq_u32(t30[0], t36[0], x4_16[0])]);
			let t37 = splat((t31.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x4_20 = R([vbslq_u32(t30[0], t37[0], x4_20[0])]);
			let t38 = splat(336u32);
			x4_28 = R([vbslq_u32(t30[0], t38[0], x4_28[0])]);
			let mut t39 = [[0u8; 32]; 16];
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x4_0);
			let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x4_4);
			let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x4_16);
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x4_20);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x4_25);
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(x4_28);
			for j in 0..16 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); (t39[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t42[j]); (t39[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t43[j]); (t39[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t44[j]); (t39[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t45[j]); (t39[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t46[j] != 0); (t39[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t47[j] != 0); (t39[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t39[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t48[j]); }
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
			for j in 0..16 { if t49[j] != 0 { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t50 = splat(1u32);
			let t51: R<1> = R([vceqq_u32(x3[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			if any(&t52) {
				let t53 = i6e79adbd32c800ab(l, lid0, t52, x1, 488u32.wrapping_add(x5), 488u32.wrapping_add(x5).wrapping_add(x6));
				let t54 = splat((t53.as_ptr() as *const u32).read_unaligned());
				x4_0 = R([vbslq_u32(t52[0], t54[0], x4_0[0])]);
				let t55 = splat((t53.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x4_4 = R([vbslq_u32(t52[0], t55[0], x4_4[0])]);
				let t56 = splat((t53.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x4_8 = R([vbslq_u32(t52[0], t56[0], x4_8[0])]);
				let t57 = splat((t53.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x4_12 = R([vbslq_u32(t52[0], t57[0], x4_12[0])]);
				let t58 = splat((t53.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x4_16 = R([vbslq_u32(t52[0], t58[0], x4_16[0])]);
				let t59 = splat((t53.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x4_20 = R([vbslq_u32(t52[0], t59[0], x4_20[0])]);
				let t60 = splat(340u32);
				x4_28 = R([vbslq_u32(t52[0], t60[0], x4_28[0])]);
				let mut t61 = [[0u8; 32]; 16];
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x4_0);
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x4_4);
				let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
				let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
				let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x4_16);
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x4_20);
				let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x4_25);
				let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x4_28);
				for j in 0..16 { (t61[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t62[j]); (t61[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t61[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t66[j]); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t67[j]); (t61[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t68[j] != 0); (t61[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t69[j] != 0); (t61[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t61[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t70[j]); }
				let t71 = core::mem::transmute::<R<1>, [u32; 16]>(t52);
				for j in 0..16 { if t71[j] != 0 { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				let t72 = splat(2u32);
				let t73: R<1> = R([vsubq_u32(x3[0], t72[0])]);
				x7 = R([vshlq_u32(t73[0], vdupq_n_s32(-1))]);
				let t74: R<2>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t77 = [0u32; 32];
					let mut t78 = t75;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i549b476427d77a98(l, lid0, splat(u32::MAX), x0, t76[j]);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[16 + j] = (t80 >> 32) as u32;
					}
					t74 = core::mem::transmute::<[u32; 32], R<2>>(t77);
				} else {
					let t81 = splat64(x0 as usize as u64);
					t74 = iadd55a9bdecd8be8(l, lid0, live, t81, x7);
				}
				x8 = R([t74[0]]);
				let t82: R<1> = R([vsubq_u32(x3[0], t72[0])]);
				let t83: R<1> = R([vandq_u32(t82[0], vdupq_n_u32(1u32))]);
				let t84 = splat(4u32);
				let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
				let t86: R<1> = R([vaddq_u32(x8[0], t85[0])]);
				let t87 = ix_on(live, t86);
				x9 = ld_u32(x1 as *const u8, t87, 1);
				let t88: R<1> = R([vsubq_u32(x3[0], t72[0])]);
				let t89: R<1> = R([vandq_u32(t88[0], vdupq_n_u32(1u32))]);
				x10 = R([vceqq_u32(t89[0], t50[0])]);
				let mut t90 = Z1;
				let t91: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t92: R<1> = R([vbicq_u32(live[0], x10[0])]);
				{
					t90 = R([vbslq_u32(t91[0], t84[0], t90[0])]);
				}
				{
					t90 = R([vbslq_u32(t92[0], t28[0], t90[0])]);
				}
				x4_28 = R([vaddq_u32(x8[0], t90[0])]);
				let mut t93 = Z1;
				let t94: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t95: R<1> = R([vbicq_u32(live[0], x10[0])]);
				{
					let t96: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t97: R<1> = R([vshrq_n_u32::<31>(t96[0])]);
					t93 = R([vbslq_u32(t94[0], t97[0], t93[0])]);
				}
				{
					let t98: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t99 = splat(4294967294u32);
					let t100: R<1> = R([vceqq_u32(x9[0], t99[0])]);
					let t101: R<1> = R([vorrq_u32(t98[0], t100[0])]);
					let t102: R<1> = R([vshrq_n_u32::<31>(t101[0])]);
					t93 = R([vbslq_u32(t95[0], t102[0], t93[0])]);
				}
				x4_24 = R([vtstq_u32(t93[0], t93[0])]);
				let t103: R<1> = R([vmvnq_u32(x4_24[0])]);
				let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
				if any(&t104) {
					let t105 = i6e79adbd32c800ab(l, lid0, t104, x1, 0u32, 0u32);
					let t106 = splat((t105.as_ptr() as *const u32).read_unaligned());
					x4_0 = R([vbslq_u32(t104[0], t106[0], x4_0[0])]);
					let t107 = splat((t105.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x4_4 = R([vbslq_u32(t104[0], t107[0], x4_4[0])]);
					let t108 = splat((t105.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x4_8 = R([vbslq_u32(t104[0], t108[0], x4_8[0])]);
					let t109 = splat((t105.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x4_12 = R([vbslq_u32(t104[0], t109[0], x4_12[0])]);
					let t110 = splat((t105.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x4_16 = R([vbslq_u32(t104[0], t110[0], x4_16[0])]);
					let t111 = splat((t105.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x4_20 = R([vbslq_u32(t104[0], t111[0], x4_20[0])]);
					let mut t112 = [[0u8; 32]; 16];
					let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x4_0);
					let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x4_4);
					let t115 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
					let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
					let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x4_16);
					let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x4_20);
					let t119 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
					let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x4_25);
					let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x4_28);
					for j in 0..16 { (t112[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t113[j]); (t112[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t114[j]); (t112[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t115[j]); (t112[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t116[j]); (t112[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t119[j] != 0); (t112[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t120[j] != 0); (t112[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t112[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t121[j]); }
					let t122 = core::mem::transmute::<R<1>, [u32; 16]>(t104);
					for j in 0..16 { if t122[j] != 0 { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], t104[0])]);
				}
				if any(&live) {
					let t123 = ibb5e46a6c1ba1c89(l, lid0, live, x0, x7);
					let t124 = core::mem::transmute::<R<1>, [u32; 16]>(live);
					for j in 0..16 { if t124[j] != 0 { core::ptr::copy(((t123.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t125 = Z1;
					let t126: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t127: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t126) {
						let t128 = iota(0u32);
						let t129 = ix_on(t126, t128);
						let t130 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t129, 56);
						t125 = R([vbslq_u32(t126[0], t130[0], t125[0])]);
					}
					if any(&t127) {
						let t131 = iota(0u32);
						let t132 = ix_on(t127, t131);
						let t133 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t132, 56);
						t125 = R([vbslq_u32(t127[0], t133[0], t125[0])]);
					}
					x4_24 = R([vtstq_u32(t125[0], t125[0])]);
					let t134: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					x4_25 = R([vorrq_u32(x10[0], t134[0])]);
					let mut t135 = Z2;
					let t136: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t137: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t138 = iota(0u32);
						let t139: R<1> = R([vmulq_u32(t138[0], vdupq_n_u32(56))]);
						let t140: R<1> = R([vmulhiq_u32(t138[0], vdupq_n_u32(56))]);
						let t141 = cat_w(lo(t139), lo(t140));
						let t142 = splat64((x11.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t141;
						let t143 = cat_w(lo(t142), hi(t142));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t136[0], t143[r], t135[r])));
					}
					{
						let t144 = iota(0u32);
						let t145: R<1> = R([vmulq_u32(t144[0], vdupq_n_u32(56))]);
						let t146: R<1> = R([vmulhiq_u32(t144[0], vdupq_n_u32(56))]);
						let t147 = cat_w(lo(t145), lo(t146));
						let t148 = splat64((x11.as_mut_ptr() as *const u8) as usize as u64) + t147;
						let t149 = cat_w(lo(t148), hi(t148));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t137[0], t149[r], t135[r])));
					}
					x4_0 = lda_u32(t135, live);
					let t150 = t135 + splat64(4u64);
					x4_4 = lda_u32(t150, live);
					let t151 = t135 + splat64(8u64);
					x4_8 = lda_u32(t151, live);
					let t152 = t135 + splat64(12u64);
					x4_12 = lda_u32(t152, live);
					let t153 = t135 + splat64(16u64);
					x4_16 = lda_u32(t153, live);
					let t154 = t135 + splat64(20u64);
					x4_20 = lda_u32(t154, live);
					let mut t155 = [[0u8; 32]; 16];
					let t156 = core::mem::transmute::<R<1>, [u32; 16]>(x4_0);
					let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x4_4);
					let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
					let t159 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
					let t160 = core::mem::transmute::<R<1>, [u32; 16]>(x4_16);
					let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x4_20);
					let t162 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
					let t163 = core::mem::transmute::<R<1>, [u32; 16]>(x4_25);
					let t164 = core::mem::transmute::<R<1>, [u32; 16]>(x4_28);
					for j in 0..16 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t162[j] != 0); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t163[j] != 0); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t164[j]); }
					let t165 = core::mem::transmute::<R<1>, [u32; 16]>(live);
					for j in 0..16 { if t165[j] != 0 { res[j] = (((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `sk_label_remove`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5e020b68873c273(l: &Launch, lid0: u32, x0: *const u8, x1: i64, mut x2: u64) {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic86c2a1443783790(l, lid0, x1);
	if !(t0) {
		return;
	}
	x3 = i11b734baa9597c59(l, lid0, x0, x1);
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	let t1: u64;
	if ((x2) < (x4)) {
		t1 = x2;
	} else {
		t1 = x4;
	}
	x2 = t1;
	let mut t2: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
	if !t2 {
		t2 = x2 == 0u64;
	}
	if t2 {
		return;
	}
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_sub(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_sub(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2 as i64));
	if ((x4) == (x2)) {
		let t3 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
		(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
}

/// `rr_lang_name`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie607bbebe758a2a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 24]; 16] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z1;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1: R<1> = R([vcgtq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], t6[0])]);
		let t9 = splat(x4);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = R([vbslq_u32(t3[0], t12[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], t0[0], t2[0])]);
	}
	let t13 = splat(x5);
	x6_8 = R([vaddq_u32(t13[0], t2[0])]);
	let t14 = splat(4u32);
	let t15: R<1> = R([vmulq_u32(t14[0], x1[0])]);
	let t16 = splat(x4);
	let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = R([vaddq_u32(t20[0], t19[0])]);
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 16];
	let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x6_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x6_12);
	for j in 0..16 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..16 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie645b4b6c0345c91(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: R<1> = R([x2[0]]);
	let t7 = t5 + cat_w(t6, Z1);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14: R<1> = R([vaddq_u32(x2[0], t13[0])]);
		x3 = R([vbslq_u32(t12[0], t14[0], x3[0])]);
		x4 = R([vbslq_u32(t12[0], x3[0], x4[0])]);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words1(x4);
					t21[j] = x4_j as u32;
					x4 = regs1(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 24);
			let t24: R<1> = R([vcltq_u32(x4[0], t23[0])]);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: R<1> = R([x4[0]]);
			let t28 = t26 + cat_w(t27, Z1);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31: R<1> = R([vcneq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t24[0], t31[0])]);
			t15 = R([vandq_u32(t15[0], t32[0])]);
			if !any(&t15) { break; }
			let t33: R<1> = R([vandq_u32(t15[0], live[0])]);
			let t34 = x4;
			x4 = R([vsubq_u32(x4[0], t33[0])]);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
		let t37: R<1> = R([vcltq_u32(x4[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t12[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t12[0], t37[0])]);
		{
			let t41: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], x4[0], t38[0])]);
		}
		x5 = R([vbslq_u32(t12[0], t38[0], x5[0])]);
	}
	let t42: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t42) {
		x3 = R([vbslq_u32(t42[0], x2[0], x3[0])]);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47: R<1>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
			let mut t52 = [0u32; 16];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
		} else {
			t47 = i10dfb54ebaf6a1b2(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = R([vbslq_u32(t42[0], t47[0], x5[0])]);
		x4 = R([vbslq_u32(t42[0], t47[0], x4[0])]);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x4[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(t42[0], t56[0])]);
		{
			res = R([vbslq_u32(t57[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t57[0])]);
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 24);
		let t60: R<1>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t65 = [0u32; 16];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = core::mem::transmute::<[u32; 16], R<1>>(t65);
		} else {
			t60 = i44b6451f94dd9343(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t68 = splat(4294967295u32);
		let t69: R<1> = R([vceqq_u32(x6[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
		{
			res = R([vbslq_u32(t70[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], t70[0])]);
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72: R<1> = R([vcgeq_u32(x6[0], t71[0])]);
			let t73 = splat(56320u32);
			let t74: R<1> = R([vcltq_u32(x6[0], t73[0])]);
			let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 24);
			let t80: R<1> = R([vcltq_u32(t77[0], t79[0])]);
			let t81: R<1> = R([vandq_u32(t75[0], t80[0])]);
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 24);
			let t84: R<1> = R([x5[0]]);
			let t85 = t83 + cat_w(t84, Z1);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([vandq_u32(t81[0], t88[0])]);
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 24);
			let t92: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t93: R<1> = R([t92[0]]);
			let t94 = t91 + cat_w(t93, Z1);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vandq_u32(t89[0], t97[0])]);
			let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 24);
				let t102 = splat(2u32);
				let t103: R<1> = R([vaddq_u32(x5[0], t102[0])]);
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 24);
				let t106: R<1>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<2>, [u32; 32]>(t101);
					let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
					let t110 = core::mem::transmute::<R<1>, [u32; 16]>(t105);
					let mut t111 = [0u32; 16];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t108[16 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = core::mem::transmute::<[u32; 16], R<1>>(t111);
				} else {
					t106 = i10dfb54ebaf6a1b2(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114: R<1> = R([vceqq_u32(x7[0], t68[0])]);
				let mut t115 = Z1;
				let t116: R<1> = R([vandq_u32(t99[0], t114[0])]);
				let t117: R<1> = R([vbicq_u32(t99[0], t114[0])]);
				{
					t115 = R([vbslq_u32(t116[0], t68[0], t115[0])]);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 24);
					let t120: R<1> = R([vaddq_u32(x5[0], t102[0])]);
					let t121: R<1>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<2>, [u32; 32]>(t119);
						let t124 = core::mem::transmute::<R<1>, [u32; 16]>(t120);
						let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t126 = [0u32; 16];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t123[16 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = core::mem::transmute::<[u32; 16], R<1>>(t126);
					} else {
						t121 = i44b6451f94dd9343(l, lid0, t117, t119, t120, x7);
					}
					t115 = R([vbslq_u32(t117[0], t121[0], t115[0])]);
				}
				x8 = t115;
				let t129: R<1> = R([vcgeq_u32(x8[0], t73[0])]);
				let t130 = splat(57344u32);
				let t131: R<1> = R([vcltq_u32(x8[0], t130[0])]);
				let t132: R<1> = R([vandq_u32(t129[0], t131[0])]);
				let t133: R<1> = R([vandq_u32(t99[0], t132[0])]);
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t133[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t134: R<1> = R([vsubq_u32(x6[0], t71[0])]);
					let t135: R<1> = R([vshlq_u32(t134[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t136 = splat(65536u32);
					let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
					let t138: R<1> = R([vsubq_u32(x8[0], t73[0])]);
					let t139: R<1> = R([vaddq_u32(t137[0], t138[0])]);
					res = R([vbslq_u32(t133[0], t139[0], res[0])]);
					live = R([vbicq_u32(live[0], t133[0])]);
				}
			}
			if any(&live) {
				let t140: R<1>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t143 = [0u32; 16];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = core::mem::transmute::<[u32; 16], R<1>>(t143);
				} else {
					t140 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t146 = Z1;
				let t147: R<1> = R([vandq_u32(live[0], t140[0])]);
				let t148: R<1> = R([vbicq_u32(live[0], t140[0])]);
				{
					t146 = R([vbslq_u32(t147[0], x6[0], t146[0])]);
				}
				{
					t146 = R([vbslq_u32(t148[0], t68[0], t146[0])]);
				}
				res = R([vbslq_u32(live[0], t146[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `text_it`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie66b65b1283b46b7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 40] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut x1_16: u32 = 0;
	let mut x1_20: u32 = 0;
	let mut x1_24: u32 = 0;
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x1_0 = (x0 as *const u32).read_unaligned();
	x1_4 = (x0.wrapping_add(4) as *const u32).read_unaligned();
	x1_8 = (x0.wrapping_add(8) as *const u32).read_unaligned();
	x1_12 = (x0.wrapping_add(12) as *const u32).read_unaligned();
	x1_16 = (x0.wrapping_add(16) as *const u32).read_unaligned();
	x1_20 = (x0.wrapping_add(20) as *const u32).read_unaligned();
	x1_24 = a0;
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t0 = [0u8; 40];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x1_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36);
	res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `merge_ranges_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6a60ed17bb39068(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7c59c0dbdd9200f0(l, lid0, live, t11.as_ptr());
		let t16 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t17 = if0f919d1e21f7900(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t15.as_ptr() as *const u32).read_unaligned().wrapping_mul(t16));
		let t18 = icc6aaa53443cdadb(l, lid0, live, t11.as_ptr());
		let t19 = splat(t18.wrapping_add(8u32));
		let t20: R<1> = R([vcltq_u32(t0[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22: R<1>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 16];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), t11.as_ptr());
					t24[j] = t26;
				}
				t22 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				let t27 = icc6aaa53443cdadb(l, lid0, t21, t11.as_ptr());
				t22 = splat(t27);
			}
			let t28 = i13e89c405610e99f(l, lid0, t21, x13, t22);
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let mut t30 = t29;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if06b8ef10f4b7d90(l, lid0, x13, t17.as_ptr(), t28.as_ptr(), x10.wrapping_add(j as u32));
				}
			} else {
				ie768023e0a86af06(l, lid0, t21, x13, t17.as_ptr(), t28.as_ptr(), x10);
			}
		}
		let t31 = i7c59c0dbdd9200f0(l, lid0, live, t11.as_ptr());
		let t32 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t33 = splat((t31.as_ptr() as *const u32).read_unaligned().wrapping_mul(t32));
		let t34: R<1> = R([vcltq_u32(t0[0], t33[0])]);
		let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
		if any(&t35) {
			let t36 = if5998b2119306dbb(l, lid0, t35, t11.as_ptr(), x13);
			let t37: R<1>;
			let t38 = bits(&t35);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 16];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = ied48224a11c59d7f(l, lid0, t35, (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
				t37 = splat(t42);
			}
			let t43 = bits(&t35);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					i25432885782b10cc(l, lid0, x13, t17.as_ptr(), t36.as_ptr(), t44[j], x10.wrapping_add(j as u32));
				}
			} else {
				id0d97e320da85bc2(l, lid0, t35, x13, t17.as_ptr(), t36.as_ptr(), t37, x10);
			}
		}
	}
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6d18cbf1fdf66ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i59910934b130bc4e(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], t0[0])]);
	let t3 = splat(336u32);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie70256970ca01312(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if5c15a5f41bac35a(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie713fe6cb41d6eb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_claim_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie76615f46834bd49(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = R([vaddq_u32(x3[0], t0[0])]);
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x5[0], t1[0])]);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(20u32);
	let t5: R<1> = R([vaddq_u32(x5[0], t4[0])]);
	let t6 = ix_on(live, t5);
	x7 = ld_u32(x0 as *const u8, t6, 1);
	let t7 = splat(24u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	x8 = ife8caae31023a113(l, lid0, live, x0, t8, 8u32);
	let t9 = splat(12u32);
	let t10: R<1> = R([vaddq_u32(x5[0], t9[0])]);
	let t11 = ix_on(live, t10);
	x9 = ld_u32(x0 as *const u8, t11, 1);
	let mut t12 = live;
	loop {
		let t13: R<2>;
		let t14 = bits(&t12);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t17 = [0u32; 32];
			let mut t18 = t14;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i0574360066bd113d(l, lid0, splat(u32::MAX), t15[j], t16[j]);
				let t20: u64 = t19;
				t17[j] = t20 as u32;
				t17[16 + j] = (t20 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			t13 = ib50a5158d0793bd1(l, lid0, t12, x9, x6);
		}
		let t21: R<1> = R([x4[0]]);
		let t22 = lt64(t13, cat_w(t21, Z1));
		t12 = R([vandq_u32(t12[0], t22[0])]);
		if !any(&t12) { break; }
		let t23: R<2>;
		let t24 = bits(&t12);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t27 = [0u32; 32];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ib4bfce1b1ede9047(l, lid0, splat(u32::MAX), t25[j], t26[j]);
				let t30: u64 = t29;
				t27[j] = t30 as u32;
				t27[16 + j] = (t30 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 32], R<2>>(t27);
		} else {
			t23 = i75b98f2d17020c08(l, lid0, t12, x9, x6);
		}
		x10 = R([t23[0]]);
		x11 = 0u32;
		let mut t31 = t12;
		loop {
			let t32 = splat(x11);
			let t33: R<1> = R([vcltq_u32(t32[0], x7[0])]);
			t31 = R([vandq_u32(t31[0], t33[0])]);
			if !any(&t31) { break; }
			let t34 = splat(x11.wrapping_mul(776u32));
			x12 = R([vaddq_u32(x8[0], t34[0])]);
			let t35 = Z1;
			let t36: R<1> = R([vaddq_u32(x12[0], t35[0])]);
			let t37 = ix_on(t31, t36);
			let t38 = ld_u32(x0 as *const u8, t37, 1);
			x13 = R([vmulq_u32(x10[0], t38[0])]);
			let t39 = splat(16384u32);
			let t40: R<1> = R([vcgeq_u32(x13[0], t39[0])]);
			let mut t41 = Z1;
			let t42: R<1> = R([vandq_u32(t31[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(t31[0], t40[0])]);
			{
				t41 = R([vbslq_u32(t42[0], t39[0], t41[0])]);
			}
			{
				let t44 = splat(64u32);
				t41 = R([vbslq_u32(t43[0], t44[0], t41[0])]);
			}
			x14 = i832fc4af2852afcf(l, lid0, t31, arg5, x2, x13, t41);
			let t45 = splat(4294967295u32);
			let t46: R<1> = R([vceqq_u32(x14[0], t45[0])]);
			let t47: R<1> = R([vandq_u32(t31[0], t46[0])]);
			{
				let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t47[0], t48[0], res[0])]);
				live = R([vbicq_u32(live[0], t47[0])]);
			}
			let t49: R<1> = R([vandq_u32(t31[0], live[0])]);
			if any(&t49) {
				let t50: R<1> = R([x14[0]]);
				let t51: R<1> = R([x12[0]]);
				let t52 = cat_w(t50, Z1) - cat_w(t51, Z1);
				let t53: R<1> = R([vaddq_u32(x12[0], t1[0])]);
				let t54: R<1> = R([vmulq_u32(t1[0], x9[0])]);
				let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
				let t56 = words1(t55);
				stj_u64(t49, t52, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
			}
			let t57: R<1> = R([vandq_u32(t31[0], live[0])]);
			let t58 = x11;
			x11 = x11.wrapping_add(1u32);
			t31 = R([vandq_u32(t31[0], live[0])]);
		}
		let t59: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t59) {
			let t60 = splat(1u32);
			let t61: R<1> = R([vaddq_u32(x9[0], t60[0])]);
			let t62: R<1> = R([vaddq_u32(x5[0], t9[0])]);
			let t63 = words1(t62);
			stj_u32(t59, t61, |j| (x0 as *mut u8).add(t63[j] as usize * 1));
			let t64: R<1> = R([vaddq_u32(x9[0], t60[0])]);
			let t65: R<2>;
			let t66 = bits(&t59);
			if t66.count_ones() <= 2 {
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t64);
				let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t69 = [0u32; 32];
				let mut t70 = t66;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71 = i0574360066bd113d(l, lid0, splat(u32::MAX), t67[j], t68[j]);
					let t72: u64 = t71;
					t69[j] = t72 as u32;
					t69[16 + j] = (t72 >> 32) as u32;
				}
				t65 = core::mem::transmute::<[u32; 32], R<2>>(t69);
			} else {
				t65 = ib50a5158d0793bd1(l, lid0, t59, t64, x6);
			}
			let t73: R<1> = R([t65[0]]);
			let t74 = splat(4u32);
			let t75: R<1> = R([vaddq_u32(x5[0], t74[0])]);
			let t76 = words1(t75);
			stj_u32(t59, t73, |j| (x0 as *mut u8).add(t76[j] as usize * 1));
		}
		let t77: R<1> = R([vandq_u32(t12[0], live[0])]);
		let t78 = splat(1u32);
		let t79: R<1> = R([vaddq_u32(x9[0], t78[0])]);
		let t80 = x9;
		x9 = t79;
		t12 = R([vandq_u32(t12[0], live[0])]);
	}
	if any(&live) {
		let t81 = Z1;
		let t82: R<1> = R([vaddq_u32(x5[0], t81[0])]);
		let t83 = ix_on(live, t82);
		let t84 = ld_u32(x0 as *const u8, t83, 1);
		let t85: R<1> = R([vaddq_u32(t84[0], x4[0])]);
		let t86 = words1(t82);
		stj_u32(live, t85, |j| (x0 as *mut u8).add(t86[j] as usize * 1));
		let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t87[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_ranges`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie768023e0a86af06(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z1;
	x4 = t0;
	x5 = iota(x3);
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= (x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x4);
				t8[j] = x4_j as u32;
				x4 = regs1(t8);
				let mut t9 = words1(x5);
				t9[j] = x5_j as u32;
				x5 = regs1(t9);
				let mut t10 = words1(x6);
				t10[j] = x6_j as u32;
				x6 = regs1(t10);
			}
			break;
		}
		let t11 = ix_on(t1, x4);
		let t12 = x2.wrapping_add(12usize) as *const u32;
		let mut t13 = Z1;
		let t14 = words1(t11);
		t13 = ldj_u32(|j| t12.add(t14[j] as usize) as *const u8);
		let t15: R<1> = R([vcgeq_u32(x5[0], t13[0])]);
		t1 = R([vandq_u32(t1[0], t15[0])]);
		if !any(&t1) { break; }
		let t16 = ix_on(t1, x4);
		let t17 = x2.wrapping_add(12usize) as *const u32;
		let mut t18 = Z1;
		let t19 = words1(t16);
		t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
		let t20 = ix_on(t1, x4);
		let t21 = x2.wrapping_add(24usize) as *const u32;
		let mut t22 = Z1;
		let t23 = words1(t20);
		t22 = ldj_u32(|j| t21.add(t23[j] as usize) as *const u8);
		let t24: R<1> = R([vmulq_u32(t18[0], t22[0])]);
		let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		x6 = R([vbslq_u32(t1[0], t25[0], x6[0])]);
		let t26 = ix_on(t1, x4);
		let t27 = x2.wrapping_add(12usize) as *const u32;
		let mut t28 = Z1;
		let t29 = words1(t26);
		t28 = ldj_u32(|j| t27.add(t29[j] as usize) as *const u8);
		let t30: R<1> = R([vsubq_u32(x5[0], t28[0])]);
		x5 = R([vbslq_u32(t1[0], t30[0], x5[0])]);
		let t31 = x4;
		x4 = R([vsubq_u32(x4[0], t1[0])]);
	}
	let t32 = ix_on(live, x4);
	let t33 = x2.wrapping_add(24usize) as *const u32;
	let mut t34 = Z1;
	let t35 = words1(t32);
	t34 = ldj_u32(|j| t33.add(t35[j] as usize) as *const u8);
	let t36: R<1> = R([vmulq_u32(x5[0], t34[0])]);
	x6 = R([vaddq_u32(x6[0], t36[0])]);
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t37 = live;
	loop {
		let t38 = bits(&t37);
		if t38.count_ones() <= 2 {
			let mut t39 = t38;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut x4_j: u32 = t40[j];
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut x6_j: u32 = t41[j];
				let t42 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
				let mut x7_j: i64 = ((t42[16 + j] as u64) << 32 | t42[j] as u64) as i64;
				let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
				let mut x8_j: i64 = ((t43[16 + j] as u64) << 32 | t43[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
				let mut x10_j: i64 = ((t44[16 + j] as u64) << 32 | t44[j] as u64) as i64;
				let t45 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut x11_j: i64 = ((t45[16 + j] as u64) << 32 | t45[j] as u64) as i64;
				loop {
					if !(x9_j < (x2.wrapping_add(24usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
					x10_j = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t46: i64;
					if ((x10_j) < (x7_j)) {
						t46 = x10_j;
					} else {
						t46 = x7_j;
					}
					x7_j = t46;
					let t47: i64;
					if ((x11_j) > (x8_j)) {
						t47 = x11_j;
					} else {
						t47 = x8_j;
					}
					x8_j = t47;
					let t48 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t49 = words2(x7);
				t49[j] = x7_j as u32;
				t49[16 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs2(t49);
				let mut t50 = words2(x8);
				t50[j] = x8_j as u32;
				t50[16 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs2(t50);
				let mut t51 = words2(x10);
				t51[j] = x10_j as u32;
				t51[16 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs2(t51);
				let mut t52 = words2(x11);
				t52[j] = x11_j as u32;
				t52[16 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs2(t52);
			}
			break;
		}
		let t53 = ix_on(t37, x4);
		let t54 = x2.wrapping_add(24usize) as *const u32;
		let mut t55 = Z1;
		let t56 = words1(t53);
		t55 = ldj_u32(|j| t54.add(t56[j] as usize) as *const u8);
		let t57 = splat(x9);
		let t58: R<1> = R([vcltq_u32(t57[0], t55[0])]);
		t37 = R([vandq_u32(t37[0], t58[0])]);
		if !any(&t37) { break; }
		let t59 = splat(x9);
		let t60: R<1> = R([vaddq_u32(x6[0], t59[0])]);
		let t61 = splat(16u32);
		let t62: R<1> = R([vmulq_u32(t61[0], t60[0])]);
		let t63 = splat(a1);
		let t64: R<1> = R([vaddq_u32(t63[0], t62[0])]);
		let t65 = ix_on(t37, t64);
		x10 = ld_u64(a0 as *const u8, t65, 1);
		let t66 = splat(x9);
		let t67: R<1> = R([vaddq_u32(x6[0], t66[0])]);
		let t68: R<1> = R([vmulq_u32(t61[0], t67[0])]);
		let t69: R<1> = R([vaddq_u32(t63[0], t68[0])]);
		let t70 = splat(8u32);
		let t71: R<1> = R([vaddq_u32(t69[0], t70[0])]);
		let t72 = ix_on(t37, t71);
		x11 = ld_u64(a0 as *const u8, t72, 1);
		let t73 = lt64s(x10, x7);
		let mut t74 = Z2;
		let t75: R<1> = R([vandq_u32(t37[0], t73[0])]);
		let t76: R<1> = R([vbicq_u32(t37[0], t73[0])]);
		{
			t74 = R(core::array::from_fn(|r| vbslq_u32(t75[0], x10[r], t74[r])));
		}
		{
			t74 = R(core::array::from_fn(|r| vbslq_u32(t76[0], x7[r], t74[r])));
		}
		x7 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t74[r], x7[r])));
		let t77 = lt64s(x8, x11);
		let mut t78 = Z2;
		let t79: R<1> = R([vandq_u32(t37[0], t77[0])]);
		let t80: R<1> = R([vbicq_u32(t37[0], t77[0])]);
		{
			t78 = R(core::array::from_fn(|r| vbslq_u32(t79[0], x11[r], t78[r])));
		}
		{
			t78 = R(core::array::from_fn(|r| vbslq_u32(t80[0], x8[r], t78[r])));
		}
		x8 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t78[r], x8[r])));
		let t81: R<1> = R([vandq_u32(t37[0], live[0])]);
		let t82 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t83 = ix_on(live, x4);
	let t84 = x2 as *const u32;
	let mut t85 = Z1;
	let t86 = words1(t83);
	t85 = ldj_u32(|j| t84.add(t86[j] as usize) as *const u8);
	let t87 = splat(120u32);
	let t88: R<1> = R([vaddq_u32(t85[0], t87[0])]);
	x12 = ife8caae31023a113(l, lid0, live, x0, t88, 8u32);
	let t89 = splat(16u32);
	let t90: R<1> = R([vmulq_u32(t89[0], x5[0])]);
	let t91: R<1> = R([vaddq_u32(x12[0], t90[0])]);
	let t92 = words1(t91);
	stj_u64(live, x7, |j| (x0 as *mut u8).add(t92[j] as usize * 1));
	let t93: R<1> = R([vmulq_u32(t89[0], x5[0])]);
	let t94: R<1> = R([vaddq_u32(x12[0], t93[0])]);
	let t95 = splat(8u32);
	let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
	let t97 = words1(t96);
	stj_u64(live, x8, |j| (x0 as *mut u8).add(t97[j] as usize * 1));
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7b0a19cc4546f6b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibec2856a1e328437(l, lid0, live, x0, x1, 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `text_hex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie82998d9b2da8f8a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x1 < x2;
	if t0 {
		t0 = ((x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as i32) == 43i32;
	}
	if t0 {
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	if ((x1) == (x2)) {
		res = 4294967295u32;
		return res;
	}
	x3 = 0u64;
	't2: loop {
		if !(x1 < x2) { break; }
		x4 = (x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t3: u32;
		if (((x4).wrapping_sub(48u32)) < (10u32)) {
			t3 = x4.wrapping_sub(48u32);
		} else {
			let t4: u32;
			if (((((x4) | (32u32))).wrapping_sub(97u32)) < (6u32)) {
				t4 = (x4 | 32u32).wrapping_sub(97u32).wrapping_add(10u32);
			} else {
				t4 = 16u32;
			}
			t3 = t4;
		}
		x5 = t3;
		if ((x5) == (16u32)) {
			res = 4294967295u32;
			return res;
		}
		x3 = x3.wrapping_mul(16u64).wrapping_add(x5 as u64);
		if ((x3) > (4294967295u64)) {
			res = 4294967295u32;
			return res;
		}
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	res = x3 as u32;
	return res;
}

/// `src_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie85842ffa1726278(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = icc6aaa53443cdadb(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < x4 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		x5 = (a0.wrapping_add((48u32.wrapping_add(x3) as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = i02e5addd67bb6962(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = i02e5addd67bb6962(l, lid0, t0, x0, x2, t3);
		let t4 = ne64(x6, x7);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t6 = lt64s(x6, x7);
			let mut t7 = Z1;
			let t8: R<1> = R([vandq_u32(t5[0], t6[0])]);
			let t9: R<1> = R([vbicq_u32(t5[0], t6[0])]);
			{
				let t10 = splat((-1i32) as u32);
				t7 = R([vbslq_u32(t8[0], t10[0], t7[0])]);
			}
			{
				let t11 = splat(1i32 as u32);
				t7 = R([vbslq_u32(t9[0], t11[0], t7[0])]);
			}
			res = R([vbslq_u32(t5[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t13 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cache_open_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8b9bdb68e9147d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `runs_set`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8cfb02f572f0a47(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) {
	let mut x4: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		(x0.wrapping_add(x4.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *mut i64).write_unaligned(x3);
	} else {
		(x0.wrapping_add(x4.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x3 as i32);
	}
}

/// `consolidate_seal_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8e9c04db039ddb3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rows_init`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie91df85af503c493(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut R<1>, x4: u32, x5: R<1>) {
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
	ie9bd61efa50485c8(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `rr_sym_value`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie941256188daf76f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i549b476427d77a98(l, lid0, splat(u32::MAX), x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9aa264a917e5573(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7: R<2> = R([t6[0], t6[0]]);
		let t8 = x1 & t7;
		let t9 = splat64(x0 as usize as u64) + t8;
		sta_u64(t9, t6, x2);
	}
	let t10: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t12[16 + j] as u64) << 32 | t12[j] as u64, (t13[16 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			i7fb008987893e92e(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `span_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9bd61efa50485c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>, x4: u32) {
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	x5 = cat_w(lo(t1), Z1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat(0i32 as u32);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t8, Z1) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[1]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		for j in 0..16 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<1> = R([vld1q_u32(t13xl.as_ptr().add(0))]);
		let t15: R<1> = R([vld1q_u32(t13xh.as_ptr().add(0))]);
		let t16 = cat_w(t14, t15);
		let t17: R<1> = R([t16[0]]);
		t4 = R([vbslq_u32(t6[0], t17[0], t4[0])]);
	}
	let t18 = words1(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20: R<1> = R([vaddq_u32(x1[0], t19[0])]);
	let t21 = words1(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `sk_clear`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `sk_vput`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1ff49f07fdfdc2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, mut x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<1> = R([t2[0]]);
		let t4: R<1> = R([vandq_u32(t3[0], vdupq_n_u32(255))]);
		let t5 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t6 = words1(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = shr64(x2, 7u64 as u32);
		x2 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t8[r], x2[r])));
	}
	let t9: R<1> = R([x2[0]]);
	let t10: R<1> = R([vandq_u32(t9[0], vdupq_n_u32(255))]);
	let t11 = splat(1u32);
	let t12: R<1> = R([vaddq_u32(x1[0], t11[0])]);
	let t13 = x1;
	x1 = t12;
	let t14 = words1(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `consolidate_seal_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea33d1dd197cc494(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t14) {
			i1acbae37792d6ecf(l, lid0, live, t11.as_ptr(), x13);
		}
		let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i871fb3d55e6cc4d8(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t15);
	}
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea52f7fcc1197c01(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i9358ee3d391b3bc3(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i7c59c0dbdd9200f0(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t20 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t21 = if0f919d1e21f7900(l, lid0, splat(u32::MAX), t18, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t19.as_ptr() as *const u32).read_unaligned().wrapping_mul(t20));
	ibf437c68ac2d2f70(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	icf8b5fb81314175e(l, lid0, t17.as_ptr(), t21.as_ptr(), x9, x10, arg8_x7);
}

/// `cand_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb056c9903227c1d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: R<1>, x5: &mut R<2>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x4[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i089255da15daff38(l, lid0, arg0, x1, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t5 = if49125437239d744(l, lid0, t3, arg0, x1, x4);
		}
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t11 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t11[0], t2[0])]);
	}
	x6 = t2;
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x6[0], t12[0])]);
	let mut t14 = Z1;
	let t15: R<1> = R([vandq_u32(live[0], t13[0])]);
	let t16: R<1> = R([vbicq_u32(live[0], t13[0])]);
	{
		let t17 = splat(0i32 as u32);
		t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
	}
	if any(&t16) {
		let t18 = icb2320c1b87a84a8(l, lid0, t16, arg0, x2, x3, x6, &mut (*x5));
		t14 = R([vbslq_u32(t16[0], t18[0], t14[0])]);
	}
	res = t14;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb1b7bd2b85dd855(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: R<1> = R([x2[0]]);
	let t7 = t5 + cat_w(t6, Z1);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14: R<1> = R([vaddq_u32(x2[0], t13[0])]);
		x3 = R([vbslq_u32(t12[0], t14[0], x3[0])]);
		x4 = R([vbslq_u32(t12[0], x3[0], x4[0])]);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words1(x4);
					t21[j] = x4_j as u32;
					x4 = regs1(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 32);
			let t24: R<1> = R([vcltq_u32(x4[0], t23[0])]);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
			let t27: R<1> = R([x4[0]]);
			let t28 = t26 + cat_w(t27, Z1);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31: R<1> = R([vcneq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t24[0], t31[0])]);
			t15 = R([vandq_u32(t15[0], t32[0])]);
			if !any(&t15) { break; }
			let t33: R<1> = R([vandq_u32(t15[0], live[0])]);
			let t34 = x4;
			x4 = R([vsubq_u32(x4[0], t33[0])]);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
		let t37: R<1> = R([vcltq_u32(x4[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t12[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t12[0], t37[0])]);
		{
			let t41: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], x4[0], t38[0])]);
		}
		x5 = R([vbslq_u32(t12[0], t38[0], x5[0])]);
	}
	let t42: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t42) {
		x3 = R([vbslq_u32(t42[0], x2[0], x3[0])]);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
		let t47: R<1>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
			let mut t52 = [0u32; 16];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
		} else {
			t47 = i10dfb54ebaf6a1b2(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = R([vbslq_u32(t42[0], t47[0], x5[0])]);
		x4 = R([vbslq_u32(t42[0], t47[0], x4[0])]);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x4[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(t42[0], t56[0])]);
		{
			res = R([vbslq_u32(t57[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t57[0])]);
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 32);
		let t60: R<1>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t65 = [0u32; 16];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = core::mem::transmute::<[u32; 16], R<1>>(t65);
		} else {
			t60 = i44b6451f94dd9343(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t68 = splat(4294967295u32);
		let t69: R<1> = R([vceqq_u32(x6[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
		{
			res = R([vbslq_u32(t70[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], t70[0])]);
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72: R<1> = R([vcgeq_u32(x6[0], t71[0])]);
			let t73 = splat(56320u32);
			let t74: R<1> = R([vcltq_u32(x6[0], t73[0])]);
			let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 32);
			let t80: R<1> = R([vcltq_u32(t77[0], t79[0])]);
			let t81: R<1> = R([vandq_u32(t75[0], t80[0])]);
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 32);
			let t84: R<1> = R([x5[0]]);
			let t85 = t83 + cat_w(t84, Z1);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([vandq_u32(t81[0], t88[0])]);
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 32);
			let t92: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t93: R<1> = R([t92[0]]);
			let t94 = t91 + cat_w(t93, Z1);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vandq_u32(t89[0], t97[0])]);
			let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 32);
				let t102 = splat(2u32);
				let t103: R<1> = R([vaddq_u32(x5[0], t102[0])]);
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 32);
				let t106: R<1>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<2>, [u32; 32]>(t101);
					let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
					let t110 = core::mem::transmute::<R<1>, [u32; 16]>(t105);
					let mut t111 = [0u32; 16];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t108[16 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = core::mem::transmute::<[u32; 16], R<1>>(t111);
				} else {
					t106 = i10dfb54ebaf6a1b2(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114: R<1> = R([vceqq_u32(x7[0], t68[0])]);
				let mut t115 = Z1;
				let t116: R<1> = R([vandq_u32(t99[0], t114[0])]);
				let t117: R<1> = R([vbicq_u32(t99[0], t114[0])]);
				{
					t115 = R([vbslq_u32(t116[0], t68[0], t115[0])]);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 32);
					let t120: R<1> = R([vaddq_u32(x5[0], t102[0])]);
					let t121: R<1>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<2>, [u32; 32]>(t119);
						let t124 = core::mem::transmute::<R<1>, [u32; 16]>(t120);
						let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t126 = [0u32; 16];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t123[16 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = core::mem::transmute::<[u32; 16], R<1>>(t126);
					} else {
						t121 = i44b6451f94dd9343(l, lid0, t117, t119, t120, x7);
					}
					t115 = R([vbslq_u32(t117[0], t121[0], t115[0])]);
				}
				x8 = t115;
				let t129: R<1> = R([vcgeq_u32(x8[0], t73[0])]);
				let t130 = splat(57344u32);
				let t131: R<1> = R([vcltq_u32(x8[0], t130[0])]);
				let t132: R<1> = R([vandq_u32(t129[0], t131[0])]);
				let t133: R<1> = R([vandq_u32(t99[0], t132[0])]);
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t133[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t134: R<1> = R([vsubq_u32(x6[0], t71[0])]);
					let t135: R<1> = R([vshlq_u32(t134[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t136 = splat(65536u32);
					let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
					let t138: R<1> = R([vsubq_u32(x8[0], t73[0])]);
					let t139: R<1> = R([vaddq_u32(t137[0], t138[0])]);
					res = R([vbslq_u32(t133[0], t139[0], res[0])]);
					live = R([vbicq_u32(live[0], t133[0])]);
				}
			}
			if any(&live) {
				let t140: R<1>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t143 = [0u32; 16];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = core::mem::transmute::<[u32; 16], R<1>>(t143);
				} else {
					t140 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t146 = Z1;
				let t147: R<1> = R([vandq_u32(live[0], t140[0])]);
				let t148: R<1> = R([vbicq_u32(live[0], t140[0])]);
				{
					t146 = R([vbslq_u32(t147[0], x6[0], t146[0])]);
				}
				{
					t146 = R([vbslq_u32(t148[0], t68[0], t146[0])]);
				}
				res = R([vbslq_u32(live[0], t146[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ix_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb8575eeb76f7424(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = x2 & (!63u32);
	let t0: u32;
	if (((x3).wrapping_add(64u32)) < (x1)) {
		t0 = x3.wrapping_add(64u32);
	} else {
		t0 = x1;
	}
	x4 = t0;
	x5 = x3;
	x6 = x3;
	loop {
		if !(x6 < x4) { break; }
		let mut t1: bool = x6 != x2;
		if t1 {
			t1 = i332ef09b66d5407e(l, lid0, splat(u32::MAX), x0, x6, x2);
		}
		let t2: u32;
		if t1 {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		x5 = x5.wrapping_add(t2);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `merge_stats_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebfda457dfc62a0a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t22 = i595428ab3145a666(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i595428ab3145a666(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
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

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied3c770049275e5b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i549b476427d77a98(l, lid0, splat(u32::MAX), x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_sort_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied48224a11c59d7f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x3;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `ord_passes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedb8ce0982f937db(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `docs_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb8262966b3b5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb92724043aa38(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `merge_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedf8a56e6a84bc79(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_t_hop`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee3a3e14b9716773(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vaddq_u32(x2[0], x3[0])]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	let t3 = i1ffe33dbef75b232(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = idac1e0f63776b4cc(l, lid0, live, t3, t5);
	let t7: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	res = i1ffe33dbef75b232(l, lid0, live, t6, t7);
	return res;
}


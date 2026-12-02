//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_runs_shape_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8173ce7b6f0c2fdd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `names_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i818178ead98e73f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 56]; 16] {
	let mut x3 = [[0u8; 56]; 16];
	let mut x2 = Z1;
	let mut live = k;
	let mut res: [[u8; 56]; 16] = [[0u8; 56]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = i8617aed69e46bb67(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = ic8a85980d2634ae8(l, lid0, live, t1, x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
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
				let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i8c74771390034355(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				t21 = i6de8b8d77544100d(l, lid0, t19, x0, x1);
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
	let t35 = ibe161295ddf91a1d(l, lid0, live, t29, x1, t34);
	let t36: R<1> = R([vshrq_n_u32::<31>(t35[0])]);
	let t37 = words1(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i819ecc26a76121ee(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i81ec57fa4bfb0930(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = i238eace50ba912d6(l, lid0, t0, x0, x4);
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

/// `sk_labels_begin`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81cd153d6211179d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81ec57fa4bfb0930(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	i08f10f040bc01b3c(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t17 = [0u32; 32];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[16 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t6, t8, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<2>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t32 = [0u32; 32];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[16 + j] = vgetq_lane_u32::<0>(t34[1]);
				}
				t27 = core::mem::transmute::<[u32; 32], R<2>>(t32);
			} else {
				t27 = ifcc406ae282bdf4e(l, lid0, t24, t26, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t27[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
				let t46: R<1> = R([vsubq_u32(x1[0], t45[0])]);
				let t47: R<2>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
					let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t52 = [0u32; 32];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[16 + j] = (t55 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 32], R<2>>(t52);
				} else {
					t47 = i6a907a1fd05b018b(l, lid0, t40, t43, t46, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t39[r])));
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
				let t60: R<1> = R([vsubq_u32(x1[0], t59[0])]);
				let t61: R<2>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 32]>(t57);
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t60);
					let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t66 = [0u32; 32];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[16 + j] = (t69 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 32], R<2>>(t66);
				} else {
					t61 = i3875a2bc9f07d6cd(l, lid0, t41, t57, t60, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t61[r], t39[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_head_settle_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i820c13ddab32919f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x22: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23] = [Z1; 4];
	let [mut x24, mut x25] = [Z2; 2];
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
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16 = splat(1610612737u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			let t19 = splat64(x15 as usize as u64);
			let t20 = Z1;
			let t21 = i5eb6b67aede8ef98(l, lid0, live, t19, t0, t20);
			let t22 = ix_on(live, t21);
			let t23 = ld_u32(x15 as *const u8, t22, 1);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(x17);
			x19 = iec8b658c75863f83(l, lid0, live, t24, t23, t25);
			x20 = i5edbeee4f68fe844(l, lid0, live, x11, x14, x15, t0, x17);
			x21 = i89467fc391a1afe0(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i556270d6317fc0ac(l, lid0, live, arg1, t26, t27, 5u32, x18, 2u32);
			let t29 = splat(4294967295u32);
			let t30: R<1> = R([vcneq_u32(x20[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				x23 = ie4ec4c32021f4c89(l, lid0, t31, arg0, x11, x12, x13, x14, t28.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
				x24 = i763199eaa5a5e131(l, lid0, t31, arg0, x11, x12, x13, x14, t28.as_ptr(), x15, x10, x19, x20);
				let t32 = splat(4u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x23[0])]);
				let t34 = splat(1u32);
				let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
				let t36: R<1> = R([vmulq_u32(t32[0], t35[0])]);
				let t37 = splat(384u32);
				let t38: R<1> = R([vaddq_u32(t37[0], t36[0])]);
				let t39 = ix_on(t31, t38);
				let t40 = ld_u32(x16 as *const u8, t39, 1);
				let t41 = sx64(t40);
				x25 = x24 + t41;
				let t42 = lt64s(x25, splat64(0i64 as u64));
				let t43: R<1> = R([vandq_u32(t31[0], t42[0])]);
				if any(&t43) {
					let t44: R<2>;
					let t45 = bits(&t43);
					if t45.count_ones() <= 2 {
						let mut t46 = [0u32; 32];
						let mut t47 = t45;
						while t47 != 0 {
							let j = t47.trailing_zeros() as usize;
							t47 &= t47 - 1;
							let t48 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t49: u64 = t48 as usize as u64;
							t46[j] = t49 as u32;
							t46[16 + j] = (t49 >> 32) as u32;
						}
						t44 = core::mem::transmute::<[u32; 32], R<2>>(t46);
					} else {
						let t50 = i23fa898e87babca6(l, lid0, t43, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t44 = splat64(t50 as usize as u64);
					}
					i0d994228bff00758(l, lid0, t43, t44, arg5, 3u32);
					live = R([vbicq_u32(live[0], t43[0])]);
				}
				let t51: R<1> = R([vandq_u32(t31[0], live[0])]);
				if any(&t51) {
					let t52: R<1> = R([x24[0]]);
					let t53: R<1> = R([vmulq_u32(t32[0], x23[0])]);
					let t54 = splat(2u32);
					let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
					let t56: R<1> = R([vmulq_u32(t32[0], t55[0])]);
					let t57: R<1> = R([vaddq_u32(t37[0], t56[0])]);
					let t58 = words1(t57);
					stj_u32(t51, t52, |j| (x16 as *mut u8).add(t58[j] as usize * 1));
					let t59 = eq64(x24, splat64(0i64 as u64));
					let t60 = eq64(x25, splat64(0i64 as u64));
					let t61: R<1> = R([vshrq_n_u32::<31>(t59[0])]);
					let t62: R<1> = R([vshrq_n_u32::<31>(t60[0])]);
					let t63: R<1> = R([vceqq_u32(t61[0], t62[0])]);
					let t64: R<1> = R([vandq_u32(t51[0], t63[0])]);
					{
						let t65: R<1>;
						let t66 = bits(&t64);
						if t66.count_ones() <= 2 {
							let mut t67 = [0u32; 16];
							let mut t68 = t66;
							while t68 != 0 {
								let j = t68.trailing_zeros() as usize;
								t68 &= t68 - 1;
								let t69 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t67[j] = t69;
							}
							t65 = core::mem::transmute::<[u32; 16], R<1>>(t67);
						} else {
							let t70 = splat64(x15 as usize as u64);
							t65 = i5eb6b67aede8ef98(l, lid0, t64, t70, t0, t12);
						}
						let t71 = splat(1879048190u32);
						let t72 = words1(t65);
						stj_u32(t64, t71, |j| (x15 as *mut u8).add(t72[j] as usize * 1));
					}
				}
			}
			let t73: R<1> = R([vbicq_u32(live[0], t30[0])]);
			if any(&t73) {
				let t74: R<1>;
				let t75 = bits(&t73);
				if t75.count_ones() <= 2 {
					let mut t76 = [0u32; 16];
					let mut t77 = t75;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 2u32);
						t76[j] = t78;
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t76);
				} else {
					let t79 = splat64(x15 as usize as u64);
					let t80 = splat(2u32);
					t74 = i5eb6b67aede8ef98(l, lid0, t73, t79, t0, t80);
				}
				let t81 = ix_on(t73, t74);
				let t82 = ld_u32(x15 as *const u8, t81, 1);
				let t83 = splat(0i32 as u32);
				let t84: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t82[0]), vreinterpretq_s32_u32(t83[0]))]);
				let t85: R<1> = R([vandq_u32(t73[0], t84[0])]);
				let mut t86: R<1> = t84;
				if any(&t85) {
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let mut t89 = [0u32; 16];
						let mut t90 = t88;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i2aeafa8ebf8d091d(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
							t89[j] = vgetq_lane_u32::<0>(t91[0]);
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t89);
					} else {
						t87 = i047f81433028186d(l, lid0, t85, x11, x14, x15, t0, x17);
					}
					let t92: R<1> = R([vcneq_u32(t87[0], t29[0])]);
					t86 = R([vbslq_u32(t85[0], t92[0], t86[0])]);
				}
				let t93: R<1> = R([vandq_u32(t73[0], t86[0])]);
				if any(&t93) {
					let t94 = splat(2147483647u32);
					let t95: R<1> = R([vandq_u32(x21[0], t94[0])]);
					let t96 = ie4ec4c32021f4c89(l, lid0, t93, arg0, x11, x12, x13, x14, t28.as_ptr(), x15, x16, t0, x19, t95, x17, x18);
					let t97: R<1> = R([vcneq_u32(t96[0], t29[0])]);
					let t98: R<1> = R([vandq_u32(t93[0], t97[0])]);
					{
						let t99: R<1>;
						let t100 = bits(&t98);
						if t100.count_ones() <= 2 {
							let mut t101 = [0u32; 16];
							let mut t102 = t100;
							while t102 != 0 {
								let j = t102.trailing_zeros() as usize;
								t102 &= t102 - 1;
								let t103 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t101[j] = t103;
							}
							t99 = core::mem::transmute::<[u32; 16], R<1>>(t101);
						} else {
							let t104 = splat64(x15 as usize as u64);
							t99 = i5eb6b67aede8ef98(l, lid0, t98, t104, t0, t12);
						}
						let t105 = splat(1879048191u32);
						let t106 = words1(t99);
						stj_u32(t98, t105, |j| (x15 as *mut u8).add(t106[j] as usize * 1));
					}
				}
			}
		}
	}
}

/// `wv_compare`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8228aa2bb06dde08(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if ((x0) == (0u32)) {
		res = x1 == x2;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1 != x2;
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 < x2;
		return res;
	}
	if ((x0) == (3u32)) {
		res = x1 <= x2;
		return res;
	}
	if ((x0) == (4u32)) {
		res = x1 > x2;
		return res;
	}
	res = x1 >= x2;
	return res;
}

/// `phase_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i829ce516c3874bad(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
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
		let t0 = i51ca57f8c0a59267(l, lid0, live, x0, x2);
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

/// `packed_perm`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82c196956b6d4d35(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 40u32, 8u32);
	x2 = x0.wrapping_add((t0 as u64) as usize);
	x3 = 0u32;
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	't1: loop {
		if !(x3 < x4) { break; }
		if (((x2.wrapping_add((((x3).wrapping_mul(200u32)) as u64) as usize).wrapping_add(0usize) as *const u32).read_unaligned()) == (x1)) {
			res = x2.wrapping_add((x3.wrapping_mul(200u32) as u64) as usize);
			return res;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 0u64 as u64 as usize as *const u8;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82db13a05fa554d4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i44227a70812e0d62(l, lid0, live, x0, x1, x2);
	let t1 = i134db8613b1ab0de(l, lid0, live, x0, t0);
	res = i81ec57fa4bfb0930(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `cache_reindex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82f4f665ae52fb72(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i12904d9fceec0513(l, lid0, live, x0);
	if !(t0) {
		return;
	}
	let t1 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t1);
	x2 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	let t2: u32;
	if ((x1) > (16u32)) {
		t2 = x1;
	} else {
		t2 = 16u32;
	}
	x1 = t2;
	(x0.wrapping_add((x2 as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32);
	x3 = 0u32;
	loop {
		if !(x3 < 4u32) { break; }
		(x0.wrapping_add((x2 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x3) as u64) as usize) as *mut u16).write_unaligned(0u16);
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add((x2.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		(x0.wrapping_add((x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(352usize) as *mut u64).write_unaligned(x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64);
	(x0.wrapping_add(360usize) as *mut u64).write_unaligned(x2 as u64);
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
	x5 = 384u32;
	loop {
		if !(x5 < x2) { break; }
		let mut t5: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() <= 4u32;
		if t5 {
			t5 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		if t5 {
			id6889acb74cad66e(l, lid0, live, x0, x5);
		}
		x5 = icfbf9a2ce19e136f(l, lid0, live, x0, x5);
	}
}

/// `own_alive`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8311b69d8a8d79a0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t0, 80);
	let t2: R<1> = R([vceqzq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = ix_on(live, x0i);
		let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 80);
		x2 = R([vsubq_u32(x1[0], t6[0])]);
		let t7 = ix_on(live, x0i);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t13 = [0u32; 16];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t9 = i2af5ae17bf97d19d(l, lid0, live, t8, x2);
		}
		let t16: R<1> = R([vandq_u32(live[0], t9[0])]);
		let mut t17: R<1> = t9;
		if any(&t16) {
			let t18 = ix_on(t16, x0i);
			let t19 = ld_u64(x0b as *const u8, t18, 80);
			let t20: R<1>;
			let t21 = bits(&t16);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
				let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t24 = [0u32; 16];
				let mut t25 = t21;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
					t24[j] = t26 as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				t20 = i04388703f7e34912(l, lid0, t16, t19, x2);
			}
			let t27 = splat(0i32 as u32);
			let t28: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t20[0]), vreinterpretq_s32_u32(t27[0]))]);
			t17 = R([vbslq_u32(t16[0], t28[0], t17[0])]);
		}
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_sign`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i831f1dd950df02ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `semi_change_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83577e308ee6e5f6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(344usize) as *mut u32).write_unaligned(1u32);
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(392usize) as *mut u32).write_unaligned(0u32);
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t34 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t40 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t44 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t44.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t48 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t47, (t48.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `named_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83a53b7d800d6450(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3b: *const u8, x3i: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [0u8; 12];
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a1);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a2);
	x5 = Z1;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t0: u32 = ((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x8);
			let t1 = splat64(arg0 as usize as u64);
			let t2 = splat(a3 as u32);
			let t3 = splat(t0);
			let t4 = i35c2d45e0abb7129(l, lid0, live, t1, t2, x2, t3);
			let t5 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t4[r], x7[t5][r])));
			let t6 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(a4 as u32);
		let t9 = i8863d677e9c682e4(l, lid0, live, t7, t8, &mut x7, &mut x9);
		let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
		{
			let t11 = splat(1u32.wrapping_shl(x6 as u32));
			let t12: R<1> = R([vorrq_u32(x5[0], t11[0])]);
			x5 = R([vbslq_u32(t10[0], t12[0], x5[0])]);
			let t13 = iota(x3i);
			let t14 = words1(t13);
			stj_u32(t10, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 12));
		}
		let t15 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83c2795d7adc6a05(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if231fbe045eed7da(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(x2.wrapping_add(1u32));
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d6d3def9a4bc1c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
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
			i64eda2be7e4e2e2d(l, lid0, t27, a2, 1u32);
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

/// `wave_head_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83f656a06270983a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `room_of_room_of_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i844b8f67d0b5551c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i85c291d689c0386b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i85c291d689c0386b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84ba200539be6069(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ic43cbe625864fe42(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t8 = [0u32; 16];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t4 = i8617aed69e46bb67(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12: R<1> = R([vcltq_u32(t4[0], t11[0])]);
		t3 = R([vbslq_u32(t2[0], t12[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ukl_tg_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84c8f47fe652d41b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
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
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i6cee8e04eda75782(l, lid0, live, x0);
		return res;
	}
	x7 = i6cee8e04eda75782(l, lid0, live, x0);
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
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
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
					x9_j = x9_j.wrapping_add(16u32);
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
		x9 = x9.wrapping_add(16u32);
	}
	x10 = i6cee8e04eda75782(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `runs_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84f4132c5a021e4d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	ie81b0fde03ec4810(l, lid0, live, x0, x1, x2);
}

/// `wave_head_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i851b366b7fd058d1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x16 = Z1;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x16 = id715e510f5acaaa3(l, lid0, live, x13, x14, x11, t0, (arg2 as *const u32).read_unaligned(), x15);
		let t11 = ic1ed42fd1b467e8a(l, lid0, live, x16);
		let mut t12 = Z1;
		let t13: R<1> = R([vandq_u32(live[0], t11[0])]);
		let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
		{
			let t15 = splat(1610612737u32);
			t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
		}
		{
			let t16 = Z1;
			t12 = R([vbslq_u32(t14[0], t16[0], t12[0])]);
		}
		let t17 = splat64(x11 as usize as u64);
		let t18 = splat(3u32);
		let t19 = i5eb6b67aede8ef98(l, lid0, live, t17, t0, t18);
		let t20 = words1(t19);
		stj_u32(live, t12, |j| (x11 as *mut u8).add(t20[j] as usize * 1));
		let t21 = splat(4294967294u32);
		let t22: R<1> = R([vceqq_u32(x16[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24: R<2>;
			let t25 = bits(&t23);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 32];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t29: u64 = t28 as usize as u64;
					t26[j] = t29 as u32;
					t26[16 + j] = (t29 >> 32) as u32;
				}
				t24 = core::mem::transmute::<[u32; 32], R<2>>(t26);
			} else {
				let t30 = i23fa898e87babca6(l, lid0, t23, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t24 = splat64(t30 as usize as u64);
			}
			let t31 = id372fcee3b6545ed(l, lid0, t23, arg1, x12, t24, 5u32, x15, 2u32);
			let t32: R<1>;
			let t33 = bits(&t23);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 16];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x11, x10.wrapping_add(j as u32), 1u32);
					t34[j] = t36;
				}
				t32 = core::mem::transmute::<[u32; 16], R<1>>(t34);
			} else {
				let t37 = splat64(x11 as usize as u64);
				let t38 = splat(1u32);
				t32 = i5eb6b67aede8ef98(l, lid0, t23, t37, t0, t38);
			}
			let t39 = ix_on(t23, t32);
			let t40 = ld_u32(x11 as *const u8, t39, 1);
			let t41 = splat(8u32);
			let t42: R<1> = R([vmulq_u32(t41[0], t40[0])]);
			let t43 = splat(2u32);
			let t44: R<1> = R([vaddq_u32(t42[0], t43[0])]);
			let t45 = splat(4u32);
			let t46: R<1> = R([vmulq_u32(t45[0], t44[0])]);
			let t47: R<1> = R([t46[0]]);
			let t48 = splat64(x12.wrapping_add(448usize) as usize as u64) + cat_w(t47, Z1);
			x18 = cat_w(lo(t48), hi(t48));
			let t49 = addrs_w(x18, t23);
			let t50 = id9dcaa5b77ee1552(l, lid0, t23, arg0, x13, x14, t31.as_ptr() as *const u8, 0u32, x11, x10);
			let t51: R<1> = R([t50[0]]);
			let t52 = splat(4294967295u32);
			let t53: R<1> = R([vsubq_u32(t52[0], t51[0])]);
			let t54 = if5155aa0a9a14fc5(l, lid0, t23, x18, t53);
		}
		let t55: R<1> = R([vbicq_u32(live[0], t22[0])]);
		{
			let t56 = splat(4294967293u32);
			let t57: R<1> = R([vceqq_u32(x16[0], t56[0])]);
			let t58: R<1> = R([vandq_u32(t55[0], t57[0])]);
			{
				i8dc886d8eb193ee0(l, lid0, t58, x12, arg5, 1u32);
			}
			let t59: R<1> = R([vbicq_u32(t55[0], t57[0])]);
			{
				let t60 = splat(4294967292u32);
				let t61: R<1> = R([vceqq_u32(x16[0], t60[0])]);
				let t62: R<1> = R([vandq_u32(t59[0], t61[0])]);
				{
					i8dc886d8eb193ee0(l, lid0, t62, x12, arg5, 4u32);
				}
			}
		}
	}
}

/// `sw_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8529fe52b165be2c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> [u8; 104] {
    let a0: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x3 = [0u8; 104];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 104] = [0u8; 104];
	if !any(&live) { return res; }
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	let t0 = i7e18a80d14e51ea7(l, lid0, live, x1);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x5 = a0;
	x6 = x4_0.wrapping_add(x4_8).wrapping_mul(x2);
	let t1 = i90a502af94061c4f(l, lid0, live, 320u32);
	x7 = t1.wrapping_add(4194304u32);
	x8 = x5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x5)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x8.wrapping_add(1u32))));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned(x7);
	let t2 = iff5b739eb61316d8(l, lid0, live, x5);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(16u32.wrapping_mul(t2)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(28usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut u32).write_unaligned(x2);
	let t3 = icc6aaa53443cdadb(l, lid0, live, x1);
	((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *mut u32).write_unaligned(t3);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u32).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *mut u32).write_unaligned(x4_12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x4_8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(x4_0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0));
	((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).checked_div(128u32).unwrap_or(0));
	let t4: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t4 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
	} else {
		t4 = 1u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(t4);
	let t5: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (0u32)) {
		t5 = 0u32;
	} else {
		t5 = ((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()));
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(t5);
	let t6: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t6 = 2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
	} else {
		t6 = 4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_add(6u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	}
	x9 = t6;
	((x3.as_mut_ptr() as *const u8).wrapping_add(36usize) as *mut u32).write_unaligned(x7);
	let t7: u32 = x7.wrapping_add(384u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned()));
	x7 = i90a502af94061c4f(l, lid0, live, t7);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(x7);
	let t8: u32 = x7.wrapping_add(768u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned()));
	x7 = i90a502af94061c4f(l, lid0, live, t8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(x7);
	let t9: u32 = x7.wrapping_add(128u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()));
	x7 = i90a502af94061c4f(l, lid0, live, t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(x7);
	let t10: u32 = x7.wrapping_add(256u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	x7 = i90a502af94061c4f(l, lid0, live, t10);
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(x7);
	let t11: u32 = x7.wrapping_add(4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2.wrapping_add(1u32)));
	x7 = i90a502af94061c4f(l, lid0, live, t11);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(x7);
	let t12: u32 = x7.wrapping_add(8u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2));
	x7 = i90a502af94061c4f(l, lid0, live, t12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(64u32).wrapping_add(32u32.wrapping_mul(x9)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(x7);
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 104]).read_unaligned();
	return res;
}

/// `merge_ranks_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8586bea2a01dec87(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24: R<1> = R([vcltq_u32(t0[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			i06e8b88b181df797(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27: R<1> = R([vcltq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i951cd31b1ec4a04a(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<1>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 16];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<1>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
				let mut t43 = [0u32; 16];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i722995c195125eb2(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = core::mem::transmute::<[u32; 16], R<1>>(t43);
			} else {
				t40 = i720604735fbce147(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48: R<1> = R([vmulq_u32(t47[0], t40[0])]);
			let t49: R<1> = R([vaddq_u32(t32[0], t48[0])]);
			let t50: R<1> = R([t49[0]]);
			let t51 = t30 + cat_w(t50, Z1);
			sta_u32(t51, t28, t0);
		}
		let t52 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58: R<1> = R([vaddq_u32(t54[0], t57[0])]);
		let t59 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		let t61: R<1> = R([vcltq_u32(t0[0], t60[0])]);
		let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = i155971bb4d3d76a8(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = if76647ba64daa2da(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = i62c20ef25663bf5f(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = i62c20ef25663bf5f(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75: R<1> = R([vaddq_u32(t71[0], t74[0])]);
			let t76: R<1>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 16];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = ibb398414e703c345(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = core::mem::transmute::<[u32; 16], R<1>>(t78);
			} else {
				t76 = iea67eccbc5506dda(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82: R<1> = R([vmulq_u32(t75[0], t76[0])]);
			let t83 = i6b7a29ce3dcd6b14(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
			let t86: R<1> = R([vaddq_u32(t66[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = t64 + cat_w(t87, Z1);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `room_of_room_of_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85c291d689c0386b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85fc557365553277(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if231fbe045eed7da(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = splat64(x1 as usize as u64);
	let t3 = splat(x2);
	res = iee3a3e14b9716773(l, lid0, live, t1, t2, t3, t0);
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86173b322fc9a2a3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = id4b06221d51aeabb(l, lid0, t1, x0, t2);
	}
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8617aed69e46bb67(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i3634710536d86c54(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `rel_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86775277cdb3258d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<2>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = ic099ede73981c644(l, lid0, live, x0, t1, x2, x3, x4);
}

/// `delta_sort_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86a88a7025391838(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i322688e35896253d(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i134db8613b1ab0de(l, lid0, t2, x0, x3);
		let t5 = i7f1d3f308074c023(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87318ad3e22927be(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `wv_ends_here`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87a738be9cda9282(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x3);
	let t8 = iec8b658c75863f83(l, lid0, live, t6, t5, t7);
	let t9 = splat64(x0 as usize as u64);
	let t10 = ie3f59bb709e17b41(l, lid0, live, t9, t8);
	res = i432ee795c44c84ee(l, lid0, live, t10);
	return res;
}

/// `fx_runs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87df564d8dcf9441(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 48);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t3, 48);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i24e21c856eda1733(l, lid0, live, x0, t10);
	return res;
}

/// `runs_claim`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87f0f5f340af84f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = i43c26d38fba320c6(l, lid0, live, x0.wrapping_add(336usize), x1);
	let t0 = splat(x1);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = splat(x2);
	let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = splat(x1);
		let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
		let t7 = splat(x2);
		let t8: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t4[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t4[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
		}
		{
			let t12 = splat(x2);
			t9 = R([vbslq_u32(t11[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vsubq_u32(t6[0], t9[0])]);
		let t14 = splat64(x0.wrapping_add(340usize) as usize as u64);
		let t15 = i0ea53484ad1218db(l, lid0, t4, t14, t13);
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87f943e6039177d4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 10];
	let [mut x7, mut x11, mut x16, mut x18] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iccf92246b536d40a(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), x0.wrapping_add(16usize) as *mut u8, 80); }
	(x0.wrapping_add(140usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(144usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(156usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(160usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(148usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		t1 = (x0.wrapping_add(132usize) as *const u32).read_unaligned() == 0u32;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		let t2 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
		let t3: u64;
		if ((t2) < (16u32)) {
			let t4 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
			t3 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t4)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t3 = 0u64;
		}
		x3 = t3;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(148usize) as *mut u32).write_unaligned(3u32);
		let t5 = i76770aa9d4fe605b(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t5);
		let t6 = ic9d296e850b525cf(l, lid0, live, x0, 0u32);
		let t7 = i87318ad3e22927be(l, lid0, live, t6, x4);
		(x0.wrapping_add(156usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t7) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let t8 = ifdb46eb232545f15(l, lid0, live, x0, x1);
	if !(t8) {
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(156usize) as *const u32).read_unaligned());
		return;
	}
	let t9 = Z1;
	x5 = t9;
	let mut t10 = live;
	loop {
		let t11 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
		let t12: R<1> = R([vcltq_u32(x5[0], t11[0])]);
		let t13 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
		let t14: R<1> = R([vcltq_u32(x5[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t12[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(t10[0], t15[0])]);
		let mut t17: R<1> = t15;
		if any(&t16) {
			let t18 = ix_on(t16, x5);
			let t19 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t18, 1);
			let t20: R<1>;
			let t21 = bits(&t16);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t22[j]);
					t23[j] = t25;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				let t26 = splat64(x0 as usize as u64);
				t20 = i046cb95311d890c8(l, lid0, t16, t26, x5);
			}
			let t27: R<1> = R([vceqq_u32(t19[0], t20[0])]);
			t17 = R([vbslq_u32(t16[0], t27[0], t17[0])]);
		}
		t10 = R([vandq_u32(t10[0], t17[0])]);
		if !any(&t10) { break; }
		let t28 = x5;
		x5 = R([vsubq_u32(x5[0], t10[0])]);
	}
	x6 = 0u32;
	let mut t29 = live;
	loop {
		let mut t30 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
		if (((x6) < (2u32))) {
			let t31 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
			t30 = R([vcltq_u32(x5[0], t31[0])]);
		}
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let mut t32 = Z1;
		let mut t33: bool = x6 == 1u32;
		if t33 {
			t33 = (x0.wrapping_add(132usize) as *const u32).read_unaligned() == 1u32;
		}
		let mut t34: bool = t33;
		if t34 {
			t34 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
		}
		let mut t35: bool = t34;
		if t35 {
			t35 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
		}
		if t35 {
			let t36: R<1>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 16];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, 0u32);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				let t41 = ia5c16cbc3ac1a6ed(l, lid0, t29, x0, 0u32);
				t36 = splat(t41);
			}
			let t42: R<2>;
			let t43 = bits(&t29);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
				let mut t45 = [0u32; 32];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t44[j]);
					let t48: u64 = t47 as usize as u64;
					t45[j] = t48 as u32;
					t45[16 + j] = (t48 >> 32) as u32;
				}
				t42 = core::mem::transmute::<[u32; 32], R<2>>(t45);
			} else {
				let t49 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
				t42 = i227c51ba3514b5aa(l, lid0, t29, t49, t36);
			}
			x7 = t42;
			let t50 = addrs_w(x7, t29);
			let t51 = ne64(x7, splat64(0u64));
			let t52: R<1> = R([vandq_u32(t29[0], t51[0])]);
			if any(&t52) {
				let t53: R<2>;
				let t54 = bits(&t52);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 32];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), x0, 0u32);
						let t58: u64 = t57 as u64;
						t55[j] = t58 as u32;
						t55[16 + j] = (t58 >> 32) as u32;
					}
					t53 = core::mem::transmute::<[u32; 32], R<2>>(t55);
				} else {
					let t59 = ic9d296e850b525cf(l, lid0, t52, x0, 0u32);
					t53 = splat64(t59 as u64);
				}
				let t60 = icba029c2629288b7(l, lid0, t52, x7, t53);
				let t61 = iota(0u32);
				let t62 = ix_on(t52, t61);
				let t63 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t62, 8);
				x8_0 = R([vbslq_u32(t52[0], t63[0], x8_0[0])]);
				let t64 = ix_on(t52, t61);
				let t65 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t64, 8);
				x8_4 = R([vbslq_u32(t52[0], t65[0], x8_4[0])]);
				if any(&t52) { (x0.wrapping_add(148usize) as *mut u32).write_unaligned(5u32); }
				let t66 = x7 + splat64(136u64);
				let t67: [usize; 16] = core::array::from_fn(|j| t50[j].wrapping_add(136u64 as u64 as usize));
				let t68 = t66 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
				let t69: u64 = 1i64 as u64;
				let t70 = splat(t69 as u32);
				let t71 = splat((t69 >> 32) as u32);
				let (mut t72xl, mut t72xh, mut t72yl, mut t72yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t72xl.as_mut_ptr().add(0), t68[0]); vst1q_u32(t72xh.as_mut_ptr().add(0), t68[1]); vst1q_u32(t72yl.as_mut_ptr().add(0), t70[0]); vst1q_u32(t72yh.as_mut_ptr().add(0), t71[0]);
				for j in 0..16 { let q = (((t72xh[j] as u64) << 32 | t72xl[j] as u64) as i64).checked_div(((t72yh[j] as u64) << 32 | t72yl[j] as u64) as i64).unwrap_or(0) as u64; t72xl[j] = q as u32; t72xh[j] = (q >> 32) as u32; }
				let t73: R<1> = R([vld1q_u32(t72xl.as_ptr().add(0))]);
				let t74: R<1> = R([vld1q_u32(t72xh.as_ptr().add(0))]);
				let t75 = cat_w(t73, t74);
				let t76: R<1> = R([t75[0]]);
				let t77 = bits(&t52);
				if t77 != 0 {
				    let j = 31 - t77.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t76)[j]);
				}
				let t78 = bits(&t52);
				if t78 != 0 {
				    let j = 31 - t78.leading_zeros() as usize;
				    (x0.wrapping_add(156usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x8_0)[j]);
				}
				let t79 = bits(&t52);
				if t79 != 0 {
				    let j = 31 - t79.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x8_4)[j]);
				}
				live = R([vbicq_u32(live[0], t52[0])]);
			}
		}
		let t80: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t32[0])]);
		if any(&t80) {
			x9 = 0u32;
			let t81: R<1>;
			let t82 = bits(&t80);
			if t82.count_ones() <= 2 {
				let mut t83 = [0u32; 16];
				let mut t84 = t82;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t0.as_ptr());
					t83[j] = t85;
				}
				t81 = core::mem::transmute::<[u32; 16], R<1>>(t83);
			} else {
				let t86 = id58af15ebada9a13(l, lid0, t80, t0.as_ptr());
				t81 = splat(t86);
			}
			x10 = t81;
			let mut t87 = t80;
			loop {
				let t88 = splat(x9);
				let t89: R<1> = R([vcltq_u32(t88[0], x10[0])]);
				t87 = R([vandq_u32(t87[0], t89[0])]);
				if !any(&t87) { break; }
				let mut t90 = Z1;
				let t91: R<2>;
				let t92 = bits(&t87);
				if t92.count_ones() <= 2 {
					let mut t93 = [0u32; 32];
					let mut t94 = t92;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
						let t96: u64 = t95 as usize as u64;
						t93[j] = t96 as u32;
						t93[16 + j] = (t96 >> 32) as u32;
					}
					t91 = core::mem::transmute::<[u32; 32], R<2>>(t93);
				} else {
					let t97 = i2c591d154bbbacce(l, lid0, t87, t0.as_ptr(), x9);
					t91 = splat64(t97 as usize as u64);
				}
				x11 = t91;
				let t98 = addrs_w(x11, t87);
				let t99 = x11 + splat64(0u64);
				let t100: [usize; 16] = core::array::from_fn(|j| t98[j].wrapping_add(0u64 as u64 as usize));
				x12 = ldj_u32(|j| (t100[j] as *const u8) as *const u8);
				let t101 = x11 + splat64(4u64);
				let t102: [usize; 16] = core::array::from_fn(|j| t98[j].wrapping_add(4u64 as u64 as usize));
				x13 = ldj_u32(|j| (t102[j] as *const u8) as *const u8);
				let t103: R<1>;
				if ((x6) == (0u32)) {
					let t104 = splat(2u32);
					let t105: R<1> = R([vceqq_u32(x13[0], t104[0])]);
					let t106 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
					let t107: R<1> = R([vcgeq_u32(x12[0], t106[0])]);
					let t108: R<1> = R([vandq_u32(t105[0], t107[0])]);
					t103 = R([vshrq_n_u32::<31>(t108[0])]);
				} else {
					let t109: R<1> = R([vceqq_u32(x13[0], t9[0])]);
					let t110 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
					let t111: R<1> = R([vceqq_u32(x12[0], t110[0])]);
					let t112: R<1> = R([vandq_u32(t109[0], t111[0])]);
					t103 = R([vshrq_n_u32::<31>(t112[0])]);
				}
				x14 = R([vtstq_u32(t103[0], t103[0])]);
				x15 = 0u32;
				let mut t113 = t87;
				loop {
					let t114: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(132usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[0])]);
					t113 = R([vandq_u32(t113[0], t114[0])]);
					if !any(&t113) { break; }
					let t115: R<1>;
					let t116 = bits(&t113);
					if t116.count_ones() <= 2 {
						let t117 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
						let mut t118 = [0u32; 16];
						let mut t119 = t116;
						while t119 != 0 {
							let j = t119.trailing_zeros() as usize;
							t119 &= t119 - 1;
							let t120 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t117[16 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, x15);
							t118[j] = t120;
						}
						t115 = core::mem::transmute::<[u32; 16], R<1>>(t118);
					} else {
						t115 = i9004e70e911332b5(l, lid0, t113, x11, x15);
					}
					let t121: R<1>;
					let t122 = bits(&t113);
					if t122.count_ones() <= 2 {
						let mut t123 = [0u32; 16];
						let mut t124 = t122;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x15);
							t123[j] = t125;
						}
						t121 = core::mem::transmute::<[u32; 16], R<1>>(t123);
					} else {
						let t126 = ia5c16cbc3ac1a6ed(l, lid0, t113, x0, x15);
						t121 = splat(t126);
					}
					let t127: R<1> = R([vceqq_u32(t115[0], t121[0])]);
					x14 = R([vbslq_u32(t113[0], t127[0], x14[0])]);
					let t128: R<1> = R([vandq_u32(t113[0], live[0])]);
					let t129 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t130: R<1> = R([vmvnq_u32(x14[0])]);
				let t131: R<1> = R([vandq_u32(t87[0], t130[0])]);
				if any(&t131) {
					t90 = R([vorrq_u32(t90[0], t131[0])]);
				}
				let t132: R<1> = R([vbicq_u32(vandq_u32(t87[0], live[0]), t90[0])]);
				if any(&t132) {
					if ((x6) == (0u32)) {
						if any(&t132) { (x0.wrapping_add(148usize) as *mut u32).write_unaligned(4u32); }
						let t133 = splat64(x0 as usize as u64);
						i5cd22327c79c12d6(l, lid0, t132, t133, x11);
						live = R([vbicq_u32(live[0], t132[0])]);
					}
					let t134: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t90[0])]);
					if any(&t134) {
						x16 = splat64(2611923443488327891u64);
						x17 = 0u32;
						loop {
							if !(x17 < (x0.wrapping_add(132usize) as *const u32).read_unaligned()) { break; }
							let t135: R<2>;
							let t136 = bits(&t134);
							if t136.count_ones() <= 2 {
								let mut t137 = [0u32; 32];
								let mut t138 = t136;
								while t138 != 0 {
									let j = t138.trailing_zeros() as usize;
									t138 &= t138 - 1;
									let t139 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), x0, x17);
									let t140: u64 = t139 as u64;
									t137[j] = t140 as u32;
									t137[16 + j] = (t140 >> 32) as u32;
								}
								t135 = core::mem::transmute::<[u32; 32], R<2>>(t137);
							} else {
								let t141 = ic9d296e850b525cf(l, lid0, t134, x0, x17);
								t135 = splat64(t141 as u64);
							}
							let t142: R<2>;
							let t143 = bits(&t134);
							if t143.count_ones() <= 2 {
								let t144 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
								let t145 = core::mem::transmute::<R<2>, [u32; 32]>(t135);
								let mut t146 = [0u32; 32];
								let mut t147 = t143;
								while t147 != 0 {
									let j = t147.trailing_zeros() as usize;
									t147 &= t147 - 1;
									let t148 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t144[16 + j] as u64) << 32 | t144[j] as u64, (t145[16 + j] as u64) << 32 | t145[j] as u64);
									let t149: u64 = t148;
									t146[j] = t149 as u32;
									t146[16 + j] = (t149 >> 32) as u32;
								}
								t142 = core::mem::transmute::<[u32; 32], R<2>>(t146);
							} else {
								let t150 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t142 = i9746db4fcee249a6(l, lid0, t134, t150, 0u32, x16, t135);
							}
							x16 = t142;
							let t151 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						let t152: R<2>;
						let t153 = bits(&t134);
						if t153.count_ones() <= 2 {
							let t154 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
							let mut t155 = [0u32; 32];
							let mut t156 = t153;
							while t156 != 0 {
								let j = t156.trailing_zeros() as usize;
								t156 &= t156 - 1;
								let t157 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t154[16 + j] as u64) << 32 | t154[j] as u64);
								let t158: u64 = t157;
								t155[j] = t158 as u32;
								t155[16 + j] = (t158 >> 32) as u32;
							}
							t152 = core::mem::transmute::<[u32; 32], R<2>>(t155);
						} else {
							let t159 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
							t152 = ic27d7adb93d375ca(l, lid0, t134, t159, 0u32, x9, x16);
						}
						x18 = t152;
						if any(&t134) { (x0.wrapping_add(148usize) as *mut u32).write_unaligned(1u32); }
						if any(&t134) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(x9); }
						let t160 = shr64(x18, 32u64 as u32);
						let t161: R<1> = R([t160[0]]);
						let t162 = bits(&t134);
						if t162 != 0 {
						    let j = 31 - t162.leading_zeros() as usize;
						    (x0.wrapping_add(156usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t161)[j]);
						}
						let t163: R<1> = R([x18[0]]);
						let t164 = splat((x0.wrapping_add(156usize) as *const u32).read_unaligned());
						let t165: R<1> = R([vaddq_u32(t164[0], t163[0])]);
						let t166 = bits(&t134);
						if t166 != 0 {
						    let j = 31 - t166.leading_zeros() as usize;
						    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t165)[j]);
						}
						live = R([vbicq_u32(live[0], t134[0])]);
					}
				}
				let t167: R<1> = R([vandq_u32(t87[0], live[0])]);
				let t168 = x9;
				x9 = x9.wrapping_add(1u32);
				t87 = R([vandq_u32(t87[0], live[0])]);
			}
		}
		let t169: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t170 = x6;
		x6 = x6.wrapping_add(1u32);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	if any(&live) {
		let t171: R<1> = R([vceqq_u32(x5[0], t9[0])]);
		let t172: R<1> = R([vandq_u32(live[0], t171[0])]);
		{
			live = R([vbicq_u32(live[0], t172[0])]);
		}
		if any(&live) {
			x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
			x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
			let mut t173 = live;
			loop {
				let t174: R<1> = R([vcltq_u32(x19[0], x20[0])]);
				t173 = R([vandq_u32(t173[0], t174[0])]);
				if !any(&t173) { break; }
				let t175: R<1> = R([vaddq_u32(x19[0], x20[0])]);
				x21 = R([vshlq_u32(t175[0], vdupq_n_s32(-1))]);
				let t176 = splat64(x0 as usize as u64);
				let t177 = i70cdc4b64460dd88(l, lid0, t173, t176, t0.as_ptr(), x21, x5);
				let t178 = splat(0i32 as u32);
				let t179: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t177[0]), vreinterpretq_s32_u32(t178[0]))]);
				let t180: R<1> = R([vandq_u32(t173[0], t179[0])]);
				{
					let t181 = splat(1u32);
					let t182: R<1> = R([vaddq_u32(x21[0], t181[0])]);
					x19 = R([vbslq_u32(t180[0], t182[0], x19[0])]);
				}
				let t183: R<1> = R([vbicq_u32(t173[0], t179[0])]);
				{
					x20 = R([vbslq_u32(t183[0], x21[0], x20[0])]);
				}
			}
			(x0.wrapping_add(148usize) as *mut u32).write_unaligned(0u32);
			let t184 = bits(&live);
			if t184 != 0 {
			    let j = 31 - t184.leading_zeros() as usize;
			    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x5)[j]);
			}
			let t185 = bits(&live);
			if t185 != 0 {
			    let j = 31 - t185.leading_zeros() as usize;
			    (x0.wrapping_add(156usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x19)[j]);
			}
		}
	}
}

/// `k0_index_for`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i882a268fddb8d7ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `wv_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i884f2e91fec55859(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: R<1>, x5: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x5);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(x0 as *const u8, t9, 1);
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
			let mut t17 = [0u32; 32];
			let mut t18 = t12;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = iefa205f55347dfa4(l, lid0, splat(u32::MAX), x0, ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, ((t14[16 + j] as u64) << 32 | t14[j] as u64) as i64, x3, t15[j], t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
				t17[16 + j] = vgetq_lane_u32::<0>(t19[1]);
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			t11 = id17566fa036f6862(l, lid0, t5, x0, x1, x2, x3, x4, t10);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t4[r])));
	}
	if any(&t6) {
		let t20: R<2>;
		let t21 = bits(&t6);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t23 = [0u32; 32];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), x0, t22[j]);
				let t26: u64 = t25 as u64;
				t23[j] = t26 as u32;
				t23[16 + j] = (t26 >> 32) as u32;
			}
			t20 = core::mem::transmute::<[u32; 32], R<2>>(t23);
		} else {
			let t27 = splat64(x0 as usize as u64);
			t20 = i6b87902b078cd66c(l, lid0, t6, t27, x5);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t20[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `wv_xval`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i885dd95f9484c137(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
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
		let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 88);
		let t13 = splat(4u32);
		let t14: R<1> = R([vaddq_u32(x1[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t12 + cat_w(t15, Z1);
		let t17 = lda_u32(t16, t9);
		let t18 = i0b965c0082eba35a(l, lid0, t9, x0b, x0i, t17);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t18[r], t8[r])));
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 88);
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

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8863d677e9c682e4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = ia39f4ffb3f5259b3(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i5605a1ae00724536(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i35c2d45e0abb7129(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = i5605a1ae00724536(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ic_mask`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i889334a4d0167dda(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) == (0u32)) {
		t0 = 0u64;
	} else {
		let t1: u64;
		if ((x0) >= (64u32)) {
			t1 = !0u64;
		} else {
			t1 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `fx_wants`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88ad238efce0cfa7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 88);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t7, 88);
		let t9 = splat(1u32);
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12: R<1> = R([vmvnq_u32(x2[0])]);
			let t13 = ix_on(t11, t0);
			let t14 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t13, 88);
			let t15: R<1> = R([vcneq_u32(t14[0], t9[0])]);
			let t16: R<1> = R([vorrq_u32(t12[0], t15[0])]);
			let t17 = splat(0i32 as u32);
			let t18: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x1[0]), vreinterpretq_s32_u32(t17[0]))]);
			let t19: R<1> = R([vorrq_u32(t16[0], t18[0])]);
			res = R([vbslq_u32(t11[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t20 = ix_on(live, t0);
			let t21 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t20, 88);
			let t22 = splat(2u32);
			let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(x2[0], t23[0])]);
			let t25 = splat(0i32 as u32);
			let t26: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x1[0]), vreinterpretq_s32_u32(t25[0]))]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}


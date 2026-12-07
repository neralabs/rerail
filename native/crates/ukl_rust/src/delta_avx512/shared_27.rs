//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `anti_rows_anti_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a783b4aea565965(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i361983a813197899(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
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

/// `wv_mix`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a7b18f3f38f0fb7(l: &Launch, lid0: u32, k: R<1>, mut x0: R<1>, x1: R<2>) -> R<1> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = x1;
	let t0: R<1> = R([x2[0]]);
	let t1: R<1> = R([veorq_u32(x0[0], t0[0])]);
	let t2 = splat(2246822519u32);
	x0 = R([vmulq_u32(t1[0], t2[0])]);
	let t3 = shr64(x2, 32u64 as u32);
	let t4: R<1> = R([t3[0]]);
	let t5: R<1> = R([veorq_u32(x0[0], t4[0])]);
	let t6 = splat(3266489917u32);
	res = R([vmulq_u32(t5[0], t6[0])]);
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a907a1fd05b018b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 4u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(24u32);
	let t5: R<1> = R([vmulq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x3 = t3 + cat_w(t6, Z1);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i9b1c3f4b861184ea(l, lid0, live, x3, t8, 8u32);
	let t10: R<1> = R([t9[0]]);
	x4 = x3 + cat_w(t10, Z1);
	let t11 = addrs_w(x4, live);
	x5 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t12 = splat(4095u32);
	x6 = R([vandq_u32(x1[0], t12[0])]);
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	if any(&t18) {
		let t19 = splat(64u32);
		let t20: R<1> = R([vmulq_u32(x5[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		let t23: R<2>;
		let t24 = bits(&t18);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<2>, [u32; 32]>(t22);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t27 = [0u32; 32];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t25[16 + j] as u64) << 32 | t25[j] as u64) as u64 as usize as *const u8, t26[j]);
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[16 + j] = (t30 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 32], R<2>>(t27);
		} else {
			t23 = icfc42eae69312c46(l, lid0, t18, t22, x6);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t18[0], t23[r], res[r])));
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t31 = splat(2u32);
		let t32: R<1> = R([vmulq_u32(t31[0], x5[0])]);
		let t33 = splat(64u32);
		let t34: R<1> = R([vmulq_u32(t32[0], t33[0])]);
		let t35: R<1> = R([t34[0]]);
		let t36 = x4 + cat_w(t35, Z1);
		let t37: R<2>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t36);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t41 = [0u32; 32];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				let t44: u64 = t43 as u64;
				t41[j] = t44 as u32;
				t41[16 + j] = (t44 >> 32) as u32;
			}
			t37 = core::mem::transmute::<[u32; 32], R<2>>(t41);
		} else {
			t37 = icfc42eae69312c46(l, lid0, live, t36, x6);
		}
		x7 = t37;
		let t45: R<1> = R([vmulq_u32(t31[0], x5[0])]);
		let t46: R<1> = R([vaddq_u32(t45[0], t16[0])]);
		let t47: R<1> = R([vmulq_u32(t46[0], t33[0])]);
		let t48: R<1> = R([t47[0]]);
		let t49 = x4 + cat_w(t48, Z1);
		let t50: R<2>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = core::mem::transmute::<R<2>, [u32; 32]>(t49);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t54 = [0u32; 32];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t52[16 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, t53[j]);
				let t57: u64 = t56 as u64;
				t54[j] = t57 as u32;
				t54[16 + j] = (t57 >> 32) as u32;
			}
			t50 = core::mem::transmute::<[u32; 32], R<2>>(t54);
		} else {
			t50 = icfc42eae69312c46(l, lid0, live, t49, x6);
		}
		x8 = t50;
		let t58 = x3 + splat64(4u64);
		let t59: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
		let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<1> = R([t60[0]]);
		let t62 = shlv64(x7, t61);
		let t63 = t62 | x8;
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t63[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `kill_place_pass`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a932a09aea4f183(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t1: R<1> = R([vaddq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x3 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = icaddf96784b4e1cc(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a9c1aa42c4f4799(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 144);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 144);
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
				let t18 = i019732591ee018c1(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i79be5bd5b616780b(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t37 = [0u32; 16];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 144);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t69 = [0u32; 16];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[16 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 16], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = ic94bb583a9623314(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t86);
						let mut t91 = [0u32; 16];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[16 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t102 = [0u32; 16];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[16 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 16], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t110 = [0u32; 16];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 16], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t118 = [0u32; 16];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 16], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ad52e982079a00c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 4u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(24u32);
	let t5: R<1> = R([vmulq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x3 = t3 + cat_w(t6, Z1);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i9b1c3f4b861184ea(l, lid0, live, x3, t8, 8u32);
	let t10: R<1> = R([t9[0]]);
	x4 = x3 + cat_w(t10, Z1);
	let t11 = addrs_w(x4, live);
	x5 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t12 = splat(4095u32);
	x6 = R([vandq_u32(x1[0], t12[0])]);
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let t19 = splat(64u32);
		let t20: R<1> = R([vmulq_u32(x5[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		res = i1232130a5d5eea34(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t25 = splat(64u32);
	let t26: R<1> = R([vmulq_u32(t24[0], t25[0])]);
	let t27: R<1> = R([t26[0]]);
	let t28 = x4 + cat_w(t27, Z1);
	x7 = i1232130a5d5eea34(l, lid0, live, t28, x6);
	let t29: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t30: R<1> = R([vaddq_u32(t29[0], t16[0])]);
	let t31: R<1> = R([vmulq_u32(t30[0], t25[0])]);
	let t32: R<1> = R([t31[0]]);
	let t33 = x4 + cat_w(t32, Z1);
	x8 = i1232130a5d5eea34(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<1> = R([t36[0]]);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aeccbcff03dc744(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>);
	return res;
}

/// `k0_pass_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b28dec639ef920b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i24165b797fd39932(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i24165b797fd39932(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `st_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b371e870e33c626(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b5e2acd802532ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<1> {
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
						let t40 = ic09a807fc5542f37(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(24)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
				} else {
					t35 = i8559da1a7344f8a5(l, lid0, t31, x0, t34, x1b, x1i);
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

/// `wv_gsum`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b5f42f5580ce218(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `wv_rwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b727ddd160a9ad8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>, x5: bool) -> R<1> {
	let mut x16 = [[0u8; 208]; 16];
	let mut x30 = [[0u8; 208]; 16];
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x31, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z1; 28];
	let [mut x21, mut x32] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x6 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = Z1;
	x7 = t6;
	let t7: R<1>;
	if x5 {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 144);
		let t10 = i6b371e870e33c626(l, lid0, live, t9, x1);
		let t11 = splat(1u32);
		t7 = R([vsubq_u32(t10[0], t11[0])]);
	} else {
		t7 = splat(4294967295u32);
	}
	x8 = t7;
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x6[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	{
		res = R([vbslq_u32(t14[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t14[0])]);
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 144);
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t16);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t21 = [0u32; 16];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = t23;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			t17 = i4e7f85ed6c92bde8(l, lid0, live, t16, x1);
		}
		let t24 = splat(2u32);
		let t25: R<1> = R([vcneq_u32(t17[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			let t27 = ix_on(t26, t0);
			let t28 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t27, 144);
			let t29: R<1>;
			let t30 = bits(&t26);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<2>, [u32; 32]>(t28);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t33 = [0u32; 16];
				let mut t34 = t30;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
					t33[j] = t35;
				}
				t29 = core::mem::transmute::<[u32; 16], R<1>>(t33);
			} else {
				t29 = i4e7f85ed6c92bde8(l, lid0, t26, t28, x1);
			}
			let t36 = ix_on(t26, t0);
			let t37 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t36, 144);
			let t38 = ix_on(t26, t0);
			let t39 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t38, 144);
			let t40 = ix_on(t26, t0);
			let t41 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t40, 144);
			let t42: R<1>;
			let t43 = bits(&t26);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t41);
				let mut t46 = [0u32; 16];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32);
					t46[j] = t48;
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t46);
			} else {
				t42 = i5eb6b67aede8ef98(l, lid0, t26, t39, t41, t24);
			}
			let t49: R<1> = R([t42[0]]);
			let t50 = t37 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, t26);
			let t52: R<1>;
			let t53 = bits(&t26);
			if t53.count_ones() <= 2 {
				let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
				let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t51);
				let mut t57 = [0u32; 16];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t54[j], t55[j], t56[j] as i32);
					t57[j] = t59;
				}
				t52 = core::mem::transmute::<[u32; 16], R<1>>(t57);
			} else {
				t52 = ifb2ef948ef033061(l, lid0, t26, x0b, x0i, x6, t29, t51);
			}
			x9 = t52;
			let t60 = ix_on(t26, t0);
			let t61 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t60, 144);
			let t62: R<1>;
			let t63 = bits(&t26);
			if t63.count_ones() <= 2 {
				let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t66 = [0u32; 16];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t69 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t68, t65[j]);
					t66[j] = t69;
				}
				t62 = core::mem::transmute::<[u32; 16], R<1>>(t66);
			} else {
				t62 = ia3586671335efce3(l, lid0, t26, t61, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x10 = t62;
			let t70: R<1> = R([vceqq_u32(x9[0], t12[0])]);
			let t71: R<1> = R([vandq_u32(t26[0], t70[0])]);
			if any(&t71) {
				let t72: R<1> = R([vcneq_u32(x10[0], t12[0])]);
				let mut t73 = Z1;
				let t74: R<1> = R([vandq_u32(t71[0], t72[0])]);
				let t75: R<1> = R([vbicq_u32(t71[0], t72[0])]);
				if any(&t74) {
					let t76 = ided2ab2cc1ed7c1e(l, lid0, t74, x0b, x0i, x1, x10, x2, x3, x4, t6);
					t73 = R([vbslq_u32(t74[0], t76[0], t73[0])]);
				}
				{
					t73 = R([vbslq_u32(t75[0], t6[0], t73[0])]);
				}
				res = R([vbslq_u32(t71[0], t73[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
			let t77: R<1> = R([vandq_u32(t26[0], live[0])]);
			if any(&t77) {
				let t78 = ix_on(t77, t0);
				let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 144);
				let t80: R<1>;
				let t81 = bits(&t77);
				if t81.count_ones() <= 2 {
					let t82 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
					let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t84 = [0u32; 16];
					let mut t85 = t81;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t82[16 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
						t84[j] = t86;
					}
					t80 = core::mem::transmute::<[u32; 16], R<1>>(t84);
				} else {
					t80 = i4e7f85ed6c92bde8(l, lid0, t77, t79, x1);
				}
				let t87 = splat(4u32);
				x11 = R([vceqq_u32(t80[0], t87[0])]);
				let t88 = ix_on(t77, t0);
				let t89 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t88, 144);
				let t90: R<1>;
				let t91 = bits(&t77);
				if t91.count_ones() <= 2 {
					let t92 = core::mem::transmute::<R<2>, [u32; 32]>(t89);
					let t93 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t94 = [0u32; 16];
					let mut t95 = t91;
					while t95 != 0 {
						let j = t95.trailing_zeros() as usize;
						t95 &= t95 - 1;
						let t96 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t92[16 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8, t93[j], 2u32);
						t94[j] = t96;
					}
					t90 = core::mem::transmute::<[u32; 16], R<1>>(t94);
				} else {
					t90 = i5fc9e3d704c246fd(l, lid0, t77, t89, x6, 2u32);
				}
				x12 = t90;
				let t97: R<1> = R([vceqq_u32(x12[0], t12[0])]);
				let t98: R<1> = R([vandq_u32(x11[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t77[0], t98[0])]);
				{
					res = R([vbslq_u32(t99[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
				let t100: R<1> = R([vandq_u32(t77[0], live[0])]);
				if any(&t100) {
					let mut t101 = Z1;
					let t102: R<1> = R([vandq_u32(t100[0], x11[0])]);
					let t103: R<1> = R([vbicq_u32(t100[0], x11[0])]);
					if any(&t102) {
						let t104 = ix_on(t102, t0);
						let t105 = ld_u64(x0b as *const u8, t104, 144);
						let t106: R<1>;
						let t107 = bits(&t102);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<2>, [u32; 32]>(t105);
							let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t110 = [0u32; 16];
							let mut t111 = t107;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t108[16 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j]);
								t110[j] = vgetq_lane_u32::<0>(t112[0]);
							}
							t106 = core::mem::transmute::<[u32; 16], R<1>>(t110);
						} else {
							t106 = i1076c85d08a18ff8(l, lid0, t102, t105, x12);
						}
						t101 = R([vbslq_u32(t102[0], t106[0], t101[0])]);
					}
					{
						t101 = R([vbslq_u32(t103[0], t6[0], t101[0])]);
					}
					x13 = t101;
					let t113 = ix_on(t100, t0);
					let t114 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t113, 144);
					let t115: R<1>;
					let t116 = bits(&t100);
					if t116.count_ones() <= 2 {
						let t117 = core::mem::transmute::<R<2>, [u32; 32]>(t114);
						let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
						let mut t119 = [0u32; 16];
						let mut t120 = t116;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t122 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t117[16 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t121, t118[j]);
							t119[j] = t122;
						}
						t115 = core::mem::transmute::<[u32; 16], R<1>>(t119);
					} else {
						t115 = ia3586671335efce3(l, lid0, t100, t114, x0b.wrapping_add(40u64 as usize), x0i, x6);
					}
					x14 = t115;
					let t123 = ix_on(t100, t0);
					let t124 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t123, 144);
					let t125: R<1>;
					let t126 = bits(&t100);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<2>, [u32; 32]>(t124);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t129 = [0u32; 16];
						let mut t130 = t126;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t127[16 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t128[j]);
							t129[j] = t131;
						}
						t125 = core::mem::transmute::<[u32; 16], R<1>>(t129);
					} else {
						t125 = i4e7f85ed6c92bde8(l, lid0, t100, t124, x1);
					}
					let t132 = splat(3u32);
					let t133: R<1> = R([vceqq_u32(t125[0], t132[0])]);
					let t134: R<1> = R([vandq_u32(t100[0], t133[0])]);
					let mut t135: R<1> = t133;
					if any(&t134) {
						let t136 = ix_on(t134, t0);
						let t137 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t136, 144);
						let t138 = ix_on(t134, t0);
						let t139 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t138, 144);
						let t140 = ix_on(t134, t0);
						let t141 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t140, 144);
						let t142: R<1>;
						let t143 = bits(&t134);
						if t143.count_ones() <= 2 {
							let t144 = core::mem::transmute::<R<2>, [u32; 32]>(t139);
							let t145 = core::mem::transmute::<R<1>, [u32; 16]>(t141);
							let mut t146 = [0u32; 16];
							let mut t147 = t143;
							while t147 != 0 {
								let j = t147.trailing_zeros() as usize;
								t147 &= t147 - 1;
								let t148 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t144[16 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], 2u32);
								t146[j] = t148;
							}
							t142 = core::mem::transmute::<[u32; 16], R<1>>(t146);
						} else {
							t142 = i5eb6b67aede8ef98(l, lid0, t134, t139, t141, t24);
						}
						let t149: R<1> = R([t142[0]]);
						let t150 = t137 + cat_w(t149, Z1);
						let t151 = lda_u32(t150, t134);
						let t152 = splat(0i32 as u32);
						let t153: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t151[0]), vreinterpretq_s32_u32(t152[0]))]);
						t135 = R([vbslq_u32(t134[0], t153[0], t135[0])]);
					}
					x15 = t135;
					let t154 = ife06c99d4510e239(l, lid0, t100, x0b, x0i, x1, x6, x9);
					let t155 = core::mem::transmute::<R<1>, [u32; 16]>(t100);
					for j in 0..16 { if t155[j] != 0 { core::ptr::copy(((t154.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i775a7da2822a702e(l, lid0, t100, x0b, x0i, x16.as_mut_ptr() as *const u8, 0u32, x1, x6, x14);
					x17 = i096bc9f7df4d6733(l, lid0, t100, x16.as_mut_ptr() as *const u8, 0u32);
					let mut t156 = t100;
					loop {
						let t157: R<1> = R([vcneq_u32(x17[0], t12[0])]);
						t156 = R([vandq_u32(t156[0], t157[0])]);
						if !any(&t156) { break; }
						let mut t158 = Z1;
						let t159: R<1> = R([vandq_u32(t156[0], x11[0])]);
						let mut t160: R<1> = x11;
						if any(&t159) {
							let t161: R<1> = R([vcgeq_u32(x17[0], x13[0])]);
							let t162: R<1> = R([vbicq_u32(t159[0], t161[0])]);
							let mut t163: R<1> = t161;
							if any(&t162) {
								let t164 = ix_on(t162, t0);
								let t165 = ld_u64(x0b as *const u8, t164, 144);
								let t166 = ic8804ddb89aa1363(l, lid0, t162, t165, x12, x17);
								let t167: R<1> = R([vmvnq_u32(t166[0])]);
								t163 = R([vbslq_u32(t162[0], t167[0], t163[0])]);
							}
							t160 = R([vbslq_u32(t159[0], t163[0], t160[0])]);
						}
						let t168: R<1> = R([vandq_u32(t156[0], t160[0])]);
						if any(&t168) {
							t158 = R([vorrq_u32(t158[0], t168[0])]);
						}
						let t169: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t158[0])]);
						if any(&t169) {
							let t170 = id5d6295490e2fa8c(l, lid0, t169, x0b, x0i, x1, x6, x9, x17);
							let t171: R<1> = R([vmvnq_u32(t170[0])]);
							let t172: R<1> = R([vandq_u32(t169[0], t171[0])]);
							if any(&t172) {
								t158 = R([vorrq_u32(t158[0], t172[0])]);
							}
							let t173: R<1> = R([vbicq_u32(vandq_u32(t169[0], live[0]), t158[0])]);
							if any(&t173) {
								let t174: R<1> = R([vcneq_u32(x14[0], t12[0])]);
								let t175: R<1> = R([vandq_u32(t173[0], t174[0])]);
								let mut t176: R<1> = t174;
								if any(&t175) {
									let t177 = ix_on(t175, t0);
									let t178 = ld_u64(x0b as *const u8, t177, 144);
									let t179 = ix_on(t175, t0);
									let t180 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t179, 144);
									let t181 = i20712c4b862e438a(l, lid0, t175, t178, t180, x0b.wrapping_add(40u64 as usize), x0i, x6, x14, x9, x17, x15);
									let t182: R<1> = R([vmvnq_u32(t181[0])]);
									t176 = R([vbslq_u32(t175[0], t182[0], t176[0])]);
								}
								let t183: R<1> = R([vandq_u32(t173[0], t176[0])]);
								if any(&t183) {
									t158 = R([vorrq_u32(t158[0], t183[0])]);
								}
								let t184: R<1> = R([vbicq_u32(vandq_u32(t173[0], live[0]), t158[0])]);
								if any(&t184) {
									let t185: R<1>;
									let t186 = bits(&t184);
									if t186.count_ones() <= 2 {
										let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t188 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
										let t189 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t191 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
										let mut t192 = [0u32; 16];
										let mut t193 = t186;
										while t193 != 0 {
											let j = t193.trailing_zeros() as usize;
											t193 &= t193 - 1;
											let t194 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t187[j], t188[j], 1i32, ((t189[16 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
											t192[j] = t194;
										}
										t185 = core::mem::transmute::<[u32; 16], R<1>>(t192);
									} else {
										let t195 = splat(1i32 as u32);
										t185 = i4f478a473be8b1f3(l, lid0, t184, x0b, x0i, x1, x17, t195, x3, x4, x7);
									}
									x7 = R([vbslq_u32(t184[0], t185[0], x7[0])]);
									if x2 {
										res = R([vbslq_u32(t184[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], t184[0])]);
									}
								}
							}
						}
						let t196: R<1> = R([vandq_u32(t156[0], live[0])]);
						let t197 = i096bc9f7df4d6733(l, lid0, t196, x16.as_mut_ptr() as *const u8, 0u32);
						x17 = R([vbslq_u32(t196[0], t197[0], x17[0])]);
						t156 = R([vandq_u32(t156[0], live[0])]);
					}
					let t198: R<1> = R([vandq_u32(t100[0], live[0])]);
					if any(&t198) {
						let t199: R<1> = R([vcneq_u32(x14[0], t12[0])]);
						let mut t200 = Z1;
						let t201: R<1> = R([vandq_u32(t198[0], t199[0])]);
						let t202: R<1> = R([vbicq_u32(t198[0], t199[0])]);
						if any(&t201) {
							let t203 = ided2ab2cc1ed7c1e(l, lid0, t201, x0b, x0i, x1, x14, x2, x3, x4, x7);
							t200 = R([vbslq_u32(t201[0], t203[0], t200[0])]);
						}
						{
							t200 = R([vbslq_u32(t202[0], x7[0], t200[0])]);
						}
						res = R([vbslq_u32(t198[0], t200[0], res[0])]);
						live = R([vbicq_u32(live[0], t198[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t204 = ix_on(live, t0);
			let t205 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t204, 144);
			let t206: R<1>;
			let t207 = bits(&live);
			if t207.count_ones() <= 2 {
				let t208 = core::mem::transmute::<R<2>, [u32; 32]>(t205);
				let t209 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t210 = [0u32; 16];
				let mut t211 = t207;
				while t211 != 0 {
					let j = t211.trailing_zeros() as usize;
					t211 &= t211 - 1;
					let t212: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t213 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t208[16 + j] as u64) << 32 | t208[j] as u64) as usize as *const u8, t212, t209[j]);
					t210[j] = t213;
				}
				t206 = core::mem::transmute::<[u32; 16], R<1>>(t210);
			} else {
				t206 = i9de3ebb6eb66c3a8(l, lid0, live, t205, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x18 = t206;
			let t214: R<1> = R([vcneq_u32(x18[0], t12[0])]);
			let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
			if any(&t215) {
				let t216: R<1>;
				let t217 = bits(&t215);
				if t217.count_ones() <= 2 {
					let t218 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
					let mut t219 = [0u32; 16];
					let mut t220 = t217;
					while t220 != 0 {
						let j = t220.trailing_zeros() as usize;
						t220 &= t220 - 1;
						let t221: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t222 = i652e6620f433241a(l, lid0, splat(u32::MAX), t221, t218[j]);
						t219[j] = t222;
					}
					t216 = core::mem::transmute::<[u32; 16], R<1>>(t219);
				} else {
					t216 = i6690f53b58199138(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x19 = t216;
				let t223: R<1>;
				let t224 = bits(&t215);
				if t224.count_ones() <= 2 {
					let t225 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
					let mut t226 = [0u32; 16];
					let mut t227 = t224;
					while t227 != 0 {
						let j = t227.trailing_zeros() as usize;
						t227 &= t227 - 1;
						let t228: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t229 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t228, t225[j]);
						t226[j] = t229;
					}
					t223 = core::mem::transmute::<[u32; 16], R<1>>(t226);
				} else {
					t223 = id5eba206e02f9d0a(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x20 = t223;
				let t230: R<1> = R([vcgeq_u32(x19[0], x20[0])]);
				let t231: R<1> = R([vandq_u32(t215[0], t230[0])]);
				{
					res = R([vbslq_u32(t231[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vandq_u32(t215[0], live[0])]);
				if any(&t232) {
					let t233 = ix_on(t232, t0);
					let t234 = ld_u64(x0b as *const u8, t233, 144);
					let t235: R<2>;
					let t236 = bits(&t232);
					if t236.count_ones() <= 2 {
						let t237 = core::mem::transmute::<R<2>, [u32; 32]>(t234);
						let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
						let mut t239 = [0u32; 32];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t242 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t237[16 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t241, t238[j]);
							let t243: u64 = t242 as usize as u64;
							t239[j] = t243 as u32;
							t239[16 + j] = (t243 >> 32) as u32;
						}
						t235 = core::mem::transmute::<[u32; 32], R<2>>(t239);
					} else {
						t235 = i60f36124f4439fa2(l, lid0, t232, t234, x0b.wrapping_add(40u64 as usize), x0i, x18);
					}
					x21 = t235;
					let t244 = addrs_w(x21, t232);
					x22 = x19;
					let mut t245 = t232;
					loop {
						let t246: R<1> = R([vcltq_u32(x22[0], x20[0])]);
						t245 = R([vandq_u32(t245[0], t246[0])]);
						if !any(&t245) { break; }
						let mut t247 = Z1;
						let t248 = ix_on(t245, t0);
						let t249 = ld_u64(x0b as *const u8, t248, 144);
						let t250: R<2>;
						let t251 = bits(&t245);
						if t251.count_ones() <= 2 {
							let t252 = core::mem::transmute::<R<2>, [u32; 32]>(t249);
							let mut t253 = [0u32; 32];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t252[16 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[16 + j] = (t256 >> 32) as u32;
							}
							t250 = core::mem::transmute::<[u32; 32], R<2>>(t253);
						} else {
							t250 = i524ceb8a82eb5d04(l, lid0, t245, t249);
						}
						i17ff651b8f259c45(l, lid0, t245, t250, 1u32);
						let t257 = i1ce4a570858d7564(l, lid0, t245, x0b, x0i, x1, x21, x22);
						let t258: R<1> = R([vmvnq_u32(t257[0])]);
						let t259: R<1> = R([vandq_u32(t245[0], t258[0])]);
						if any(&t259) {
							t247 = R([vorrq_u32(t247[0], t259[0])]);
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t245[0], live[0]), t247[0])]);
						if any(&t260) {
							let t261: R<1>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = core::mem::transmute::<R<2>, [u32; 32]>(x21);
								let t264 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let mut t265 = [0u32; 16];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t263[16 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j]);
									t265[j] = t267 as u32;
								}
								t261 = core::mem::transmute::<[u32; 16], R<1>>(t265);
							} else {
								t261 = i1c16358baa90b734(l, lid0, t260, x21, x22);
							}
							let t268: R<1>;
							let t269 = bits(&t260);
							if t269.count_ones() <= 2 {
								let t270 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t271 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let t272 = core::mem::transmute::<R<1>, [u32; 16]>(t261);
								let t273 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t274 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t275 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
								let mut t276 = [0u32; 16];
								let mut t277 = t269;
								while t277 != 0 {
									let j = t277.trailing_zeros() as usize;
									t277 &= t277 - 1;
									let t278 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t270[j], t271[j], t272[j] as i32, ((t273[16 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8, t274[j], t275[j]);
									t276[j] = t278;
								}
								t268 = core::mem::transmute::<[u32; 16], R<1>>(t276);
							} else {
								t268 = i4f478a473be8b1f3(l, lid0, t260, x0b, x0i, x1, x22, t261, x3, x4, x7);
							}
							x7 = R([vbslq_u32(t260[0], t268[0], x7[0])]);
							if x2 {
								res = R([vbslq_u32(t260[0], x7[0], res[0])]);
								live = R([vbicq_u32(live[0], t260[0])]);
							}
						}
						let t279: R<1> = R([vandq_u32(t245[0], live[0])]);
						let t280 = x22;
						x22 = R([vsubq_u32(x22[0], t279[0])]);
						t245 = R([vandq_u32(t245[0], live[0])]);
					}
					let t281: R<1> = R([vandq_u32(t232[0], live[0])]);
					if any(&t281) {
						res = R([vbslq_u32(t281[0], x7[0], res[0])]);
						live = R([vbicq_u32(live[0], t281[0])]);
					}
				}
			}
			if any(&live) {
				let t282: R<1>;
				let t283 = bits(&live);
				if t283.count_ones() <= 2 {
					let mut t284 = [0u32; 16];
					let mut t285 = t283;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t287 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t286);
						t284[j] = if t287 { u32::MAX } else { 0 };
					}
					t282 = core::mem::transmute::<[u32; 16], R<1>>(t284);
				} else {
					t282 = i880963914f6e299e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t288: R<1> = R([vmvnq_u32(t282[0])]);
				let t289: R<1> = R([vandq_u32(live[0], t288[0])]);
				{
					res = R([vbslq_u32(t289[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t289[0])]);
				}
				if any(&live) {
					let t290 = ix_on(live, t0);
					let t291 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t290, 144);
					let t292: R<1>;
					let t293 = bits(&live);
					if t293.count_ones() <= 2 {
						let t294 = core::mem::transmute::<R<2>, [u32; 32]>(t291);
						let t295 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
						let mut t296 = [0u32; 16];
						let mut t297 = t293;
						while t297 != 0 {
							let j = t297.trailing_zeros() as usize;
							t297 &= t297 - 1;
							let t298 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t294[16 + j] as u64) << 32 | t294[j] as u64) as usize as *const u8, t295[j], 2u32);
							t296[j] = t298;
						}
						t292 = core::mem::transmute::<[u32; 16], R<1>>(t296);
					} else {
						t292 = i5fc9e3d704c246fd(l, lid0, live, t291, x6, 2u32);
					}
					x23 = R([vbslq_u32(live[0], t292[0], x23[0])]);
					let t299 = ix_on(live, t0);
					let t300 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t299, 144);
					let t301: R<1>;
					let t302 = bits(&live);
					if t302.count_ones() <= 2 {
						let t303 = core::mem::transmute::<R<2>, [u32; 32]>(t300);
						let t304 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
						let mut t305 = [0u32; 16];
						let mut t306 = t302;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t303[16 + j] as u64) << 32 | t303[j] as u64) as usize as *const u8, t304[j], 3u32);
							t305[j] = t307;
						}
						t301 = core::mem::transmute::<[u32; 16], R<1>>(t305);
					} else {
						t301 = i5fc9e3d704c246fd(l, lid0, live, t300, x6, 3u32);
					}
					x24 = t301;
					let t308 = ix_on(live, t0);
					let t309 = ld_u64(x0b as *const u8, t308, 144);
					let t310: R<1>;
					let t311 = bits(&live);
					if t311.count_ones() <= 2 {
						let t312 = core::mem::transmute::<R<2>, [u32; 32]>(t309);
						let t313 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t314 = [0u32; 16];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t312[16 + j] as u64) << 32 | t312[j] as u64) as usize as *const u8, t313[j]);
							t314[j] = vgetq_lane_u32::<0>(t316[0]);
						}
						t310 = core::mem::transmute::<[u32; 16], R<1>>(t314);
					} else {
						t310 = i1076c85d08a18ff8(l, lid0, live, t309, x23);
					}
					x25 = t310;
					let t317 = ix_on(live, t0);
					let t318 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t317, 144);
					let t319: R<1>;
					let t320 = bits(&live);
					if t320.count_ones() <= 2 {
						let t321 = core::mem::transmute::<R<2>, [u32; 32]>(t318);
						let t322 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t323 = [0u32; 16];
						let mut t324 = t320;
						while t324 != 0 {
							let j = t324.trailing_zeros() as usize;
							t324 &= t324 - 1;
							let t325 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t321[16 + j] as u64) << 32 | t321[j] as u64) as usize as *const u8, t322[j]);
							t323[j] = if t325 { u32::MAX } else { 0 };
						}
						t319 = core::mem::transmute::<[u32; 16], R<1>>(t323);
					} else {
						t319 = i9b718872bf565273(l, lid0, live, t318, x1);
					}
					let mut t326 = Z1;
					let t327: R<1> = R([vandq_u32(live[0], t319[0])]);
					let t328: R<1> = R([vbicq_u32(live[0], t319[0])]);
					{
						let t329 = splat((-1i32) as u32);
						t326 = R([vbslq_u32(t327[0], t329[0], t326[0])]);
					}
					{
						let t330 = splat(1i32 as u32);
						t326 = R([vbslq_u32(t328[0], t330[0], t326[0])]);
					}
					x26 = t326;
					let t331: R<1>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let mut t333 = [0u32; 16];
						let mut t334 = t332;
						while t334 != 0 {
							let j = t334.trailing_zeros() as usize;
							t334 &= t334 - 1;
							let t335 = ia9bb32a5b1fddf7b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)));
							t333[j] = vgetq_lane_u32::<0>(t335[0]);
						}
						t331 = core::mem::transmute::<[u32; 16], R<1>>(t333);
					} else {
						t331 = i3131f3cc69fa35dd(l, lid0, live, x0b, x0i);
					}
					x27 = R([vbslq_u32(live[0], t331[0], x27[0])]);
					let t336: R<1>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let t338 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
						let t339 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
						let mut t340 = [0u32; 16];
						let mut t341 = t337;
						while t341 != 0 {
							let j = t341.trailing_zeros() as usize;
							t341 &= t341 - 1;
							let t342: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t343 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t342, t338[j] as i32, t339[j] != 0);
							t340[j] = if t343 { u32::MAX } else { 0 };
						}
						t336 = core::mem::transmute::<[u32; 16], R<1>>(t340);
					} else {
						t336 = i66fbb463a08bfaf3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x26, x27);
					}
					x28 = t336;
					let t344: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
					let t345: R<1>;
					let t346 = bits(&live);
					if t346.count_ones() <= 2 {
						let t347 = core::mem::transmute::<R<1>, [u32; 16]>(t344);
						let t348 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
						let mut t349 = [0u32; 16];
						let mut t350 = t346;
						while t350 != 0 {
							let j = t350.trailing_zeros() as usize;
							t350 &= t350 - 1;
							let t351: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t352 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t351, t347[j] as i32, t348[j] != 0);
							t349[j] = if t352 { u32::MAX } else { 0 };
						}
						t345 = core::mem::transmute::<[u32; 16], R<1>>(t349);
					} else {
						t345 = i66fbb463a08bfaf3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t344, x27);
					}
					x29 = t345;
					let t353: R<1> = R([vceqq_u32(x24[0], t12[0])]);
					let t354: R<1> = R([vandq_u32(live[0], t353[0])]);
					if any(&t354) {
						let t355: R<1> = R([vceqq_u32(x23[0], t12[0])]);
						let t356: R<1> = R([vmvnq_u32(x29[0])]);
						let t357: R<1> = R([vorrq_u32(t355[0], t356[0])]);
						let t358: R<1> = R([vandq_u32(t354[0], t357[0])]);
						{
							res = R([vbslq_u32(t358[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t358[0])]);
						}
						let t359: R<1> = R([vandq_u32(t354[0], live[0])]);
						if any(&t359) {
							let t360 = ix_on(t359, t0);
							let t361 = ld_u64(x0b as *const u8, t360, 144);
							let t362 = i808dbb2f1da53745(l, lid0, t359, t361, x23);
							let t363 = core::mem::transmute::<R<1>, [u32; 16]>(t359);
							for j in 0..16 { if t363[j] != 0 { core::ptr::copy(((t362.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x30.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x31 = i096bc9f7df4d6733(l, lid0, t359, x30.as_mut_ptr() as *const u8, 0u32);
							let mut t364 = t359;
							loop {
								let t365: R<1> = R([vcneq_u32(x31[0], t12[0])]);
								t364 = R([vandq_u32(t364[0], t365[0])]);
								if !any(&t364) { break; }
								let mut t366 = Z1;
								let t367 = ie68426ec2041e63e(l, lid0, t364, x0b, x0i, x1, x6, x23, x31, x8);
								let t368: R<1> = R([vmvnq_u32(t367[0])]);
								let t369: R<1> = R([vbicq_u32(t364[0], t368[0])]);
								let mut t370: R<1> = t368;
								if any(&t369) {
									let t371 = i3d1dd0198f7a176b(l, lid0, t369, x0b, x0i, x1, x6, x31, -1i32);
									let t372: R<1> = R([vmvnq_u32(t371[0])]);
									t370 = R([vbslq_u32(t369[0], t372[0], t370[0])]);
								}
								let t373: R<1> = R([vandq_u32(t364[0], t370[0])]);
								if any(&t373) {
									t366 = R([vorrq_u32(t366[0], t373[0])]);
								}
								let t374: R<1> = R([vbicq_u32(vandq_u32(t364[0], live[0]), t366[0])]);
								if any(&t374) {
									let t375: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
									let t376 = i3135116a3b739783(l, lid0, t374, x0b, x0i, x1, x6, x5, x31, t375, x23, x3, x4, x7);
									x7 = R([vbslq_u32(t374[0], t376[0], x7[0])]);
									let t377: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
									let t378: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t377[0])]);
									let t379: R<1> = R([vandq_u32(t374[0], t378[0])]);
									{
										res = R([vbslq_u32(t379[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], t379[0])]);
									}
								}
								let t380: R<1> = R([vandq_u32(t364[0], live[0])]);
								let t381 = i096bc9f7df4d6733(l, lid0, t380, x30.as_mut_ptr() as *const u8, 0u32);
								x31 = R([vbslq_u32(t380[0], t381[0], x31[0])]);
								t364 = R([vandq_u32(t364[0], live[0])]);
							}
							let t382: R<1> = R([vandq_u32(t359[0], live[0])]);
							if any(&t382) {
								res = R([vbslq_u32(t382[0], x7[0], res[0])]);
								live = R([vbicq_u32(live[0], t382[0])]);
							}
						}
					}
					if any(&live) {
						let t383 = ix_on(live, t0);
						let t384 = ld_u64(x0b as *const u8, t383, 144);
						let t385: R<2>;
						let t386 = bits(&live);
						if t386.count_ones() <= 2 {
							let t387 = core::mem::transmute::<R<2>, [u32; 32]>(t384);
							let mut t388 = [0u32; 32];
							let mut t389 = t386;
							while t389 != 0 {
								let j = t389.trailing_zeros() as usize;
								t389 &= t389 - 1;
								let t390 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t387[16 + j] as u64) << 32 | t387[j] as u64) as usize as *const u8);
								let t391: u64 = t390 as usize as u64;
								t388[j] = t391 as u32;
								t388[16 + j] = (t391 >> 32) as u32;
							}
							t385 = core::mem::transmute::<[u32; 32], R<2>>(t388);
						} else {
							t385 = i524ceb8a82eb5d04(l, lid0, live, t384);
						}
						x32 = t385;
						let t392 = addrs_w(x32, live);
						x33 = R([vbslq_u32(live[0], x25[0], x33[0])]);
						let mut t393 = Z1;
						let t394: R<1> = R([vandq_u32(live[0], x28[0])]);
						let t395: R<1> = R([vbicq_u32(live[0], x28[0])]);
						if any(&t394) {
							let t396 = ix_on(t394, t0);
							let t397 = ld_u64(x0b as *const u8, t396, 144);
							let t398: R<1>;
							let t399 = bits(&t394);
							if t399.count_ones() <= 2 {
								let t400 = core::mem::transmute::<R<2>, [u32; 32]>(t397);
								let t401 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
								let mut t402 = [0u32; 16];
								let mut t403 = t399;
								while t403 != 0 {
									let j = t403.trailing_zeros() as usize;
									t403 &= t403 - 1;
									let t404 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t400[16 + j] as u64) << 32 | t400[j] as u64) as usize as *const u8, t401[j]);
									t402[j] = vgetq_lane_u32::<0>(t404[0]);
								}
								t398 = core::mem::transmute::<[u32; 16], R<1>>(t402);
							} else {
								t398 = i1076c85d08a18ff8(l, lid0, t394, t397, x24);
							}
							t393 = R([vbslq_u32(t394[0], t398[0], t393[0])]);
						}
						{
							t393 = R([vbslq_u32(t395[0], x25[0], t393[0])]);
						}
						x34 = R([vbslq_u32(live[0], t393[0], x34[0])]);
						let mut t405 = live;
						loop {
							let t406: R<1> = R([vcltq_u32(x33[0], x34[0])]);
							t405 = R([vandq_u32(t405[0], t406[0])]);
							if !any(&t405) { break; }
							let mut t407 = Z1;
							i17ff651b8f259c45(l, lid0, t405, x32, 1u32);
							let t408 = ix_on(t405, t0);
							let t409 = ld_u64(x0b as *const u8, t408, 144);
							let t410 = ic8804ddb89aa1363(l, lid0, t405, t409, x24, x33);
							let t411: R<1> = R([vmvnq_u32(t410[0])]);
							let t412: R<1> = R([vbicq_u32(t405[0], t411[0])]);
							let mut t413: R<1> = t411;
							if any(&t412) {
								let t414 = ie68426ec2041e63e(l, lid0, t412, x0b, x0i, x1, x6, x24, x33, x8);
								let t415: R<1> = R([vmvnq_u32(t414[0])]);
								t413 = R([vbslq_u32(t412[0], t415[0], t413[0])]);
							}
							let t416: R<1> = R([vbicq_u32(t405[0], t413[0])]);
							let mut t417: R<1> = t413;
							if any(&t416) {
								let t418 = i3d1dd0198f7a176b(l, lid0, t416, x0b, x0i, x1, x6, x33, 1i32);
								let t419: R<1> = R([vmvnq_u32(t418[0])]);
								t417 = R([vbslq_u32(t416[0], t419[0], t417[0])]);
							}
							let t420: R<1> = R([vandq_u32(t405[0], t417[0])]);
							if any(&t420) {
								t407 = R([vorrq_u32(t407[0], t420[0])]);
							}
							let t421: R<1> = R([vbicq_u32(vandq_u32(t405[0], live[0]), t407[0])]);
							if any(&t421) {
								let t422 = i3135116a3b739783(l, lid0, t421, x0b, x0i, x1, x6, x5, x33, x26, x24, x3, x4, x7);
								x7 = R([vbslq_u32(t421[0], t422[0], x7[0])]);
								let t423: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
								let t424: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t423[0])]);
								let t425: R<1> = R([vandq_u32(t421[0], t424[0])]);
								{
									res = R([vbslq_u32(t425[0], x7[0], res[0])]);
									live = R([vbicq_u32(live[0], t425[0])]);
								}
							}
							let t426: R<1> = R([vandq_u32(t405[0], live[0])]);
							let t427 = x33;
							x33 = R([vsubq_u32(x33[0], t426[0])]);
							t405 = R([vandq_u32(t405[0], live[0])]);
						}
						if any(&live) {
							let t428: R<1> = R([vceqq_u32(x23[0], t12[0])]);
							let t429: R<1> = R([vmvnq_u32(x29[0])]);
							let t430: R<1> = R([vorrq_u32(t428[0], t429[0])]);
							let t431: R<1> = R([vandq_u32(live[0], t430[0])]);
							{
								res = R([vbslq_u32(t431[0], x7[0], res[0])]);
								live = R([vbicq_u32(live[0], t431[0])]);
							}
							if any(&live) {
								x35 = R([vbslq_u32(live[0], x24[0], x35[0])]);
								let mut t432 = live;
								loop {
									let t433: R<1> = R([vcneq_u32(x35[0], t12[0])]);
									let t434: R<1> = R([vcneq_u32(x35[0], x23[0])]);
									let t435: R<1> = R([vandq_u32(t433[0], t434[0])]);
									t432 = R([vandq_u32(t432[0], t435[0])]);
									if !any(&t432) { break; }
									let t436 = ix_on(t432, t0);
									let t437 = ld_u64(x0b as *const u8, t436, 144);
									let t438 = i134db8613b1ab0de(l, lid0, t432, t437, x35);
									let t439 = iota(0u32);
									let t440 = ix_on(t432, t439);
									let t441 = ld_u32((t438.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t440, 80);
									x35 = R([vbslq_u32(t432[0], t441[0], x35[0])]);
								}
								let t442: R<1> = R([vceqq_u32(x35[0], x23[0])]);
								let t443: R<1> = R([vandq_u32(live[0], t442[0])]);
								if any(&t443) {
									x35 = x24;
									let mut t444 = t443;
									loop {
										let t445: R<1> = R([vcneq_u32(x35[0], x23[0])]);
										t444 = R([vandq_u32(t444[0], t445[0])]);
										if !any(&t444) { break; }
										let mut t446 = Z1;
										let t447 = ix_on(t444, t0);
										let t448 = ld_u64(x0b as *const u8, t447, 144);
										let t449 = i134db8613b1ab0de(l, lid0, t444, t448, x35);
										x37 = 0u32;
										let t450: R<1>;
										let t451 = bits(&t444);
										if t451.count_ones() <= 2 {
											let mut t452 = [0u32; 16];
											let mut t453 = t451;
											while t453 != 0 {
												let j = t453.trailing_zeros() as usize;
												t453 &= t453 - 1;
												let t454: *const u8 = ((t449.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t455 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t454);
												t452[j] = t455;
											}
											t450 = core::mem::transmute::<[u32; 16], R<1>>(t452);
										} else {
											t450 = i042de1e4b481dca5(l, lid0, t444, t449.as_ptr() as *const u8, 0u32);
										}
										x38 = t450;
										let mut t456 = t444;
										loop {
											let t457 = splat(x37);
											let t458: R<1> = R([vcltq_u32(t457[0], x38[0])]);
											t456 = R([vandq_u32(t456[0], t458[0])]);
											if !any(&t456) { break; }
											let mut t459 = Z1;
											i17ff651b8f259c45(l, lid0, t456, x32, 1u32);
											let t460 = ix_on(t456, t0);
											let t461 = ld_u64(x0b as *const u8, t460, 144);
											let t462 = splat(x37);
											x39 = i1d14d360d03da49c(l, lid0, t456, t461, t449.as_ptr() as *const u8, 0u32, t462);
											let t463: R<1> = R([vceqq_u32(x39[0], t12[0])]);
											let t464: R<1> = R([vcgeq_u32(x39[0], x25[0])]);
											let t465: R<1> = R([vorrq_u32(t463[0], t464[0])]);
											let t466: R<1> = R([vbicq_u32(t456[0], t465[0])]);
											let mut t467: R<1> = t465;
											if any(&t466) {
												let t468 = ix_on(t466, t0);
												let t469 = ld_u64(x0b as *const u8, t468, 144);
												let t470 = iota(0u32);
												let t471 = ix_on(t466, t470);
												let t472 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t471, 80);
												let t473 = ic8804ddb89aa1363(l, lid0, t466, t469, t472, x39);
												let t474: R<1> = R([vmvnq_u32(t473[0])]);
												t467 = R([vbslq_u32(t466[0], t474[0], t467[0])]);
											}
											let t475: R<1> = R([vbicq_u32(t456[0], t467[0])]);
											let mut t476: R<1> = t467;
											if any(&t475) {
												let t477 = ie68426ec2041e63e(l, lid0, t475, x0b, x0i, x1, x6, x23, x39, x8);
												let t478: R<1> = R([vmvnq_u32(t477[0])]);
												t476 = R([vbslq_u32(t475[0], t478[0], t476[0])]);
											}
											let t479: R<1> = R([vbicq_u32(t456[0], t476[0])]);
											let mut t480: R<1> = t476;
											if any(&t479) {
												let t481 = i3d1dd0198f7a176b(l, lid0, t479, x0b, x0i, x1, x6, x39, -1i32);
												let t482: R<1> = R([vmvnq_u32(t481[0])]);
												t480 = R([vbslq_u32(t479[0], t482[0], t480[0])]);
											}
											let t483: R<1> = R([vandq_u32(t456[0], t480[0])]);
											if any(&t483) {
												t459 = R([vorrq_u32(t459[0], t483[0])]);
											}
											let t484: R<1> = R([vbicq_u32(vandq_u32(t456[0], live[0]), t459[0])]);
											if any(&t484) {
												let t485: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
												let t486 = i3135116a3b739783(l, lid0, t484, x0b, x0i, x1, x6, x5, x39, t485, x23, x3, x4, x7);
												x7 = R([vbslq_u32(t484[0], t486[0], x7[0])]);
												let t487: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
												let t488: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t487[0])]);
												let t489: R<1> = R([vandq_u32(t484[0], t488[0])]);
												{
													res = R([vbslq_u32(t489[0], x7[0], res[0])]);
													live = R([vbicq_u32(live[0], t489[0])]);
												}
											}
											let t490: R<1> = R([vandq_u32(t456[0], live[0])]);
											let t491 = x37;
											x37 = x37.wrapping_add(1u32);
											t456 = R([vandq_u32(t456[0], live[0])]);
										}
										let t492: R<1> = R([vbicq_u32(vandq_u32(t444[0], live[0]), t446[0])]);
										if any(&t492) {
											let t493 = iota(0u32);
											let t494 = ix_on(t492, t493);
											let t495 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t494, 80);
											x35 = R([vbslq_u32(t492[0], t495[0], x35[0])]);
										}
										let t496: R<1> = R([vandq_u32(t444[0], live[0])]);
										t444 = R([vandq_u32(t444[0], live[0])]);
									}
									let t497: R<1> = R([vandq_u32(t443[0], live[0])]);
									if any(&t497) {
										res = R([vbslq_u32(t497[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], t497[0])]);
									}
								}
								if any(&live) {
									x40 = 0u32;
									let mut t498 = live;
									loop {
										let t499 = splat(x40);
										let t500: R<1> = R([vcltq_u32(t499[0], x25[0])]);
										t498 = R([vandq_u32(t498[0], t500[0])]);
										if !any(&t498) { break; }
										let mut t501 = Z1;
										i17ff651b8f259c45(l, lid0, t498, x32, 1u32);
										let t502 = ix_on(t498, t0);
										let t503 = ld_u64(x0b as *const u8, t502, 144);
										let t504 = splat(x40);
										let t505 = ic8804ddb89aa1363(l, lid0, t498, t503, x23, t504);
										let t506: R<1> = R([vmvnq_u32(t505[0])]);
										let t507: R<1> = R([vbicq_u32(t498[0], t506[0])]);
										let mut t508: R<1> = t506;
										if any(&t507) {
											let t509 = ix_on(t507, t0);
											let t510 = ld_u64(x0b as *const u8, t509, 144);
											let t511 = splat(x40);
											let t512 = ic8804ddb89aa1363(l, lid0, t507, t510, x24, t511);
											t508 = R([vbslq_u32(t507[0], t512[0], t508[0])]);
										}
										let t513: R<1> = R([vbicq_u32(t498[0], t508[0])]);
										let mut t514: R<1> = t508;
										if any(&t513) {
											let t515 = splat(x40);
											let t516 = ie68426ec2041e63e(l, lid0, t513, x0b, x0i, x1, x6, x23, t515, x8);
											let t517: R<1> = R([vmvnq_u32(t516[0])]);
											t514 = R([vbslq_u32(t513[0], t517[0], t514[0])]);
										}
										let t518: R<1> = R([vbicq_u32(t498[0], t514[0])]);
										let mut t519: R<1> = t514;
										if any(&t518) {
											let t520 = splat(x40);
											let t521 = i3d1dd0198f7a176b(l, lid0, t518, x0b, x0i, x1, x6, t520, -1i32);
											let t522: R<1> = R([vmvnq_u32(t521[0])]);
											t519 = R([vbslq_u32(t518[0], t522[0], t519[0])]);
										}
										let t523: R<1> = R([vandq_u32(t498[0], t519[0])]);
										if any(&t523) {
											t501 = R([vorrq_u32(t501[0], t523[0])]);
										}
										let t524: R<1> = R([vbicq_u32(vandq_u32(t498[0], live[0]), t501[0])]);
										if any(&t524) {
											let t525: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
											let t526 = splat(x40);
											let t527 = i3135116a3b739783(l, lid0, t524, x0b, x0i, x1, x6, x5, t526, t525, x23, x3, x4, x7);
											x7 = R([vbslq_u32(t524[0], t527[0], x7[0])]);
											let t528: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
											let t529: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t528[0])]);
											let t530: R<1> = R([vandq_u32(t524[0], t529[0])]);
											{
												res = R([vbslq_u32(t530[0], x7[0], res[0])]);
												live = R([vbicq_u32(live[0], t530[0])]);
											}
										}
										let t531: R<1> = R([vandq_u32(t498[0], live[0])]);
										let t532 = x40;
										x40 = x40.wrapping_add(1u32);
										t498 = R([vandq_u32(t498[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x7[0], res[0])]);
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

/// `col_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b87902b078cd66c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(12u32);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `atoms_set`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bb0d06247a0251e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `wv_rbound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bc1e96d722e7c09(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10 = [[0u8; 208]; 16];
	let mut x18 = [[0u8; 208]; 16];
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 144);
	x3 = i4e7f85ed6c92bde8(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(x2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = Z1;
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13: R<1> = R([vceqq_u32(x3[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 144);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t21 = [0u32; 16];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t24 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				t17 = i9de3ebb6eb66c3a8(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25: R<1> = R([vcneq_u32(x4[0], t8[0])]);
			let t26: R<1> = R([vandq_u32(t14[0], t25[0])]);
			if any(&t26) {
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t30 = [0u32; 16];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
				} else {
					t27 = i6690f53b58199138(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t37 = [0u32; 16];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t40 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t34 = id5eba206e02f9d0a(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41: R<1> = R([vcltq_u32(x5[0], x6[0])]);
				let mut t42 = Z1;
				let t43: R<1> = R([vandq_u32(t26[0], t41[0])]);
				let t44: R<1> = R([vbicq_u32(t26[0], t41[0])]);
				{
					let t45: R<1> = R([vsubq_u32(x6[0], x5[0])]);
					t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
				}
				{
					let t46 = Z1;
					t42 = R([vbslq_u32(t44[0], t46[0], t42[0])]);
				}
				res = R([vbslq_u32(t26[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
			let t47: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t47) {
				let t48: R<1>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 16];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t53 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t48 = i880963914f6e299e(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54: R<1> = R([vmvnq_u32(t48[0])]);
				let t55: R<1> = R([vandq_u32(t47[0], t54[0])]);
				{
					let t56 = Z1;
					res = R([vbslq_u32(t55[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
		}
		let t57: R<1> = R([vbicq_u32(live[0], t13[0])]);
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 144);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 144);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 144);
			let t64: R<1>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t63);
				let mut t68 = [0u32; 16];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
				let mut t79 = [0u32; 16];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 16], R<1>>(t79);
			} else {
				t74 = ifb2ef948ef033061(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 144);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 32]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t88 = [0u32; 16];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t91 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 16], R<1>>(t88);
			} else {
				t84 = ia3586671335efce3(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = ife0538719efdb224(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
			}
			{
				let t97 = Z1;
				t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
			}
			x9 = t93;
			let t98: R<1> = R([vceqq_u32(x7[0], t8[0])]);
			let t99: R<1> = R([vandq_u32(t57[0], t98[0])]);
			{
				res = R([vbslq_u32(t99[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t99[0])]);
			}
			let t100: R<1> = R([vandq_u32(t57[0], live[0])]);
			if any(&t100) {
				let t101 = splat(4u32);
				let t102: R<1> = R([vceqq_u32(x3[0], t101[0])]);
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 144);
					let t107: R<1>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t111 = [0u32; 16];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[16 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 16], R<1>>(t111);
					} else {
						t107 = i5fc9e3d704c246fd(l, lid0, t103, t106, x2, 2u32);
					}
					let t114: R<1> = R([vceqq_u32(t107[0], t8[0])]);
					t104 = R([vbslq_u32(t103[0], t114[0], t104[0])]);
				}
				let t115: R<1> = R([vandq_u32(t100[0], t104[0])]);
				{
					let t116 = Z1;
					res = R([vbslq_u32(t115[0], t116[0], res[0])]);
					live = R([vbicq_u32(live[0], t115[0])]);
				}
				let t117: R<1> = R([vandq_u32(t100[0], live[0])]);
				if any(&t117) {
					let t118 = if829be9cf6d7dfcf(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = core::mem::transmute::<R<1>, [u32; 16]>(t117);
					for j in 0..16 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					ibdf9d93a3169f833(l, lid0, t117, x0b, x0i, x10.as_mut_ptr() as *const u8, 0u32, x1, x2, x8);
					let t120 = ide6a7350b5999875(l, lid0, t117, x10.as_mut_ptr() as *const u8, 0u32);
					let t121: R<1> = R([vaddq_u32(t120[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t121[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t122 = ix_on(live, t0);
			let t123 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t122, 144);
			let t124: R<1>;
			let t125 = bits(&live);
			if t125.count_ones() <= 2 {
				let t126 = core::mem::transmute::<R<2>, [u32; 32]>(t123);
				let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t128 = [0u32; 16];
				let mut t129 = t125;
				while t129 != 0 {
					let j = t129.trailing_zeros() as usize;
					t129 &= t129 - 1;
					let t130 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t126[16 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], 2u32);
					t128[j] = t130;
				}
				t124 = core::mem::transmute::<[u32; 16], R<1>>(t128);
			} else {
				t124 = i5fc9e3d704c246fd(l, lid0, live, t123, x2, 2u32);
			}
			x11 = t124;
			let t131 = ix_on(live, t0);
			let t132 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t131, 144);
			let t133: R<1>;
			let t134 = bits(&live);
			if t134.count_ones() <= 2 {
				let t135 = core::mem::transmute::<R<2>, [u32; 32]>(t132);
				let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t137 = [0u32; 16];
				let mut t138 = t134;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t135[16 + j] as u64) << 32 | t135[j] as u64) as usize as *const u8, t136[j], 3u32);
					t137[j] = t139;
				}
				t133 = core::mem::transmute::<[u32; 16], R<1>>(t137);
			} else {
				t133 = i5fc9e3d704c246fd(l, lid0, live, t132, x2, 3u32);
			}
			x12 = t133;
			let t140 = ix_on(live, t0);
			let t141 = ld_u64(x0b as *const u8, t140, 144);
			let t142: R<1>;
			let t143 = bits(&live);
			if t143.count_ones() <= 2 {
				let t144 = core::mem::transmute::<R<2>, [u32; 32]>(t141);
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t146 = [0u32; 16];
				let mut t147 = t143;
				while t147 != 0 {
					let j = t147.trailing_zeros() as usize;
					t147 &= t147 - 1;
					let t148 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t144[16 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j]);
					t146[j] = vgetq_lane_u32::<0>(t148[0]);
				}
				t142 = core::mem::transmute::<[u32; 16], R<1>>(t146);
			} else {
				t142 = i1076c85d08a18ff8(l, lid0, live, t141, x11);
			}
			x13 = t142;
			let t149 = ix_on(live, t0);
			let t150 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t149, 144);
			let t151: R<1>;
			let t152 = bits(&live);
			if t152.count_ones() <= 2 {
				let t153 = core::mem::transmute::<R<2>, [u32; 32]>(t150);
				let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t155 = [0u32; 16];
				let mut t156 = t152;
				while t156 != 0 {
					let j = t156.trailing_zeros() as usize;
					t156 &= t156 - 1;
					let t157 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t153[16 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
					t155[j] = if t157 { u32::MAX } else { 0 };
				}
				t151 = core::mem::transmute::<[u32; 16], R<1>>(t155);
			} else {
				t151 = i9b718872bf565273(l, lid0, live, t150, x1);
			}
			let mut t158 = Z1;
			let t159: R<1> = R([vandq_u32(live[0], t151[0])]);
			let t160: R<1> = R([vbicq_u32(live[0], t151[0])]);
			{
				let t161 = splat((-1i32) as u32);
				t158 = R([vbslq_u32(t159[0], t161[0], t158[0])]);
			}
			{
				let t162 = splat(1i32 as u32);
				t158 = R([vbslq_u32(t160[0], t162[0], t158[0])]);
			}
			x14 = t158;
			let t163: R<1>;
			let t164 = bits(&live);
			if t164.count_ones() <= 2 {
				let mut t165 = [0u32; 16];
				let mut t166 = t164;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = ia9bb32a5b1fddf7b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)));
					t165[j] = vgetq_lane_u32::<0>(t167[0]);
				}
				t163 = core::mem::transmute::<[u32; 16], R<1>>(t165);
			} else {
				t163 = i3131f3cc69fa35dd(l, lid0, live, x0b, x0i);
			}
			x15 = t163;
			let t168: R<1>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
				let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t172 = [0u32; 16];
				let mut t173 = t169;
				while t173 != 0 {
					let j = t173.trailing_zeros() as usize;
					t173 &= t173 - 1;
					let t174: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t175 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t174, t170[j] as i32, t171[j] != 0);
					t172[j] = if t175 { u32::MAX } else { 0 };
				}
				t168 = core::mem::transmute::<[u32; 16], R<1>>(t172);
			} else {
				t168 = i66fbb463a08bfaf3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t168;
			let t176: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t177: R<1>;
			let t178 = bits(&live);
			if t178.count_ones() <= 2 {
				let t179 = core::mem::transmute::<R<1>, [u32; 16]>(t176);
				let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t181 = [0u32; 16];
				let mut t182 = t178;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t184 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t183, t179[j] as i32, t180[j] != 0);
					t181[j] = if t184 { u32::MAX } else { 0 };
				}
				t177 = core::mem::transmute::<[u32; 16], R<1>>(t181);
			} else {
				t177 = i66fbb463a08bfaf3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t176, x15);
			}
			x17 = t177;
			let t185: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t186: R<1> = R([vandq_u32(live[0], t185[0])]);
			if any(&t186) {
				let t187: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t188: R<1> = R([vmvnq_u32(x17[0])]);
				let t189: R<1> = R([vorrq_u32(t187[0], t188[0])]);
				let t190: R<1> = R([vandq_u32(t186[0], t189[0])]);
				{
					let t191 = Z1;
					res = R([vbslq_u32(t190[0], t191[0], res[0])]);
					live = R([vbicq_u32(live[0], t190[0])]);
				}
				let t192: R<1> = R([vandq_u32(t186[0], live[0])]);
				if any(&t192) {
					let t193 = ix_on(t192, t0);
					let t194 = ld_u64(x0b as *const u8, t193, 144);
					let t195 = i808dbb2f1da53745(l, lid0, t192, t194, x11);
					let t196 = core::mem::transmute::<R<1>, [u32; 16]>(t192);
					for j in 0..16 { if t196[j] != 0 { core::ptr::copy(((t195.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					let t197 = ide6a7350b5999875(l, lid0, t192, x18.as_mut_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t192[0], t197[0], res[0])]);
					live = R([vbicq_u32(live[0], t192[0])]);
				}
			}
			if any(&live) {
				let mut t198 = Z1;
				let t199: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t200: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t199) {
					let t201 = ix_on(t199, t0);
					let t202 = ld_u64(x0b as *const u8, t201, 144);
					let t203: R<1>;
					let t204 = bits(&t199);
					if t204.count_ones() <= 2 {
						let t205 = core::mem::transmute::<R<2>, [u32; 32]>(t202);
						let t206 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t207 = [0u32; 16];
						let mut t208 = t204;
						while t208 != 0 {
							let j = t208.trailing_zeros() as usize;
							t208 &= t208 - 1;
							let t209 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t205[16 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
							t207[j] = vgetq_lane_u32::<0>(t209[0]);
						}
						t203 = core::mem::transmute::<[u32; 16], R<1>>(t207);
					} else {
						t203 = i1076c85d08a18ff8(l, lid0, t199, t202, x12);
					}
					let t210: R<1> = R([vsubq_u32(t203[0], x13[0])]);
					t198 = R([vbslq_u32(t199[0], t210[0], t198[0])]);
				}
				{
					let t211 = Z1;
					t198 = R([vbslq_u32(t200[0], t211[0], t198[0])]);
				}
				x19 = t198;
				let t212: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t213: R<1> = R([vmvnq_u32(x17[0])]);
				let t214: R<1> = R([vorrq_u32(t212[0], t213[0])]);
				let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
				{
					res = R([vbslq_u32(t215[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t215[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t216 = live;
					loop {
						let t217: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t218: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t219: R<1> = R([vandq_u32(t217[0], t218[0])]);
						t216 = R([vandq_u32(t216[0], t219[0])]);
						if !any(&t216) { break; }
						let t220 = ix_on(t216, t0);
						let t221 = ld_u64(x0b as *const u8, t220, 144);
						let t222 = i134db8613b1ab0de(l, lid0, t216, t221, x20);
						let t223 = iota(0u32);
						let t224 = ix_on(t216, t223);
						let t225 = ld_u32((t222.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t224, 80);
						x20 = R([vbslq_u32(t216[0], t225[0], x20[0])]);
					}
					let t226: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t227: R<1> = R([vandq_u32(live[0], t226[0])]);
					{
						let t228: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t227[0], t228[0], res[0])]);
						live = R([vbicq_u32(live[0], t227[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t229 = live;
						loop {
							let t230: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t229 = R([vandq_u32(t229[0], t230[0])]);
							if !any(&t229) { break; }
							let t231 = ix_on(t229, t0);
							let t232 = ld_u64(x0b as *const u8, t231, 144);
							let t233 = i134db8613b1ab0de(l, lid0, t229, t232, x20);
							let t234: R<1>;
							let t235 = bits(&t229);
							if t235.count_ones() <= 2 {
								let mut t236 = [0u32; 16];
								let mut t237 = t235;
								while t237 != 0 {
									let j = t237.trailing_zeros() as usize;
									t237 &= t237 - 1;
									let t238: *const u8 = ((t233.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t239 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t238);
									t236[j] = t239;
								}
								t234 = core::mem::transmute::<[u32; 16], R<1>>(t236);
							} else {
								t234 = i042de1e4b481dca5(l, lid0, t229, t233.as_ptr() as *const u8, 0u32);
							}
							let t240: R<1> = R([vaddq_u32(x19[0], t234[0])]);
							x19 = R([vbslq_u32(t229[0], t240[0], x19[0])]);
							let t241 = iota(0u32);
							let t242 = ix_on(t229, t241);
							x20 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t242, 80);
							let t243: R<1> = R([vandq_u32(t229[0], live[0])]);
						}
						res = R([vbslq_u32(live[0], x19[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `clif_rows_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bdd66583a7949f5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8, mut x9] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x4[0], t1[0])]);
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x6);
	x8 = i4d811ae6bb673851(l, lid0, live, t4, x4, t5);
	x9 = icfaa2b786918e018(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `fx_checked_here`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c1ecd132e112e78(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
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
	if ((a1) == (5u32)) {
		res = x2 == 8u32;
		return res;
	}
	res = x2 == 0u32;
	return res;
}

/// `wv_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c26bb9a131a7cc4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = iee1d838fefbc5380(l, lid0, live, x0, x1);
	x4 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x3.wrapping_add(48u32);
	x6 = 0u32;
	loop {
		let mut t0: bool = x6 < x2;
		if t0 {
			t0 = x6 < x4;
		}
		if !t0 { break; }
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `consolidate_passes_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c657faeab41b8e6(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

/// `part_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c86c6ff5c793c7f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> [[u8; 24]; 16] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z1; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = t2 + cat_w(t8, Z1);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15: R<1> = R([vaddq_u32(x1[0], t14[0])]);
	let t16: R<1> = R([vmulq_u32(t5[0], t15[0])]);
	let t17: R<1> = R([vaddq_u32(t13[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = t11 + cat_w(t18, Z1);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24: R<1> = R([vmulq_u32(t5[0], x2_0[0])]);
	let t25: R<1> = R([vaddq_u32(t23[0], t24[0])]);
	let t26: R<1> = R([t25[0]]);
	let t27 = t21 + cat_w(t26, Z1);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32: R<1> = R([vmulq_u32(t5[0], x2_4[0])]);
	let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
	let t34: R<1> = R([t33[0]]);
	let t35 = t29 + cat_w(t34, Z1);
	let t36 = lda_u32(t35, live);
	x2_12 = R([vsubq_u32(t36[0], x2_8[0])]);
	let t37: R<1> = R([vsubq_u32(x2_4[0], x2_0[0])]);
	x2_16 = R([vsubq_u32(t37[0], x2_12[0])]);
	x2_20 = R([vsubq_u32(x2_0[0], x2_8[0])]);
	let mut t38 = [[0u8; 24]; 16];
	let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x2_0);
	let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x2_4);
	let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x2_16);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x2_20);
	for j in 0..16 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..16 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `fr_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8e98bfafafbb28(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd760f636978dbc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	res = lda_u32(t0, live);
	return res;
}

/// `span_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd9c82ced3f1e84(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_sg_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cee8e04eda75782(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i4ce11e8ecc33cbf9(l, lid0, live, x0);
	return res;
}

/// `delta_r64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d83eb77cf3ec40b(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	return res;
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6da425032787ca5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i51f172e069326144(l, lid0, live, x1, x0);
	let t1 = i39424e0107048d74(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `own_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6db13415e22d0687(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 312);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 312);
		let t15: R<1>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(t12);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iae1f517d99912b43(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t15 = i3f17f166ad8bc938(l, lid0, t6, t12, t14);
		}
		t4 = R([vbslq_u32(t6[0], t15[0], t4[0])]);
	}
	res = t4;
	return res;
}


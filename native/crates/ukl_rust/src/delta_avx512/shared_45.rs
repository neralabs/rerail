//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ce9d5c0b08a4d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `consolidate_xpasses_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2f9603e21f5946c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `k0_relation`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie30c300b43e9f1e9(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 33], x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i40eca26114cbaf7f(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t3[0], x1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t4 = splat(3u32);
			res = R([vbslq_u32(t3[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
			t3 = R([vandq_u32(t3[0], live[0])]);
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = R([vandq_u32(t3[0], t5[0])]);
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = iccf17c9bdb4e6df7(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t6[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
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

/// `wv_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3311545432d75b0(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 0u32);
	x6 = ie47cbbb2a3fe10e8(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t0);
	let t1 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 1u32);
	x7 = ie47cbbb2a3fe10e8(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t1);
	x8 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x0, x5);
	if ((x8) == (0u32)) {
		res = eq64(x6, x7);
		return res;
	}
	if ((x8) == (1u32)) {
		res = ne64(x6, x7);
		return res;
	}
	if ((x8) == (2u32)) {
		res = lt64s(x6, x7);
		return res;
	}
	if ((x8) == (3u32)) {
		res = ge64s(x7, x6);
		return res;
	}
	if ((x8) == (4u32)) {
		res = lt64s(x7, x6);
		return res;
	}
	res = ge64s(x6, x7);
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie34710de0f76126b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = id11e8c81a2e6e6b9(l, lid0, t5, x0b, x0i, x1, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = idbd867a245bca7d3(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `order_fences_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie36bf6286a20b857(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8d88ab761830e461(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8d88ab761830e461(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3ca8e513f38f25e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 80]; 16] {
	let mut x2 = [[0u8; 80]; 16];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 80));
	let t3 = i90a502af94061c4f(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words1(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 80));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words1(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 80));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 48);
	let t11 = i9f1df5d194b99a0f(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words1(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 80));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 48);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vshrq_n_u32::<31>(t20[0])]);
	let t22 = words1(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 80));
	let t23 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 48); } }
	for j in 0..16 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `probe_built`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3cc1f49ad7e4e5f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>, x4: &mut R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4: R<2>;
		let t5 = bits(&t3);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t9 = [0u32; 32];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = id2125bb75ce53e17(l, lid0, splat(u32::MAX), x0, t6[j], (t7[16 + j] as u64) << 32 | t7[j] as u64, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[16 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			t4 = i51e18dc31a715d4e(l, lid0, t3, x0, x1, x2, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x5 = t0;
		x6 = x1;
		let mut t12 = live;
		loop {
			let t13 = splat(4294967295u32);
			let t14: R<1> = R([vcneq_u32(x6[0], t13[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = splat64(x0 as usize as u64);
			let t16 = i134db8613b1ab0de(l, lid0, t12, t15, x6);
			let t17 = x5 + splat64(1u64);
			x5 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], x5[r])));
			let t18: R<1>;
			let t19 = bits(&t12);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t22 = [0u32; 16];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t25 = ib057a6b042aa3e15(l, lid0, splat(u32::MAX), t24, (t20[16 + j] as u64) << 32 | t20[j] as u64, t21[j]);
					t22[j] = if t25 { u32::MAX } else { 0 };
				}
				t18 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				t18 = i7c4a209fa4d65fa7(l, lid0, t12, t16.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t26: R<1> = R([vmvnq_u32(t18[0])]);
			let t27: R<1> = R([vandq_u32(t12[0], t26[0])]);
			if any(&t27) {
				let t28 = iota(0u32);
				let t29 = ix_on(t27, t28);
				let t30 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t29, 80);
				let t31 = ix_on(t27, t28);
				let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t31, 80);
				let t33: R<1> = R([vsubq_u32(t30[0], t32[0])]);
				let t34: R<1> = R([t33[0]]);
				let t35 = (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] + cat_w(t34, Z1);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t27[0], t35[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
			}
			let t36 = iota(0u32);
			let t37 = ix_on(t12, t36);
			x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t37, 80);
			let t38: R<1> = R([vandq_u32(t12[0], live[0])]);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], x5[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_atomic_register`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3d0a506c9f3ffaf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z1);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6: R<1> = R([vandq_u32(x1[0], t5[0])]);
	let t7 = splat(8u32);
	x4 = R([vmulq_u32(t7[0], t6[0])]);
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = R([vandq_u32(t8[0], t9[0])]);
		if !any(&t8) { break; }
		let t10: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31)))))]);
		let t11 = splat(255u32);
		let t12: R<1> = R([vandq_u32(t10[0], t11[0])]);
		let t13: R<1> = R([vcgeq_u32(t12[0], x2[0])]);
		let t14: R<1> = R([vandq_u32(t8[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t15: R<1> = R([vandq_u32(t8[0], live[0])]);
		if any(&t15) {
			let t16: R<1> = R([vshlq_u32(t11[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t17: R<1> = R([vmvnq_u32(t16[0])]);
			let t18: R<1> = R([vandq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vshlq_u32(x2[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t20: R<1> = R([vorrq_u32(t18[0], t19[0])]);
			x6 = i7de927e637aaac8c(l, lid0, t15, x3, x5, t20);
			let t21: R<1> = R([vceqq_u32(x6[0], x5[0])]);
			let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t23: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
		t8 = R([vandq_u32(t8[0], live[0])]);
	}
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f59bb709e17b41(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	res = lda_u32(t1, live);
	return res;
}

/// `delta_r64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4051d8ded6a0e11(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(63u64);
	let t1 = splat(64u32);
	let (mut t2xl, mut t2xh, mut t2yl, mut t2yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	vst1q_u32(t2xl.as_mut_ptr().add(0), t0[0]); vst1q_u32(t2xh.as_mut_ptr().add(0), t0[1]); vst1q_u32(t2yl.as_mut_ptr().add(0), t1[0]); vst1q_u32(t2yh.as_mut_ptr().add(0), Z);
	for j in 0..16 { let q = (((t2xh[j] as u64) << 32 | t2xl[j] as u64) as u64).checked_div(((t2yh[j] as u64) << 32 | t2yl[j] as u64) as u64).unwrap_or(0) as u64; t2xl[j] = q as u32; t2xh[j] = (q >> 32) as u32; }
	let t3: R<1> = R([vld1q_u32(t2xl.as_ptr().add(0))]);
	let t4: R<1> = R([vld1q_u32(t2xh.as_ptr().add(0))]);
	let t5 = cat_w(t3, t4);
	res = t5 * splat64(64u64);
	return res;
}

/// `consolidate_rowsout_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie426bfd6ccf77f53(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			id832c7abfa2b64c3(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i9cdeaafaa7465984(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i99f166f8ee1450ae(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			i1335a02def11dddb(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = i74984a7de449e320(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i385733f61a2e9b05(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i99f166f8ee1450ae(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i791a63b696bb1918(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `consolidate_passes_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4271d779e47ac9e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ia4a1ab86f8177c7b(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `ch_pattern_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie46e91091797adb7(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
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

/// `wv_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie47cbbb2a3fe10e8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (((x0.wrapping_add(((x5) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
		t0 = iefa205f55347dfa4(l, lid0, live, x0, x1, x2, x3, x4, (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t1 = idc02e0ed499a2234(l, lid0, live, x0, x5);
		t0 = splat64(t1 as u64);
	}
	res = t0;
	return res;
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

/// `sk_rho`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4bbd2ef4cb219d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z1;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut x1_j: u64 = (t4[16 + j] as u64) << 32 | t4[j] as u64;
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				t7[16 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs2(t7);
				let mut t8 = words1(x2);
				t8[j] = x2_j as u32;
				x2 = regs1(t8);
			}
			break;
		}
		let t9 = x1 & splat64(9223372036854775808u64);
		let t10 = eq64(t9, splat64(0u64));
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = R([vsubq_u32(x2[0], t1[0])]);
	}
	let t12 = splat(1u32);
	res = R([vaddq_u32(x2[0], t12[0])]);
	return res;
}

/// `plan_order_patterns_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4cef95ee2a72f4c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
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
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: bool = false;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u64 = 0;
	let mut x34: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (x11.wrapping_add(484usize) as *const u32).read_unaligned();
		x15 = (x11.wrapping_add(480usize) as *const u32).read_unaligned();
		x16 = 0u32;
		loop {
			if !(x16 < x15) { break; }
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t11 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		let t12 = i751499a83db67082(l, lid0, live, x11, (x11.wrapping_add(448usize) as *const u32).read_unaligned());
		(x11.wrapping_add(476usize) as *mut u32).write_unaligned(t12);
		x17 = (x11.wrapping_add(496usize) as *const u32).read_unaligned();
		x18 = 0u32;
		x19 = (x11.wrapping_add(452usize) as *const u32).read_unaligned();
		't13: loop {
			if !(x18 < x19) { break; }
			't14: {
				if (((x12.wrapping_add(((((336u32).wrapping_add((1704u32).wrapping_mul(x18))).wrapping_add(16u32)) as u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					break 't14;
				}
				x20 = (x11.wrapping_add(((x11.wrapping_add(((x11.wrapping_add(488usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x20) > (x17)) {
					x17 = x20;
				}
			}
			let t15 = x18;
			x18 = x18.wrapping_add(1u32);
		}
		(x11.wrapping_add(496usize) as *mut u32).write_unaligned(x17);
		x21 = 336u32.wrapping_add(1704u32.wrapping_mul((x11.wrapping_add(452usize) as *const u32).read_unaligned())).wrapping_add(4u32.wrapping_mul((x11.wrapping_add(452usize) as *const u32).read_unaligned()));
		x22 = 0u32;
		x23 = 0u32;
		x24 = (x13.wrapping_add(320usize) as *const u32).read_unaligned();
		't16: loop {
			if !(x23 < x24) { break; }
			't17: {
				x25 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
				x26 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(3u32))) as u64) as usize) as *const u32).read_unaligned();
				x27 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				let t18: u32;
				if ((x26) != (4294967295u32)) {
					t18 = x26;
				} else {
					t18 = x27;
				}
				x28 = t18;
				let mut t19: bool = x25 == 0u32;
				if !t19 {
					t19 = x28 == 4294967295u32;
				}
				if t19 {
					break 't17;
				}
				x29 = 0i32 != 0;
				x30 = 0u32;
				't20: loop {
					let mut t21: bool = x30 < x15;
					if t21 {
						t21 = !x29;
					}
					if !t21 { break; }
					't22: {
						if (((x11.wrapping_add((((x14).wrapping_add((8u32).wrapping_mul(x30))) as u64) as usize) as *const u32).read_unaligned()) != (x25)) {
							break 't22;
						}
						x31 = (x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x30)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(16u32 as u32);
						x32 = 0u32;
						x33 = 0u64;
						x34 = 0u32;
						loop {
							if !(x34 < 16u32) { break; }
							if (((((x31).wrapping_shr((x34) as u32)) & (1u32))) != (0u32)) {
								x33 = x33 | (x34 as u64).wrapping_shl((4u32.wrapping_mul(x32) as u64) as u32);
								let t23 = x32;
								x32 = x32.wrapping_add(1u32);
							}
							let t24 = x34;
							x34 = x34.wrapping_add(1u32);
						}
						let t25 = i9b383bed230ac782(l, lid0, live, arg0, x28, x33, x32);
						x29 = !t25;
					}
					let t26 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				if x29 {
					(x12.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned(x25);
					let t27 = x22;
					x22 = x22.wrapping_add(1u32);
				}
			}
			let t28 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		(x12.wrapping_add(324usize) as *mut u32).write_unaligned(x22);
	}
}

/// `docs_of_docs_of_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4dbce33877fc163(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<1>; 3] = [Z1; 3];
	let mut x26: [R<1>; 3] = [Z1; 3];
	let mut x27: [R<1>; 3] = [Z1; 3];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x32, mut x30_0, mut x30_4] = [Z1; 6];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z1;
	x19 = t15;
	x20 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	x21 = 4294967295u32;
	x22 = 0u32;
	x23 = 0u32;
	loop {
		if !(x23 < x20) { break; }
		x24 = x9.wrapping_add(x23);
		let t16 = iota(x24);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		let mut t19: R<1> = t18;
		if any(&t18) {
			let t20: R<1>;
			let t21 = bits(&t18);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 16];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32));
					t22[j] = t24 as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				let t25 = splat64(x16 as usize as u64);
				t20 = i1c16358baa90b734(l, lid0, t18, t25, t16);
			}
			let t26 = splat(0i32 as u32);
			let t27: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t20[0]), vreinterpretq_s32_u32(t26[0]))]);
			t19 = R([vbslq_u32(t18[0], t27[0], t19[0])]);
		}
		x28 = t19;
		x29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x28) {
			let t28 = if1666d1214a624e3(l, lid0, x28, arg0, x18, x16, t16, x15_12, &mut x25);
			x29 = R([vbslq_u32(x28[0], t28[0], x29[0])]);
			let t29 = if1666d1214a624e3(l, lid0, x28, arg0, x18, x16, t16, x15_16, &mut x26);
			let t30: R<1> = R([vandq_u32(t29[0], x29[0])]);
			x29 = R([vbslq_u32(x28[0], t30[0], x29[0])]);
			let t31 = if1666d1214a624e3(l, lid0, x28, arg0, x18, x16, t16, x15_20, &mut x27);
			let t32: R<1> = R([vandq_u32(t31[0], x29[0])]);
			x29 = R([vbslq_u32(x28[0], t32[0], x29[0])]);
		}
		let mut t33 = Z1;
		let t34: R<1> = R([vmvnq_u32(x29[0])]);
		{
			let t35 = splat(1u32);
			t33 = R([vbslq_u32(x29[0], t35[0], t33[0])]);
		}
		{
			t33 = R([vbslq_u32(t34[0], t15[0], t33[0])]);
		}
		let t36 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t33, x9, x10, arg8);
		let t37 = iota(0u32);
		x30_0 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 8);
		x30_4 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(4) as *const u8, t37, 8);
		let t38: R<1> = R([vmvnq_u32(x29[0])]);
		let t39: R<1> = R([vandq_u32(x28[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vmvnq_u32(t39[0])]);
		{
			t40 = R([vbslq_u32(t39[0], t16[0], t40[0])]);
		}
		{
			let t42 = splat(4294967295u32);
			t40 = R([vbslq_u32(t41[0], t42[0], t40[0])]);
		}
		x31 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		let t43: u32;
		if ((x31) < (x21)) {
			t43 = x31;
		} else {
			t43 = x21;
		}
		x21 = t43;
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(x29[0])]);
		{
			let t46: R<1> = R([vshlq_u32(x27[2][0], vdupq_n_s32(-3))]);
			t44 = R([vbslq_u32(x29[0], t46[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		let t47 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t44, x9, x10, arg8);
		x22 = x22.wrapping_add(t47);
		{
			x32 = R([vaddq_u32(x19[0], x30_0[0])]);
			let t48: R<2>;
			let t49 = bits(&x29);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 32];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32), x15_8);
					let t53: u64 = t52 as u64;
					t50[j] = t53 as u32;
					t50[16 + j] = (t53 >> 32) as u32;
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t50);
			} else {
				let t54 = splat64(x16 as usize as u64);
				let t55 = splat(x15_8);
				t48 = ida10d64194e4ab8c(l, lid0, x29, t54, t16, t55);
			}
			let t56 = splat(8u32);
			let t57: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t58: R<1> = R([vaddq_u32(t57[0], t15[0])]);
			let t59: R<1> = R([vmulq_u32(t56[0], t58[0])]);
			let t60 = splat(352u32);
			let t61: R<1> = R([vaddq_u32(t60[0], t59[0])]);
			let t62 = words1(t61);
			stj_u64(x29, t48, |j| (x17 as *mut u8).add(t62[j] as usize * 1));
			let t63: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t64 = splat(1u32);
			let t65: R<1> = R([vaddq_u32(t63[0], t64[0])]);
			let t66: R<1> = R([vmulq_u32(t56[0], t65[0])]);
			let t67: R<1> = R([vaddq_u32(t60[0], t66[0])]);
			let t68: R<1> = R([x25[0][0]]);
			let t69 = cat_w(t68, Z1);
			let t70 = words1(t67);
			stj_u64(x29, t69, |j| (x17 as *mut u8).add(t70[j] as usize * 1));
			let t71: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t72 = splat(2u32);
			let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
			let t74: R<1> = R([vmulq_u32(t56[0], t73[0])]);
			let t75: R<1> = R([vaddq_u32(t60[0], t74[0])]);
			let t76: R<1> = R([x26[0][0]]);
			let t77 = cat_w(t76, Z1);
			let t78 = words1(t75);
			stj_u64(x29, t77, |j| (x17 as *mut u8).add(t78[j] as usize * 1));
			let t79: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t80 = splat(3u32);
			let t81: R<1> = R([vaddq_u32(t79[0], t80[0])]);
			let t82: R<1> = R([vmulq_u32(t56[0], t81[0])]);
			let t83: R<1> = R([vaddq_u32(t60[0], t82[0])]);
			let t84: R<1> = R([x27[0][0]]);
			let t85 = cat_w(t84, Z1);
			let t86 = words1(t83);
			stj_u64(x29, t85, |j| (x17 as *mut u8).add(t86[j] as usize * 1));
			let t87: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t88 = splat(4u32);
			let t89: R<1> = R([vaddq_u32(t87[0], t88[0])]);
			let t90: R<1> = R([vmulq_u32(t56[0], t89[0])]);
			let t91: R<1> = R([vaddq_u32(t60[0], t90[0])]);
			let t92: R<1> = R([x25[1][0]]);
			let t93 = cat_w(t92, Z1);
			let t94 = words1(t91);
			stj_u64(x29, t93, |j| (x17 as *mut u8).add(t94[j] as usize * 1));
			let t95: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t96 = splat(5u32);
			let t97: R<1> = R([vaddq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vmulq_u32(t56[0], t97[0])]);
			let t99: R<1> = R([vaddq_u32(t60[0], t98[0])]);
			let t100: R<1> = R([x25[2][0]]);
			let t101 = cat_w(t100, Z1);
			let t102 = words1(t99);
			stj_u64(x29, t101, |j| (x17 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t104 = splat(6u32);
			let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
			let t106: R<1> = R([vmulq_u32(t56[0], t105[0])]);
			let t107: R<1> = R([vaddq_u32(t60[0], t106[0])]);
			let t108: R<1> = R([x26[1][0]]);
			let t109 = cat_w(t108, Z1);
			let t110 = words1(t107);
			stj_u64(x29, t109, |j| (x17 as *mut u8).add(t110[j] as usize * 1));
			let t111: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t112 = splat(7u32);
			let t113: R<1> = R([vaddq_u32(t111[0], t112[0])]);
			let t114: R<1> = R([vmulq_u32(t56[0], t113[0])]);
			let t115: R<1> = R([vaddq_u32(t60[0], t114[0])]);
			let t116: R<1> = R([x26[2][0]]);
			let t117 = cat_w(t116, Z1);
			let t118 = words1(t115);
			stj_u64(x29, t117, |j| (x17 as *mut u8).add(t118[j] as usize * 1));
		}
		x19 = R([vaddq_u32(x19[0], x30_4[0])]);
		x23 = x23.wrapping_add(x10);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		return;
	} else {
		let t119 = iota(x9);
		let t120: R<1> = R([vcneq_u32(t119[0], t15[0])]);
		let t121: R<1> = R([vandq_u32(live[0], t120[0])]);
		{
			live = R([vbicq_u32(live[0], t121[0])]);
		}
		if any(&live) {
			let t122: R<2>;
			if ((x21) != (4294967295u32)) {
				let t123: R<2>;
				let t124 = bits(&live);
				let mut t125 = [0u32; 32];
				let mut t126 = t124;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x21, x15_8);
					let t128: u64 = t127 as u64;
					t125[j] = t128 as u32;
					t125[16 + j] = (t128 >> 32) as u32;
				}
				t123 = core::mem::transmute::<[u32; 32], R<2>>(t125);
				t122 = t123;
			} else {
				t122 = splat64((9223372036854775808u64 as i64) as u64);
			}
			let t129 = core::mem::transmute::<R<2>, [u32; 32]>(t122);
			let t130 = bits(&live);
			if t130 != 0 { let j = 31 - t130.leading_zeros() as usize; (x17.wrapping_add(336usize) as *mut i64).write_unaligned(((t129[16 + j] as u64) << 32 | t129[j] as u64) as i64); }
			let t131 = bits(&live);
			let t132 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
			let mut t133 = t131;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				ie0bf86c1849e04e2(l, lid0, x17, t132[j]);
			}
			(x17.wrapping_add(344usize) as *mut u64).write_unaligned(x22 as u64);
			let t134 = splat(64u32);
			let t135: R<1> = R([vmulq_u32(t134[0], x19[0])]);
			let t136 = splat(32u32);
			let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
			let t138 = bits(&live);
			if t138 != 0 {
			    let j = 31 - t138.leading_zeros() as usize;
			    (arg5.wrapping_add(94u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t137)[j]);
			}
		}
	}
}

/// `consolidate_rowsout_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4ffb1111e92134f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t13 = i05d2dbd38ed457a9(l, lid0, live, t12);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `ch_fn_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5cfa7e284c63913(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < 83u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t5 = [0u32; 16];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i0497aa5f31fe3e14(l, lid0, splat(u32::MAX), ((t4[16 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8, x3, 0u32);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 16], R<1>>(t5);
		} else {
			let t8 = splat(x3);
			let t9 = Z1;
			t2 = ifd3afb788f5e3f41(l, lid0, t0, x0, t8, t9);
		}
		x4 = t2;
		let t10 = Z1;
		let t11: R<1> = R([vcneq_u32(x4[0], t10[0])]);
		let t12: R<1> = R([x4[0]]);
		let t13 = eq64(cat_w(t12, Z1), x1);
		let t14: R<1> = R([vandq_u32(t11[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t0[0], t14[0])]);
		let mut t16: R<1> = t14;
		if any(&t15) {
			let t17: R<1>;
			let t18 = bits(&t15);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t20 = [0u32; 16];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i0497aa5f31fe3e14(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, x3, 1u32);
					t20[j] = t22;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
			} else {
				let t23 = splat(x3);
				let t24 = splat(1u32);
				t17 = ifd3afb788f5e3f41(l, lid0, t15, x0, t23, t24);
			}
			let t25: R<1> = R([vshlq_u32(t17[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
			let t26 = splat(255u32);
			let t27: R<1> = R([vandq_u32(t25[0], t26[0])]);
			let t28: R<1> = R([vceqq_u32(t27[0], x2[0])]);
			t16 = R([vbslq_u32(t15[0], t28[0], t16[0])]);
		}
		let t29: R<1> = R([vandq_u32(t0[0], t16[0])]);
		{
			let t30 = splat(x3);
			res = R([vbslq_u32(t29[0], t30[0], res[0])]);
			live = R([vbicq_u32(live[0], t29[0])]);
		}
		let t31: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t32 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t33 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t33[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_pcol`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5ef99e8e8cbb267(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<1>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 16];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), a1, a0);
				t3[j] = t5;
			}
			t1 = core::mem::transmute::<[u32; 16], R<1>>(t3);
		} else {
			let t6 = iab2b78b9b400bc01(l, lid0, t0, a1, a0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8: R<1> = R([vcltq_u32(t7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9: R<1>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), a0, x2);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = ifc74e0efb45e3bd0(l, lid0, t0, a0, x2);
			t9 = splat(t14);
		}
		x3 = t9;
		let t15 = splat(4u32);
		let t16: R<1> = R([vaddq_u32(x3[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x4 = ld_u32(a1 as *const u8, t17, 1);
		let t18 = ix_on(t0, x3);
		let t19 = ld_u32(a1 as *const u8, t18, 1);
		let t20 = splat(2u32);
		let t21: R<1> = R([vceqq_u32(t19[0], t20[0])]);
		let t22 = splat(255u32);
		let t23: R<1> = R([vandq_u32(x4[0], t22[0])]);
		let t24 = splat(a2);
		let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
		let t28: R<1> = R([vandq_u32(t27[0], t22[0])]);
		let t29 = splat(x1);
		let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(t26[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(t0[0], t31[0])]);
		{
			let t33 = splat(x2);
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		let t34: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t35 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t36 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_log2_q30`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie602c99a527ef66b(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	let t0 = i5923df5ac12442c6(l, lid0, live, x0);
	x1 = 63u64.wrapping_sub(t0 as u64);
	x2 = x0.wrapping_shl(30u64 as u32).wrapping_shr(x1 as u32);
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		x2 = x2.wrapping_mul(x2).wrapping_shr(30u64 as u32);
		x3 = x3.wrapping_shl(1u64 as u32);
		if ((x2) >= ((1u64).wrapping_shl((31u64) as u32))) {
			x2 = x2.wrapping_shr(1u64 as u32);
			x3 = x3 | 1u64;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x1.wrapping_shl(30u64 as u32) | x3;
	return res;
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

/// `phase_bloom_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie61d2b13833c175d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let [mut x4, mut x5, mut x6, mut x9] = [Z1; 4];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t6, 48);
	x5 = i2e7ff3d92a83bab7(l, lid0, live, t7, x4);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t8, 312);
	x6 = i385733f61a2e9b05(l, lid0, live, t9);
	let t10 = ix_on(live, t5);
	let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 48);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t12, 312);
	let mut t14x = [0u32; 16];
	let mut t14y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t14y.as_mut_ptr().add(16 * r), t13[r]); }
	for j in 0..16 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
	let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
	x7 = i2a816a15fb84a1c4(l, lid0, live, x2b.wrapping_add(232u64 as usize), x2i, t11, x5, t15);
	let t16 = splat64(0u64);
	let t17 = Z1;
	x8 = i4a2018214846db0e(l, lid0, live, t16, t17, x7);
	let t18 = ix_on(live, t5);
	let t19 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t18, 48);
	let t20: R<1> = R([vmulq_u32(x4[0], x6[0])]);
	let t21 = shr64(x7, 32u64 as u32);
	let t22: R<1> = R([t21[0]]);
	let t23 = splat(1u32);
	let t24: R<1> = R([vsubq_u32(x6[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(t22[0], t24[0])]);
	let t26: R<1> = R([vaddq_u32(t20[0], t25[0])]);
	x9 = i76862d642ca070be(l, lid0, live, x1, t19, x6, t26);
	let t27: R<1> = R([x8[0]]);
	let t28 = id910e6ff58564cb1(l, lid0, live, x1, x9, t27);
	let t29 = shr64(x8, 32u64 as u32);
	let t30: R<1> = R([t29[0]]);
	let t31: R<1> = R([vcneq_u32(t30[0], t17[0])]);
	let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
	{
		let t33 = shr64(x8, 32u64 as u32);
		let t34: R<1> = R([t33[0]]);
		let t35 = id910e6ff58564cb1(l, lid0, t32, x1.wrapping_add(4u64 as usize), x9, t34);
	}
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

/// `own_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie664a4a234e76455(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 120);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 120);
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

/// `sk_reading`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6aa78922260993c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: &mut [R<2>; 3]) -> R<1> {
	let mut x4 = [[0u8; 24]; 16];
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
			let mut t13 = [0u32; 32];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[16 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t13);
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
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t23 = [0u32; 32];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i488fb76ad6429a6c(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[16 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 32], R<2>>(t23);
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
				let mut t34 = [0u32; 32];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t37 = i5ad7abb50c6bcaf2(l, lid0, t36);
					let t38: u64 = t37;
					t34[j] = t38 as u32;
					t34[16 + j] = (t38 >> 32) as u32;
				}
				t32 = core::mem::transmute::<[u32; 32], R<2>>(t34);
			} else {
				t32 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			}
			let t39: R<2>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(t32);
				let mut t42 = [0u32; 32];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t41[16 + j] as u64) << 32 | t41[j] as u64);
					let t45: u64 = t44 as u64;
					t42[j] = t45 as u32;
					t42[16 + j] = (t45 >> 32) as u32;
				}
				t39 = core::mem::transmute::<[u32; 32], R<2>>(t42);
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
				let t55 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
				let t56 = core::mem::transmute::<R<2>, [u32; 32]>(t52);
				let mut t57 = [0u32; 32];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t55[16 + j] as u64) << 32 | t55[j] as u64, (t56[16 + j] as u64) << 32 | t56[j] as u64);
					let t60: u64 = t59;
					t57[j] = t60 as u32;
					t57[16 + j] = (t60 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 32], R<2>>(t57);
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
			let mut t64 = [0u32; 32];
			let mut t65 = t63;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t67 = i5ad7abb50c6bcaf2(l, lid0, t66);
				let t68: u64 = t67;
				t64[j] = t68 as u32;
				t64[16 + j] = (t68 >> 32) as u32;
			}
			t62 = core::mem::transmute::<[u32; 32], R<2>>(t64);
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
							let mut t88 = [0u32; 32];
							let mut t89 = t87;
							while t89 != 0 {
								let j = t89.trailing_zeros() as usize;
								t89 &= t89 - 1;
								let t90: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t91 = i5ad7abb50c6bcaf2(l, lid0, t90);
								let t92: u64 = t91;
								t88[j] = t92 as u32;
								t88[16 + j] = (t92 >> 32) as u32;
							}
							t86 = core::mem::transmute::<[u32; 32], R<2>>(t88);
						} else {
							t86 = i1420ba1b9add0390(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						let t93: R<2>;
						let t94 = bits(&t80);
						if t94.count_ones() <= 2 {
							let mut t95 = [0u32; 32];
							let mut t96 = t94;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t98 = i5ad7abb50c6bcaf2(l, lid0, t97);
								let t99: u64 = t98;
								t95[j] = t99 as u32;
								t95[16 + j] = (t99 >> 32) as u32;
							}
							t93 = core::mem::transmute::<[u32; 32], R<2>>(t95);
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
						let mut t115 = [0u32; 32];
						let mut t116 = t114;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t118 = i5ad7abb50c6bcaf2(l, lid0, t117);
							let t119: u64 = t118;
							t115[j] = t119 as u32;
							t115[16 + j] = (t119 >> 32) as u32;
						}
						t113 = core::mem::transmute::<[u32; 32], R<2>>(t115);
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
							let mut t128 = [0u32; 32];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t131 = i5ad7abb50c6bcaf2(l, lid0, t130);
								let t132: u64 = t131;
								t128[j] = t132 as u32;
								t128[16 + j] = (t132 >> 32) as u32;
							}
							t126 = core::mem::transmute::<[u32; 32], R<2>>(t128);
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
								let mut t142 = [0u32; 32];
								let mut t143 = t141;
								while t143 != 0 {
									let j = t143.trailing_zeros() as usize;
									t143 &= t143 - 1;
									let t144: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t145 = i5ad7abb50c6bcaf2(l, lid0, t144);
									let t146: u64 = t145;
									t142[j] = t146 as u32;
									t142[16 + j] = (t146 >> 32) as u32;
								}
								t140 = core::mem::transmute::<[u32; 32], R<2>>(t142);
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
								let mut t164 = [0u32; 32];
								let mut t165 = t163;
								while t165 != 0 {
									let j = t165.trailing_zeros() as usize;
									t165 &= t165 - 1;
									let t166: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t167 = i5ad7abb50c6bcaf2(l, lid0, t166);
									let t168: u64 = t167;
									t164[j] = t168 as u32;
									t164[16 + j] = (t168 >> 32) as u32;
								}
								t162 = core::mem::transmute::<[u32; 32], R<2>>(t164);
							} else {
								t162 = i1420ba1b9add0390(l, lid0, t156, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x25 = t162;
							let t169: R<2>;
							let t170 = bits(&t156);
							if t170.count_ones() <= 2 {
								let mut t171 = [0u32; 32];
								let mut t172 = t170;
								while t172 != 0 {
									let j = t172.trailing_zeros() as usize;
									t172 &= t172 - 1;
									let t173: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t174 = i5ad7abb50c6bcaf2(l, lid0, t173);
									let t175: u64 = t174;
									t171[j] = t175 as u32;
									t171[16 + j] = (t175 >> 32) as u32;
								}
								t169 = core::mem::transmute::<[u32; 32], R<2>>(t171);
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
									let mut t204 = [0u32; 32];
									let mut t205 = t203;
									while t205 != 0 {
										let j = t205.trailing_zeros() as usize;
										t205 &= t205 - 1;
										let t206: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
										let t207 = i5ad7abb50c6bcaf2(l, lid0, t206);
										let t208: u64 = t207;
										t204[j] = t208 as u32;
										t204[16 + j] = (t208 >> 32) as u32;
									}
									t202 = core::mem::transmute::<[u32; 32], R<2>>(t204);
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
										let mut t218 = [0u32; 32];
										let mut t219 = t217;
										while t219 != 0 {
											let j = t219.trailing_zeros() as usize;
											t219 &= t219 - 1;
											let t220: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
											let t221 = i5ad7abb50c6bcaf2(l, lid0, t220);
											let t222: u64 = t221;
											t218[j] = t222 as u32;
											t218[16 + j] = (t222 >> 32) as u32;
										}
										t216 = core::mem::transmute::<[u32; 32], R<2>>(t218);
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
									let t228 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
									let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
									let t230 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
									let mut t231 = [0u32; 32];
									let mut t232 = t227;
									while t232 != 0 {
										let j = t232.trailing_zeros() as usize;
										t232 &= t232 - 1;
										let t233 = i13b420b068968acb(l, lid0, splat(u32::MAX), (t228[16 + j] as u64) << 32 | t228[j] as u64, t229[j], (t230[16 + j] as u64) << 32 | t230[j] as u64);
										let t234: u64 = t233;
										t231[j] = t234 as u32;
										t231[16 + j] = (t234 >> 32) as u32;
									}
									t226 = core::mem::transmute::<[u32; 32], R<2>>(t231);
								} else {
									t226 = i91a8523afa020d85(l, lid0, t225, x7, x9, x6);
								}
								x16 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t226[r], x16[r])));
								let t235: R<2>;
								let t236 = bits(&t225);
								if t236.count_ones() <= 2 {
									let t237 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
									let t238 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
									let mut t239 = [0u32; 32];
									let mut t240 = t236;
									while t240 != 0 {
										let j = t240.trailing_zeros() as usize;
										t240 &= t240 - 1;
										let t241 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t237[16 + j] as u64) << 32 | t237[j] as u64, (t238[16 + j] as u64) << 32 | t238[j] as u64);
										let t242: u64 = t241;
										t239[j] = t242 as u32;
										t239[16 + j] = (t242 >> 32) as u32;
									}
									t235 = core::mem::transmute::<[u32; 32], R<2>>(t239);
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

/// `ch_fn_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6d81359eb43a327(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 83u32) { break; }
		x4 = i0497aa5f31fe3e14(l, lid0, live, x0, x3, 0u32);
		let mut t1: bool = x4 != 0u32;
		if t1 {
			t1 = (x4 as i64) == x1;
		}
		let mut t2: bool = t1;
		if t2 {
			let t3 = i0497aa5f31fe3e14(l, lid0, live, x0, x3, 1u32);
			t2 = (t3.wrapping_shr(8u32 as u32) & 255u32) == x2;
		}
		if t2 {
			res = x3;
			return res;
		}
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 4294967295u32;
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

/// `phase_digests`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7555d4ddd7d9c88(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x11] = [Z1; 2];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x7 = iafa774092d0910a3(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t1 = iota(x10);
		let t2: R<1> = R([vcltq_u32(t1[0], x7[0])]);
		let t3 = iota(x4.wrapping_add(x9));
		let t4 = splat(64u32);
		let t5: R<1> = R([vcltq_u32(t3[0], t4[0])]);
		x11 = R([vandq_u32(t5[0], t2[0])]);
		x12 = t0;
		if any(&x11) {
			let t6 = iota(x1i);
			let t7 = ix_on(x11, t6);
			let t8 = ld_u64(x1b as *const u8, t7, 64);
			let t9 = ix_on(x11, t6);
			let t10 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t9, 64);
			let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t12: R<1> = R([vaddq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = t8 + cat_w(t13, Z1);
			let t15 = lda_u32(t14, x11);
			let t16 = iaba90d04af78173e(l, lid0, x11, x0b, x0i, t15);
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t16[r], x12[r])));
			let t17 = ix_on(x11, t6);
			let t18 = ld_u64(x1b as *const u8, t17, 64);
			let t19 = ix_on(x11, t6);
			let t20 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t19, 64);
			let t21: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
			let t23: R<1> = R([t22[0]]);
			let t24 = t18 + cat_w(t23, Z1);
			let t25 = lda_u32(t24, x11);
			let t26 = splat(1u32);
			let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
			let mut t28 = Z2;
			let t29: R<1> = R([vandq_u32(x11[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(x11[0], t27[0])]);
			{
				t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], x12[r], t28[r])));
			}
			{
				let t31 = splat64(0u64) - x12;
				t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t31[r], t28[r])));
			}
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t28[r], x12[r])));
		}
		let t32 = i16636c0fa9e87949(l, lid0, x12, x4, x5, arg8_x6);
		let t33 = iota(0u32);
		x13_0 = ld_u64((t32.as_ptr() as *const u8) as *const u8, t33, 16);
		x13_8 = ld_u64((t32.as_ptr() as *const u8).wrapping_add(8) as *const u8, t33, 16);
		if any(&x11) {
			let t34 = x8 + x13_0;
			let t35 = iota(x2i);
			let t36 = ix_on(x11, t35);
			let t37 = ld_u64(x2b as *const u8, t36, 104);
			let t38 = ix_on(x11, t35);
			let t39 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t38, 104);
			let t40: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t41: R<1> = R([vaddq_u32(t39[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t37 + cat_w(t42, Z1);
			sta_u64(t43, x11, t34);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t44 = iota(x4);
		let t45 = Z1;
		let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48 = iota(x2i);
			let t49 = ix_on(t47, t48);
			let t50 = ld_u64(x2b as *const u8, t49, 104);
			let t51 = ix_on(t47, t48);
			let t52 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t51, 104);
			let t53 = splat(8u32.wrapping_mul(x3));
			let t54: R<1> = R([vaddq_u32(t52[0], t53[0])]);
			let t55: R<1> = R([t54[0]]);
			let t56 = t50 + cat_w(t55, Z1);
			sta_u64(t56, t47, x8);
		}
	}
}

/// `consolidate_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie79995876e3c2103(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5bff8852ccb1ac8f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5bff8852ccb1ac8f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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


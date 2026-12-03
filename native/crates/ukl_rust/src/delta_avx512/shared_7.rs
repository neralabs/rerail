//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_encwords_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24580cd6328bb138(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iffce67cb700a6c49(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iffce67cb700a6c49(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_atom`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2490a2052babc675(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: &mut R<1>) -> R<1> {
	let [mut x8, mut x9] = [Z1; 2];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = id094901ab8849f23(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x8[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		{
			res = R([vbslq_u32(t3[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t4[0])]);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t6, 200);
		let t8 = sx64(x3);
		let t9 = cat_w(lo(x2), Z1);
		i514e9e3a3740e4cd(l, lid0, live, x1b, x1i, 1u32, t7, t9, t8, (-1i32) as i64, x4, x7);
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ie31ab69257be1706(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j], 30u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			let t16: R<1> = R([vmulq_u32(t5[0], vdupq_n_u32(200))]);
			let t17: R<1> = R([vmulhiq_u32(t5[0], vdupq_n_u32(200))]);
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = ie4743477d8f67540(l, lid0, live, t20, x5, 30u32);
		}
		x9 = t10;
		let t21 = splat(4294967295u32);
		let t22: R<1> = R([vceqq_u32(x9[0], t21[0])]);
		let mut t23 = Z1;
		let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
		let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
		{
			t23 = R([vbslq_u32(t24[0], t21[0], t23[0])]);
		}
		if any(&t25) {
			let t26 = i60fa91d897691a92(l, lid0, t25, x0b, x0i, x1b, x1i, x2, x3, x9, &mut (*x6));
			t23 = R([vbslq_u32(t25[0], t26[0], t23[0])]);
		}
		res = R([vbslq_u32(live[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `pcol_whole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24b587b91393e73c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = icfc42eae69312c46(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t10 = icfc42eae69312c46(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `wave_source_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24dabc62fb8b3007(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if080c8f993050596(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 1u32);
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
			x15 = i0277a86cc37e52bd(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 1u32);
			let t22 = splat(268435456u32);
			let t23: R<1> = R([vorrq_u32(t22[0], x15[0])]);
			let t24 = splat64(x12 as usize as u64);
			let t25 = splat(3u32);
			let t26 = i5eb6b67aede8ef98(l, lid0, live, t24, t0, t25);
			let t27 = words1(t26);
			stj_u32(live, t23, |j| (x12 as *mut u8).add(t27[j] as usize * 1));
		}
	}
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e21c856eda1733(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i4980fabf12b12467(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e2a540df547c1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = idbd574e8f70b9cd0(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i69b7e33750a67faf(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2505a5f0729a1294(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6fc9e7a31181365f(l, lid0, live, x0, x1, x2);
	let t1 = i64c15a4f7fd4d551(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `by_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i253e0dd0264d720e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i90696a57ba59257a(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i90696a57ba59257a(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			let t8 = lt64s(x4, x5);
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_enc_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2558615bacd85d4d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = i32aaf0d32a4883b4(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i3137efd699bc1b6d(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `delta_unfold`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2582da0fffb99794(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = id4b06221d51aeabb(l, lid0, t1, t2, t3);
	}
}

/// `merge_encplan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25cb8c634cc09cf6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i210c3c697e56b993(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i210c3c697e56b993(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_ranges_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25e5c6ff6b5b54ef(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

/// `wv_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25ecfda8686dc3b9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4 = [[0u8; 24]; 16];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vcleq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(2u32);
		let t5: R<1> = R([vceqq_u32(x1[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t11 = [0u32; 16];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i0b136280c447bdd3(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = core::mem::transmute::<[u32; 16], R<1>>(t11);
			} else {
				t7 = i2ff77367b1c1ed89(l, lid0, t6, x0, x2);
			}
			let t14 = Z1;
			let t15: R<1> = R([vcneq_u32(t7[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t6[0], t15[0])]);
			let mut t17: R<1> = t15;
			if any(&t16) {
				let t18: R<1>;
				let t19 = bits(&t16);
				if t19.count_ones() <= 2 {
					let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t22 = [0u32; 16];
					let mut t23 = t19;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = i047ccdaf7eab61d0(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j]);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t18 = core::mem::transmute::<[u32; 16], R<1>>(t22);
				} else {
					t18 = i0ca2361d5a8e49dd(l, lid0, t16, x0, x2);
				}
				let t25 = splat(4294967295u32);
				let t26: R<1> = R([vcneq_u32(t18[0], t25[0])]);
				t17 = R([vbslq_u32(t16[0], t26[0], t17[0])]);
			}
			res = R([vbslq_u32(t6[0], t17[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t27 = splat(3u32);
			let t28: R<1> = R([vceqq_u32(x1[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
			if any(&t29) {
				let t30: R<1>;
				let t31 = bits(&t29);
				if t31.count_ones() <= 2 {
					let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t34 = [0u32; 16];
					let mut t35 = t31;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i44cc0483fd77e7fd(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
						t34[j] = vgetq_lane_u32::<0>(t36[0]);
					}
					t30 = core::mem::transmute::<[u32; 16], R<1>>(t34);
				} else {
					t30 = i84ba200539be6069(l, lid0, t29, x0, x2);
				}
				let t37: R<1> = R([vandq_u32(t29[0], t30[0])]);
				let mut t38: R<1> = t30;
				if any(&t37) {
					let t39: R<1>;
					let t40 = bits(&t37);
					if t40.count_ones() <= 2 {
						let t41 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
						let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t43 = [0u32; 16];
						let mut t44 = t40;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = i047ccdaf7eab61d0(l, lid0, splat(u32::MAX), ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
							t43[j] = vgetq_lane_u32::<0>(t45[0]);
						}
						t39 = core::mem::transmute::<[u32; 16], R<1>>(t43);
					} else {
						t39 = i0ca2361d5a8e49dd(l, lid0, t37, x0, x2);
					}
					let t46 = splat(4294967295u32);
					let t47: R<1> = R([vcneq_u32(t39[0], t46[0])]);
					t38 = R([vbslq_u32(t37[0], t47[0], t38[0])]);
				}
				res = R([vbslq_u32(t29[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t29[0])]);
			}
			if any(&live) {
				let t48 = splat(4u32);
				let t49: R<1> = R([vceqq_u32(x1[0], t48[0])]);
				let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
				if any(&t50) {
					let t51: R<1>;
					let t52 = bits(&t50);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
						let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t55 = [0u32; 16];
						let mut t56 = t52;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i1cba9b614f67d330(l, lid0, splat(u32::MAX), ((t53[16 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
							t55[j] = t57;
						}
						t51 = core::mem::transmute::<[u32; 16], R<1>>(t55);
					} else {
						t51 = id7ff4ee21ded30b0(l, lid0, t50, x0, x2);
					}
					let t58 = Z1;
					let t59: R<1> = R([vcneq_u32(t51[0], t58[0])]);
					res = R([vbslq_u32(t50[0], t59[0], res[0])]);
					live = R([vbicq_u32(live[0], t50[0])]);
				}
				if any(&live) {
					let t60 = splat(5u32);
					let t61: R<1> = R([vceqq_u32(x1[0], t60[0])]);
					let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
					if any(&t62) {
						x3 = splat64(0i64 as u64);
						let t63 = i3f48bb5b4428981e(l, lid0, t62, x0, x2, &mut x3);
						let t64: R<1> = R([vbicq_u32(t62[0], t63[0])]);
						let mut t65: R<1> = t63;
						if any(&t64) {
							let t66: R<1>;
							let t67 = bits(&t64);
							if t67.count_ones() <= 2 {
								let t68 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
								let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
								let mut t70 = [0u32; 16];
								let mut t71 = t67;
								while t71 != 0 {
									let j = t71.trailing_zeros() as usize;
									t71 &= t71 - 1;
									let t72: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t73 = i07636ba9ae713800(l, lid0, ((t68[16 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], t72);
									t70[j] = vgetq_lane_u32::<0>(t73[0]);
								}
								t66 = core::mem::transmute::<[u32; 16], R<1>>(t70);
							} else {
								let t74 = iota(0u32);
								let t75: R<1> = R([vmulq_u32(t74[0], vdupq_n_u32(24))]);
								let t76: R<1> = R([vmulhiq_u32(t74[0], vdupq_n_u32(24))]);
								let t77 = cat_w(lo(t75), lo(t76));
								let t78 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t77;
								let t79 = cat_w(lo(t78), hi(t78));
								t66 = i17c56f7c2c958498(l, lid0, t64, x0, x2, t79);
							}
							t65 = R([vbslq_u32(t64[0], t66[0], t65[0])]);
						}
						res = R([vbslq_u32(t62[0], t65[0], res[0])]);
						live = R([vbicq_u32(live[0], t62[0])]);
					}
					if any(&live) {
						let t80 = Z1;
						let t81: R<1> = R([vceqq_u32(x2[0], t80[0])]);
						res = R([vbslq_u32(live[0], t81[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `ch_item_flags`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25f768ffde258994(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i262ff3503ab42418(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ibb63414ee8087003(l, lid0, live, x0, x1, x2);
	let t0 = i2505a5f0729a1294(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `wv_claimant`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26317cdf6dd35d7a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<1> {
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = iota(x8);
	let t2 = splat(3u32);
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x6 as *const u8, t4, 1);
	let t6: R<1> = R([vshlq_u32(t5[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i2112f24cf52d6109(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t11 = i5edbeee4f68fe844(l, lid0, t9, x1, x4, x6, t1, x9);
		}
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vceqq_u32(t11[0], t16[0])]);
		t10 = R([vbslq_u32(t9[0], t17[0], t10[0])]);
	}
	let t18: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(t18[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 16];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x8.wrapping_add(j as u32), 0u32);
				t22[j] = t24;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			let t25 = splat64(x6 as usize as u64);
			let t26 = Z1;
			t20 = i5eb6b67aede8ef98(l, lid0, live, t25, t1, t26);
		}
		let t27 = ix_on(live, t20);
		let t28 = ld_u32(x6 as *const u8, t27, 1);
		let t29: R<1>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
			let mut t32 = [0u32; 16];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t31[j], x9);
				t32[j] = t34;
			}
			t29 = core::mem::transmute::<[u32; 16], R<1>>(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			let t36 = splat(x9);
			t29 = iec8b658c75863f83(l, lid0, live, t35, t28, t36);
		}
		x11 = t29;
		let t37: R<1>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let mut t39 = [0u32; 16];
			let mut t40 = t38;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i7448cbf4d2685ced(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9, x10);
				t39[j] = vgetq_lane_u32::<0>(t41[0]);
			}
			t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
		} else {
			t37 = i89467fc391a1afe0(l, lid0, live, x1, x4, x6, t1, x9, x10);
		}
		x12 = idaabf7b3ffdbc96a(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t1, x11, t37, x9, x10);
		let t42 = splat(4294967295u32);
		let t43: R<1> = R([vcneq_u32(x12[0], t42[0])]);
		let t44 = splat(4u32);
		let t45: R<1> = R([vmulq_u32(t44[0], x12[0])]);
		let t46 = Z1;
		let t47: R<1> = R([vaddq_u32(t45[0], t46[0])]);
		let t48: R<1> = R([vmulq_u32(t44[0], t47[0])]);
		let t49 = splat(384u32);
		let t50: R<1> = R([vaddq_u32(t49[0], t48[0])]);
		let t51 = ix_on(live, t50);
		let t52 = ld_u32(x7 as *const u8, t51, 1);
		let t53 = iota(x8.wrapping_add(1u32));
		let t54: R<1> = R([vceqq_u32(t52[0], t53[0])]);
		let t55: R<1> = R([vandq_u32(t43[0], t54[0])]);
		let mut t56 = Z1;
		let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
		let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
		{
			t56 = R([vbslq_u32(t57[0], x12[0], t56[0])]);
		}
		{
			t56 = R([vbslq_u32(t58[0], t42[0], t56[0])]);
		}
		res = R([vbslq_u32(live[0], t56[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i268f5276a2ddb118(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i60db4647eb154cc9(l, lid0, live, x0, x1, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `consolidate_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i269f08c013523dcf(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if8061a102af042cd(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if8061a102af042cd(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a8d1968575724a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a900c89fcabc81(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
	if any(&t10) {
		res = i4ea0ba58beddf592(l, lid0, live, x1);
		return res;
	}
	let t11 = i802454d4e888592b(l, lid0, live, x1);
	let t12 = x0 + splat64(392u64);
	let t13 = lda_u64(t12, live);
	let t14 = x0 + t13;
	let t15 = splat(2u32);
	let t16: R<1> = R([vceqq_u32(x2[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		let t20 = splat(4u32);
		t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
	}
	{
		let t21 = splat(4u32);
		t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
	}
	let t22: R<1> = R([t17[0]]);
	let t23 = t14 + cat_w(t22, Z1);
	let t24 = lda_u32(t23, live);
	res = R([vaddq_u32(t11[0], t24[0])]);
	return res;
}

/// `member_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2759d94fda253cd0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = ie713fe6cb41d6eb5(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2: R<1> = R([vaddq_u32(t1[0], x2[0])]);
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = ifcc406ae282bdf4e(l, lid0, live, t3, t2, t4);
		res = R([t5[0]]);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = i2af5ae17bf97d19d(l, lid0, live, t6, x2);
	let t8: R<1> = R([vmvnq_u32(t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i04388703f7e34912(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t11[0]), vreinterpretq_s32_u32(t17[0]))]);
		t10 = R([vbslq_u32(t9[0], t18[0], t10[0])]);
	}
	let t19: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = i3adde24757dddff6(l, lid0, live, x0, t21, t6, x2, t22);
		x4 = icdf1ad70cef2511a(l, lid0, live, t23.as_ptr() as *const u8, 0u32);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26: R<1> = R([vcneq_u32(x4[0], t25[0])]);
			t24 = R([vandq_u32(t24[0], t26[0])]);
			if !any(&t24) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t27 = t24;
			loop {
				let t28: R<1> = R([vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[0])]);
				t27 = R([vandq_u32(t27[0], t28[0])]);
				if !any(&t27) { break; }
				let t29 = splat(x6);
				let t30 = if6376ba454eaeba6(l, lid0, t27, (t23.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t29);
				let t31: R<2>;
				let t32 = bits(&t27);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t34 = [0u32; 32];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a2, t33[j], x6);
						let t37: u64 = t36 as u64;
						t34[j] = t37 as u32;
						t34[16 + j] = (t37 >> 32) as u32;
					}
					t31 = core::mem::transmute::<[u32; 32], R<2>>(t34);
				} else {
					let t38 = splat(x6);
					t31 = ida10d64194e4ab8c(l, lid0, t27, t6, x2, t38);
				}
				let t39 = eq64(t30, t31);
				x5 = R([vbslq_u32(t27[0], t39[0], x5[0])]);
				let t40: R<1> = R([vandq_u32(t27[0], live[0])]);
				let t41 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t42: R<1> = R([vandq_u32(t24[0], x5[0])]);
			{
				res = R([vbslq_u32(t42[0], x4[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t43: R<1> = R([vandq_u32(t24[0], live[0])]);
			x4 = icdf1ad70cef2511a(l, lid0, t43, t23.as_ptr() as *const u8, 0u32);
			t24 = R([vandq_u32(t24[0], live[0])]);
		}
		if any(&live) {
			let t44 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27d9778aa045b7dc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = id592e9fd1849dd25(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5: R<1> = R([vcgeq_u32(x2[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t5[0], t0[0])]);
		if any(&t6) {
			let t7 = splat(x4_48);
			let t8: R<1> = R([vcltq_u32(x2[0], t7[0])]);
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(t0[0], t8[0])]);
			let t11: R<1> = R([vbicq_u32(t0[0], t8[0])]);
			{
				t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
			}
			{
				t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
			}
			res = R([vbslq_u32(t0[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t0[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t12) {
			x3 = splat(x4_52);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		return res;
	}
	res
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27e78b1a7127ecbf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 112);
	let t5 = i134db8613b1ab0de(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 16];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t14 = i80798cef8da89bec(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t22, 112);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
					let mut t39 = [0u32; 16];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
					let mut t48 = [0u32; 32];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[16 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 32], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = ifcc406ae282bdf4e(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			for j in 0..16 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 112);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i134db8613b1ab0de(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
			for j in 0..16 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `wv_xval`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28272c154d41304c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(a0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(a0 as *const u8, t9, 1);
		let t11 = i90d9c364a040d9ed(l, lid0, t5, x0, t10);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t4[r])));
	}
	if any(&t6) {
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t15 = [0u32; 32];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), a0, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[16 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			let t19 = splat64(a0 as usize as u64);
			t12 = i6b87902b078cd66c(l, lid0, t6, t19, x1);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `layer_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i283942dd52ea3fda(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i33913ec16f0e851f(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t4[0], vdupq_n_s32(-1))]);
		let t5: R<2>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t8 = [0u32; 32];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[16 + j] = vgetq_lane_u32::<0>(t10[1]);
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z1;
			t5 = ifcc406ae282bdf4e(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14: R<1> = R([vandq_u32(t2[0], t13[0])]);
		{
			let t15 = splat(1u32);
			let t16: R<1> = R([vaddq_u32(x5[0], t15[0])]);
			x2 = R([vbslq_u32(t14[0], t16[0], x2[0])]);
		}
		let t17: R<1> = R([vbicq_u32(t2[0], t13[0])]);
		{
			x3 = R([vbslq_u32(t17[0], x5[0], x3[0])]);
		}
	}
	let t18: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	let mut t20: R<1> = t18;
	if any(&t19) {
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t24 = [0u32; 32];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[16 + j] = vgetq_lane_u32::<0>(t26[1]);
			}
			t21 = core::mem::transmute::<[u32; 32], R<2>>(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z1;
			t21 = ifcc406ae282bdf4e(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = R([vbslq_u32(t19[0], t29[0], t20[0])]);
	}
	let mut t30 = Z1;
	let t31: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t32: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		t30 = R([vbslq_u32(t31[0], x2[0], t30[0])]);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
	}
	res = t30;
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2854445ffed4a333(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `named_blocks_named_blocks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i285f4b44f077442f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if984483fd4c3f8d9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if984483fd4c3f8d9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_remove_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i287b9d592fbc7297(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut live = k;
	x8 = x6;
	loop {
		if !(x8 < x7) { break; }
		let t0 = i7e5ffe48d8d65498(l, lid0, live, x3, x4, x8, 1u32);
		let t1: R<1> = R([t0[0]]);
		let t2 = splat64(x1 as usize as u64);
		let t3 = splat(x2);
		let t4 = splat(x5);
		let t5 = if5bd2c2d1f477fb0(l, lid0, live, t2, t3, t1, t4);
		i9363c03d1e9f576e(l, lid0, live, x0, t5, 1u64);
		let t6 = x8;
		x8 = x8.wrapping_add(1u32);
	}
}

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28c05d195de3ae8a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	let t3 = i134db8613b1ab0de(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 200));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t23, 200);
	let t25 = Z1;
	let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 200);
	let t29 = splat(4294967295u32);
	let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(t26[0], t30[0])]);
	let t32: R<1> = R([vorrq_u32(t22[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		live = R([vbicq_u32(live[0], t33[0])]);
	}
	if any(&live) {
		let t34 = ix_on(live, t6);
		let t35 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t34, 80);
		let t36: R<1> = R([vtstq_u32(t35[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		if any(&t37) {
			let t38 = ix_on(t37, t0);
			let t39 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t38, 200);
			let t40: R<1> = R([vceqq_u32(t39[0], t25[0])]);
			let t41: R<1> = R([vandq_u32(t37[0], t40[0])]);
			{
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			let t42: R<1> = R([vandq_u32(t37[0], live[0])]);
			if any(&t42) {
				let t43: R<1>;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let mut t45 = [0u32; 16];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t45[j] = t47;
					}
					t43 = core::mem::transmute::<[u32; 16], R<1>>(t45);
				} else {
					let t48: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t49: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t50 = cat_w(lo(t48), lo(t49));
					let t51 = splat64(x0b as usize as u64) + t50;
					let t52 = cat_w(lo(t51), hi(t51));
					t43 = i046cb95311d890c8(l, lid0, t42, t52, t25);
				}
				let t53 = splat(16u32);
				let t54: R<1> = R([vcltq_u32(t43[0], t53[0])]);
				let mut t55 = Z2;
				let t56: R<1> = R([vandq_u32(t42[0], t54[0])]);
				let t57: R<1> = R([vbicq_u32(t42[0], t54[0])]);
				if any(&t56) {
					let t58 = ix_on(t56, t6);
					let t59 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t58, 80);
					let t60: R<1>;
					let t61 = bits(&t56);
					if t61.count_ones() <= 2 {
						let mut t62 = [0u32; 16];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t62[j] = t64;
						}
						t60 = core::mem::transmute::<[u32; 16], R<1>>(t62);
					} else {
						let t65: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t66: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t67 = cat_w(lo(t65), lo(t66));
						let t68 = splat64(x0b as usize as u64) + t67;
						let t69 = cat_w(lo(t68), hi(t68));
						t60 = i046cb95311d890c8(l, lid0, t56, t69, t25);
					}
					let t70 = splat(8u32);
					let t71: R<1> = R([vmulq_u32(t70[0], t60[0])]);
					let t72 = splat(648u32);
					let t73: R<1> = R([vaddq_u32(t72[0], t71[0])]);
					let t74: R<1> = R([t73[0]]);
					let t75 = t59 + cat_w(t74, Z1);
					let t76 = lda_u64(t75, t56);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t56[0], t76[r], t55[r])));
				}
				{
					let t77 = splat64(0u64);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t77[r], t55[r])));
				}
				x3 = t55;
				let t78 = eq64(x3, splat64(0u64));
				let t79: R<1> = R([vandq_u32(t42[0], t78[0])]);
				{
					live = R([vbicq_u32(live[0], t79[0])]);
				}
				let t80: R<1> = R([vandq_u32(t42[0], live[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t6);
					let t82 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t81, 80);
					let t83 = t82 + splat64(632u64);
					x4 = lda_u32(t83, t80);
					let t84 = splat(3u32);
					let t85 = words1(t0);
					stj_u32(t80, t84, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t85[j] as usize * 200));
					let t86: R<2>;
					let t87 = bits(&t80);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t90 = [0u32; 32];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t88[16 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[16 + j] = (t93 >> 32) as u32;
						}
						t86 = core::mem::transmute::<[u32; 32], R<2>>(t90);
					} else {
						t86 = ib078bf246a262a09(l, lid0, t80, x3, x4);
					}
					let t94 = words1(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 200));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<2>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 32];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[16 + j] = (t102 >> 32) as u32;
						}
						t97 = core::mem::transmute::<[u32; 32], R<2>>(t99);
					} else {
						let t103: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t104: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = ib7ea59d01a9d09cb(l, lid0, t80, t107, 0u32);
					}
					let t108: R<1>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = core::mem::transmute::<R<2>, [u32; 32]>(t97);
						let t111 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t112 = [0u32; 16];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t110[16 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = core::mem::transmute::<[u32; 16], R<1>>(t112);
					} else {
						t108 = i3e5aa0d5c66006d2(l, lid0, t80, t97, x4);
					}
					let t115 = splat(4u32);
					let t116: R<1> = R([vmulq_u32(t115[0], t108[0])]);
					let t117: R<1> = R([t116[0]]);
					let t118 = x3 + cat_w(t117, Z1);
					let t119 = t96 + t118;
					let t120 = lda_u32(t119, t80);
					let t121 = words1(t0);
					stj_u32(t80, t120, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t121[j] as usize * 200));
					let t122 = words1(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t122[j] as usize * 200));
					live = R([vbicq_u32(live[0], t80[0])]);
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t123, 200);
			let t125: R<1> = R([vcneq_u32(t124[0], t25[0])]);
			let t126: R<1> = R([vandq_u32(live[0], t125[0])]);
			let mut t127: R<1> = t125;
			if any(&t126) {
				let t128: R<1>;
				let t129 = bits(&t126);
				if t129.count_ones() <= 2 {
					let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t131 = [0u32; 16];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = core::mem::transmute::<[u32; 16], R<1>>(t131);
				} else {
					let t134: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t135: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t136 = cat_w(lo(t134), lo(t135));
					let t137 = splat64(x0b as usize as u64) + t136;
					let t138 = cat_w(lo(t137), hi(t137));
					t128 = id27b4dc403d27512(l, lid0, t126, t138, x1);
				}
				let t139: R<1> = R([vmvnq_u32(t128[0])]);
				t127 = R([vbslq_u32(t126[0], t139[0], t127[0])]);
			}
			let t140: R<1> = R([vandq_u32(live[0], t127[0])]);
			if any(&t140) {
				let t141 = ix_on(t140, t0);
				let t142 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t141, 200);
				let t143 = words1(t0);
				stj_u32(t140, t142, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t143[j] as usize * 200));
				live = R([vbicq_u32(live[0], t140[0])]);
			}
			if any(&live) {
				let t144: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
				let t145: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
				let t146 = cat_w(lo(t144), lo(t145));
				let t147 = splat64(x0b as usize as u64) + t146;
				let t148 = cat_w(lo(t147), hi(t147));
				let t149 = i2b9c1a930fb9873c(l, lid0, live, t148, t3.as_ptr() as *const u8, 0u32);
				let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
				{
					live = R([vbicq_u32(live[0], t150[0])]);
				}
				if any(&live) {
					let t151 = ix_on(live, t0);
					let t152 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t151, 200);
					let t153: R<1> = R([vceqq_u32(t152[0], t25[0])]);
					let t154: R<1> = R([vandq_u32(live[0], t153[0])]);
					{
						live = R([vbicq_u32(live[0], t154[0])]);
					}
					if any(&live) {
						x5 = t25;
						let mut t155 = live;
						loop {
							let t156 = ix_on(t155, t0);
							let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 200);
							let t158: R<1> = R([vcltq_u32(x5[0], t157[0])]);
							let t159 = ix_on(t155, t6);
							let t160 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t159, 80);
							let t161: R<1> = R([vcltq_u32(x5[0], t160[0])]);
							let t162: R<1> = R([vandq_u32(t158[0], t161[0])]);
							let t163: R<1> = R([vandq_u32(t155[0], t162[0])]);
							let mut t164: R<1> = t162;
							if any(&t163) {
								let t165 = ix_on(t163, t6);
								let t166 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t165, 80);
								let t167: R<1> = R([x5[0]]);
								let t168 = t166 + cat_w(t167, Z1);
								let t169 = lda_u8(t168, t163);
								let t170: R<1>;
								let t171 = bits(&t163);
								if t171.count_ones() <= 2 {
									let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
									let mut t173 = [0u32; 16];
									let mut t174 = t171;
									while t174 != 0 {
										let j = t174.trailing_zeros() as usize;
										t174 &= t174 - 1;
										let t175 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t172[j]);
										t173[j] = t175;
									}
									t170 = core::mem::transmute::<[u32; 16], R<1>>(t173);
								} else {
									let t176: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t177: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t178 = cat_w(lo(t176), lo(t177));
									let t179 = splat64(x0b as usize as u64) + t178;
									let t180 = cat_w(lo(t179), hi(t179));
									t170 = i046cb95311d890c8(l, lid0, t163, t180, x5);
								}
								let t181: R<1> = R([vceqq_u32(t169[0], t170[0])]);
								t164 = R([vbslq_u32(t163[0], t181[0], t164[0])]);
							}
							t155 = R([vandq_u32(t155[0], t164[0])]);
							if !any(&t155) { break; }
							let t182 = x5;
							x5 = R([vsubq_u32(x5[0], t155[0])]);
						}
						x6 = 0u32;
						let mut t183 = live;
						loop {
							let mut t184 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t185 = ix_on(t183, t0);
								let t186 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t185, 200);
								t184 = R([vcltq_u32(x5[0], t186[0])]);
							}
							t183 = R([vandq_u32(t183[0], t184[0])]);
							if !any(&t183) { break; }
							let mut t187 = Z1;
							let mut t188 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t189 = ix_on(t183, t0);
								let t190 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t189, 200);
								let t191 = splat(1u32);
								t188 = R([vceqq_u32(t190[0], t191[0])]);
							}
							let t192 = ix_on(t183, t6);
							let t193 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t192, 80);
							let t194 = ne64(t193, splat64(0u64));
							let t195: R<1> = R([vandq_u32(t188[0], t194[0])]);
							let t196 = ix_on(t183, t6);
							let t197 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t196, 80);
							let t198: R<1> = R([vcneq_u32(t197[0], t16[0])]);
							let t199: R<1> = R([vandq_u32(t195[0], t198[0])]);
							let t200: R<1> = R([vandq_u32(t183[0], t199[0])]);
							if any(&t200) {
								let t201 = ix_on(t200, t6);
								let t202 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t201, 80);
								let t203: R<1>;
								let t204 = bits(&t200);
								if t204.count_ones() <= 2 {
									let mut t205 = [0u32; 16];
									let mut t206 = t204;
									while t206 != 0 {
										let j = t206.trailing_zeros() as usize;
										t206 &= t206 - 1;
										let t207 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t205[j] = t207;
									}
									t203 = core::mem::transmute::<[u32; 16], R<1>>(t205);
								} else {
									let t208: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t209: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t210 = cat_w(lo(t208), lo(t209));
									let t211 = splat64(x0b as usize as u64) + t210;
									let t212 = cat_w(lo(t211), hi(t211));
									t203 = i046cb95311d890c8(l, lid0, t200, t212, t25);
								}
								let t213: R<2>;
								let t214 = bits(&t200);
								if t214.count_ones() <= 2 {
									let t215 = core::mem::transmute::<R<2>, [u32; 32]>(t202);
									let t216 = core::mem::transmute::<R<1>, [u32; 16]>(t203);
									let mut t217 = [0u32; 32];
									let mut t218 = t214;
									while t218 != 0 {
										let j = t218.trailing_zeros() as usize;
										t218 &= t218 - 1;
										let t219 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t215[16 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8, t216[j]);
										let t220: u64 = t219 as usize as u64;
										t217[j] = t220 as u32;
										t217[16 + j] = (t220 >> 32) as u32;
									}
									t213 = core::mem::transmute::<[u32; 32], R<2>>(t217);
								} else {
									t213 = i227c51ba3514b5aa(l, lid0, t200, t202, t203);
								}
								x7 = t213;
								let t221 = addrs_w(x7, t200);
								let t222 = ne64(x7, splat64(0u64));
								let t223: R<1> = R([vandq_u32(t200[0], t222[0])]);
								if any(&t223) {
									let t224: R<2>;
									let t225 = bits(&t223);
									if t225.count_ones() <= 2 {
										let mut t226 = [0u32; 32];
										let mut t227 = t225;
										while t227 != 0 {
											let j = t227.trailing_zeros() as usize;
											t227 &= t227 - 1;
											let t228 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t229: u64 = t228 as u64;
											t226[j] = t229 as u32;
											t226[16 + j] = (t229 >> 32) as u32;
										}
										t224 = core::mem::transmute::<[u32; 32], R<2>>(t226);
									} else {
										let t230: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
										let t231: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
										let t232 = cat_w(lo(t230), lo(t231));
										let t233 = splat64(x0b as usize as u64) + t232;
										let t234 = cat_w(lo(t233), hi(t233));
										t224 = ib7ea59d01a9d09cb(l, lid0, t223, t234, 0u32);
									}
									let t235 = icba029c2629288b7(l, lid0, t223, x7, t224);
									let t236 = ix_on(t223, t6);
									let t237 = ld_u32((t235.as_ptr() as *const u8) as *const u8, t236, 8);
									x8_0 = R([vbslq_u32(t223[0], t237[0], x8_0[0])]);
									let t238 = ix_on(t223, t6);
									let t239 = ld_u32((t235.as_ptr() as *const u8).wrapping_add(4) as *const u8, t238, 8);
									x8_4 = R([vbslq_u32(t223[0], t239[0], x8_4[0])]);
									let t240 = splat(5u32);
									let t241 = words1(t0);
									stj_u32(t223, t240, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t241[j] as usize * 200));
									let t242 = x7 + splat64(136u64);
									let t243: [usize; 16] = core::array::from_fn(|j| t221[j].wrapping_add(136u64 as u64 as usize));
									let t244 = ix_on(t223, t6);
									let t245 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 80);
									let t246 = t242 - t245;
									let t247: u64 = 1i64 as u64;
									let t248 = splat(t247 as u32);
									let t249 = splat((t247 >> 32) as u32);
									let (mut t250xl, mut t250xh, mut t250yl, mut t250yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
									vst1q_u32(t250xl.as_mut_ptr().add(0), t246[0]); vst1q_u32(t250xh.as_mut_ptr().add(0), t246[1]); vst1q_u32(t250yl.as_mut_ptr().add(0), t248[0]); vst1q_u32(t250yh.as_mut_ptr().add(0), t249[0]);
									for j in 0..16 { let q = (((t250xh[j] as u64) << 32 | t250xl[j] as u64) as i64).checked_div(((t250yh[j] as u64) << 32 | t250yl[j] as u64) as i64).unwrap_or(0) as u64; t250xl[j] = q as u32; t250xh[j] = (q >> 32) as u32; }
									let t251: R<1> = R([vld1q_u32(t250xl.as_ptr().add(0))]);
									let t252: R<1> = R([vld1q_u32(t250xh.as_ptr().add(0))]);
									let t253 = cat_w(t251, t252);
									let t254: R<1> = R([t253[0]]);
									let t255 = words1(t0);
									stj_u32(t223, t254, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t255[j] as usize * 200));
									let t256 = words1(t0);
									stj_u32(t223, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t256[j] as usize * 200));
									let t257 = words1(t0);
									stj_u32(t223, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t257[j] as usize * 200));
									live = R([vbicq_u32(live[0], t223[0])]);
								}
							}
							let t258: R<1> = R([vbicq_u32(vandq_u32(t183[0], live[0]), t187[0])]);
							if any(&t258) {
								x9 = 0u32;
								let t259: R<1>;
								let t260 = bits(&t258);
								if t260.count_ones() <= 2 {
									let mut t261 = [0u32; 16];
									let mut t262 = t260;
									while t262 != 0 {
										let j = t262.trailing_zeros() as usize;
										t262 &= t262 - 1;
										let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t264 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t263);
										t261[j] = t264;
									}
									t259 = core::mem::transmute::<[u32; 16], R<1>>(t261);
								} else {
									t259 = i1d154bedb7f4de09(l, lid0, t258, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t259;
								let mut t265 = t258;
								loop {
									let t266 = splat(x9);
									let t267: R<1> = R([vcltq_u32(t266[0], x10[0])]);
									t265 = R([vandq_u32(t265[0], t267[0])]);
									if !any(&t265) { break; }
									let mut t268 = Z1;
									let t269: R<2>;
									let t270 = bits(&t265);
									if t270.count_ones() <= 2 {
										let mut t271 = [0u32; 32];
										let mut t272 = t270;
										while t272 != 0 {
											let j = t272.trailing_zeros() as usize;
											t272 &= t272 - 1;
											let t273: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t274 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t273, x9);
											let t275: u64 = t274 as usize as u64;
											t271[j] = t275 as u32;
											t271[16 + j] = (t275 >> 32) as u32;
										}
										t269 = core::mem::transmute::<[u32; 32], R<2>>(t271);
									} else {
										t269 = i8c672693af5a6bcf(l, lid0, t265, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t269;
									let t276 = addrs_w(x11, t265);
									let t277 = x11 + splat64(0u64);
									let t278: [usize; 16] = core::array::from_fn(|j| t276[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t278[j] as *const u8) as *const u8);
									let t279 = x11 + splat64(4u64);
									let t280: [usize; 16] = core::array::from_fn(|j| t276[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t280[j] as *const u8) as *const u8);
									let t281: R<1>;
									if ((x6) == (0u32)) {
										let t282: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t283 = ix_on(t265, t0);
										let t284 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t283, 200);
										let t285: R<1> = R([vcgeq_u32(x12[0], t284[0])]);
										let t286: R<1> = R([vandq_u32(t282[0], t285[0])]);
										t281 = R([vshrq_n_u32::<31>(t286[0])]);
									} else {
										let t287: R<1> = R([vceqq_u32(x13[0], t25[0])]);
										let t288 = ix_on(t265, t0);
										let t289 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t288, 200);
										let t290: R<1> = R([vceqq_u32(x12[0], t289[0])]);
										let t291: R<1> = R([vandq_u32(t287[0], t290[0])]);
										t281 = R([vshrq_n_u32::<31>(t291[0])]);
									}
									x14 = R([vtstq_u32(t281[0], t281[0])]);
									x15 = 0u32;
									let mut t292 = t265;
									loop {
										let t293 = ix_on(t292, t0);
										let t294 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t293, 200);
										let t295 = splat(x15);
										let t296: R<1> = R([vcltq_u32(t295[0], t294[0])]);
										let t297: R<1> = R([vandq_u32(t296[0], x14[0])]);
										t292 = R([vandq_u32(t292[0], t297[0])]);
										if !any(&t292) { break; }
										let t298: R<1>;
										let t299 = bits(&t292);
										if t299.count_ones() <= 2 {
											let t300 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
											let mut t301 = [0u32; 16];
											let mut t302 = t299;
											while t302 != 0 {
												let j = t302.trailing_zeros() as usize;
												t302 &= t302 - 1;
												let t303 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t300[16 + j] as u64) << 32 | t300[j] as u64) as usize as *const u8, x15);
												t301[j] = t303;
											}
											t298 = core::mem::transmute::<[u32; 16], R<1>>(t301);
										} else {
											let t304 = splat(x15);
											t298 = i71630803d8011a34(l, lid0, t292, x11, t304);
										}
										let t305: R<1>;
										let t306 = bits(&t292);
										if t306.count_ones() <= 2 {
											let mut t307 = [0u32; 16];
											let mut t308 = t306;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t307[j] = t309;
											}
											t305 = core::mem::transmute::<[u32; 16], R<1>>(t307);
										} else {
											let t310: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t311: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t312 = cat_w(lo(t310), lo(t311));
											let t313 = splat64(x0b as usize as u64) + t312;
											let t314 = cat_w(lo(t313), hi(t313));
											let t315 = splat(x15);
											t305 = i046cb95311d890c8(l, lid0, t292, t314, t315);
										}
										let t316: R<1> = R([vceqq_u32(t298[0], t305[0])]);
										x14 = R([vbslq_u32(t292[0], t316[0], x14[0])]);
										let t317: R<1> = R([vandq_u32(t292[0], live[0])]);
										let t318 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t319: R<1> = R([vmvnq_u32(x14[0])]);
									let t320: R<1> = R([vandq_u32(t265[0], t319[0])]);
									if any(&t320) {
										t268 = R([vorrq_u32(t268[0], t320[0])]);
									}
									let t321: R<1> = R([vbicq_u32(vandq_u32(t265[0], live[0]), t268[0])]);
									if any(&t321) {
										if ((x6) == (0u32)) {
											let t322 = splat(4u32);
											let t323 = words1(t0);
											stj_u32(t321, t322, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t323[j] as usize * 200));
											let t324: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t325: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t326 = cat_w(lo(t324), lo(t325));
											let t327 = splat64(x0b as usize as u64) + t326;
											let t328 = cat_w(lo(t327), hi(t327));
											iefbd6f1376c69a03(l, lid0, t321, t328, x11);
											live = R([vbicq_u32(live[0], t321[0])]);
										}
										let t329: R<1> = R([vbicq_u32(vandq_u32(t321[0], live[0]), t268[0])]);
										if any(&t329) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t330 = t329;
											loop {
												let t331 = ix_on(t330, t0);
												let t332 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t331, 200);
												let t333 = splat(x17);
												let t334: R<1> = R([vcltq_u32(t333[0], t332[0])]);
												t330 = R([vandq_u32(t330[0], t334[0])]);
												if !any(&t330) { break; }
												let t335 = ix_on(t330, t6);
												let t336 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t335, 80);
												let t337: R<2>;
												let t338 = bits(&t330);
												if t338.count_ones() <= 2 {
													let mut t339 = [0u32; 32];
													let mut t340 = t338;
													while t340 != 0 {
														let j = t340.trailing_zeros() as usize;
														t340 &= t340 - 1;
														let t341 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t342: u64 = t341 as u64;
														t339[j] = t342 as u32;
														t339[16 + j] = (t342 >> 32) as u32;
													}
													t337 = core::mem::transmute::<[u32; 32], R<2>>(t339);
												} else {
													let t343: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
													let t344: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
													let t345 = cat_w(lo(t343), lo(t344));
													let t346 = splat64(x0b as usize as u64) + t345;
													let t347 = cat_w(lo(t346), hi(t346));
													t337 = ib7ea59d01a9d09cb(l, lid0, t330, t347, x17);
												}
												let t348: R<2>;
												let t349 = bits(&t330);
												if t349.count_ones() <= 2 {
													let t350 = core::mem::transmute::<R<2>, [u32; 32]>(t336);
													let t351 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
													let t352 = core::mem::transmute::<R<2>, [u32; 32]>(t337);
													let mut t353 = [0u32; 32];
													let mut t354 = t349;
													while t354 != 0 {
														let j = t354.trailing_zeros() as usize;
														t354 &= t354 - 1;
														let t355 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t350[16 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, 0u32, (t351[16 + j] as u64) << 32 | t351[j] as u64, (t352[16 + j] as u64) << 32 | t352[j] as u64);
														let t356: u64 = t355;
														t353[j] = t356 as u32;
														t353[16 + j] = (t356 >> 32) as u32;
													}
													t348 = core::mem::transmute::<[u32; 32], R<2>>(t353);
												} else {
													t348 = i9746db4fcee249a6(l, lid0, t330, t336, 0u32, x16, t337);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t330[0], t348[r], x16[r])));
												let t357: R<1> = R([vandq_u32(t330[0], live[0])]);
												let t358 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t359 = ix_on(t329, t6);
											let t360 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t359, 80);
											let t361: R<2>;
											let t362 = bits(&t329);
											if t362.count_ones() <= 2 {
												let t363 = core::mem::transmute::<R<2>, [u32; 32]>(t360);
												let t364 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
												let mut t365 = [0u32; 32];
												let mut t366 = t362;
												while t366 != 0 {
													let j = t366.trailing_zeros() as usize;
													t366 &= t366 - 1;
													let t367 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t363[16 + j] as u64) << 32 | t363[j] as u64) as usize as *const u8, 0u32, x9, (t364[16 + j] as u64) << 32 | t364[j] as u64);
													let t368: u64 = t367;
													t365[j] = t368 as u32;
													t365[16 + j] = (t368 >> 32) as u32;
												}
												t361 = core::mem::transmute::<[u32; 32], R<2>>(t365);
											} else {
												t361 = ic27d7adb93d375ca(l, lid0, t329, t360, 0u32, x9, x16);
											}
											x18 = t361;
											let t369 = splat(1u32);
											let t370 = words1(t0);
											stj_u32(t329, t369, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t370[j] as usize * 200));
											let t371 = splat(x9);
											let t372 = words1(t0);
											stj_u32(t329, t371, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t372[j] as usize * 200));
											let t373 = shr64(x18, 32u64 as u32);
											let t374: R<1> = R([t373[0]]);
											let t375 = words1(t0);
											stj_u32(t329, t374, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t375[j] as usize * 200));
											let t376 = ix_on(t329, t0);
											let t377 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t376, 200);
											let t378: R<1> = R([x18[0]]);
											let t379: R<1> = R([vaddq_u32(t377[0], t378[0])]);
											let t380 = words1(t0);
											stj_u32(t329, t379, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t380[j] as usize * 200));
											live = R([vbicq_u32(live[0], t329[0])]);
										}
									}
									let t381: R<1> = R([vandq_u32(t265[0], live[0])]);
									let t382 = x9;
									x9 = x9.wrapping_add(1u32);
									t265 = R([vandq_u32(t265[0], live[0])]);
								}
							}
							let t383: R<1> = R([vandq_u32(t183[0], live[0])]);
							let t384 = x6;
							x6 = x6.wrapping_add(1u32);
							t183 = R([vandq_u32(t183[0], live[0])]);
						}
						if any(&live) {
							let t385: R<1> = R([vceqq_u32(x5[0], t25[0])]);
							let t386: R<1> = R([vandq_u32(live[0], t385[0])]);
							{
								live = R([vbicq_u32(live[0], t386[0])]);
							}
							if any(&live) {
								let t387 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t387, 80);
								let t388 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t388, 80);
								let mut t389 = live;
								loop {
									let t390: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t389 = R([vandq_u32(t389[0], t390[0])]);
									if !any(&t389) { break; }
									let t391: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t391[0], vdupq_n_s32(-1))]);
									let t392: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t393: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t394 = cat_w(lo(t392), lo(t393));
									let t395 = splat64(x0b as usize as u64) + t394;
									let t396 = cat_w(lo(t395), hi(t395));
									let t397 = i9a376e827a92c760(l, lid0, t389, t396, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t398 = splat(0i32 as u32);
									let t399: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t397[0]), vreinterpretq_s32_u32(t398[0]))]);
									let t400: R<1> = R([vandq_u32(t389[0], t399[0])]);
									{
										let t401 = splat(1u32);
										let t402: R<1> = R([vaddq_u32(x21[0], t401[0])]);
										x19 = R([vbslq_u32(t400[0], t402[0], x19[0])]);
									}
									let t403: R<1> = R([vbicq_u32(t389[0], t399[0])]);
									{
										x20 = R([vbslq_u32(t403[0], x21[0], x20[0])]);
									}
								}
								let t404 = words1(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t404[j] as usize * 200));
								let t405 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t405[j] as usize * 200));
								let t406 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t406[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i290fa16bad31cb97(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if a0 {
		let t1 = id071a1642b1af1bf(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
		t0 = R([vshrq_n_u32::<31>(t3[0])]);
	} else {
		let t4 = iefdf52573971cc77(l, lid0, live, x0, x2, x3);
		t0 = R([vshrq_n_u32::<31>(t4[0])]);
	}
	res = R([vtstq_u32(t0[0], t0[0])]);
	return res;
}

/// `drop_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2982224e5442c4f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: i32) -> R<1> {
	let mut x6: [R<1>; 65] = [Z1; 65];
	let mut x7: [R<1>; 65] = [Z1; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x8 = Z1;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = ibee5f59461fdcb3a(l, lid0, live, x0.wrapping_add((x9 as u64).wrapping_mul(80u64) as usize), x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = R([vbslq_u32(live[0], x10_0[0], x6[t4][0])]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = R([vbslq_u32(live[0], x10_4[0], x7[t5][0])]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let mut t9 = Z1;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13: R<1> = R([vcltq_u32(x6[t11][0], x7[t12][0])]);
			let t14: R<1> = R([vandq_u32(t7[0], t13[0])]);
			let mut t15: R<1> = t13;
			if any(&t14) {
				let t16: R<1> = R([vceqq_u32(x11[0], t10[0])]);
				let t17: R<1> = R([vbicq_u32(t14[0], t16[0])]);
				let mut t18: R<1> = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
					let t21: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
					let t22 = cat_w(t20, t21);
					let t23: [u32; 16] = words1(t17);
					let t24: [u32; 16] = core::array::from_fn(|j| if t23[j] != 0 { let e = words1(lo(t22))[j] / 4; assert!(e < 65); e } else { 0 });
					let t25 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t24[j] as usize * 16 + j)));
					let t26 = i5751ad9bb02075ae(l, lid0, t17, x0.wrapping_add((x12 as u64).wrapping_mul(80u64) as usize), x6[t19], x0, x11, t25);
					t18 = R([vbslq_u32(t17[0], t26[0], t18[0])]);
				}
				t15 = R([vbslq_u32(t14[0], t18[0], t15[0])]);
			}
			let t27: R<1> = R([vandq_u32(t7[0], t15[0])]);
			{
				let t28 = splat(x12);
				x11 = R([vbslq_u32(t27[0], t28[0], x11[0])]);
			}
			let t29 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t30: R<1> = R([vceqq_u32(x11[0], t10[0])]);
		let t31: R<1> = R([vandq_u32(t7[0], t30[0])]);
		{
			res = R([vbslq_u32(t31[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t31[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t7[0], live[0]), t9[0])]);
		if any(&t32) {
			let t33: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
			let t34: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
			let t35 = cat_w(t33, t34);
			let t36: [u32; 16] = words1(t32);
			let t37: [u32; 16] = core::array::from_fn(|j| if t36[j] != 0 { let e = words1(lo(t35))[j] / 4; assert!(e < 65); e } else { 0 });
			let t38 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t37[j] as usize * 16 + j)));
			let t39 = t38;
			let t40 = splat(1u32);
			let t41: R<1> = R([vaddq_u32(t38[0], t40[0])]);
			let t42: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
			let t43: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
			let t44 = cat_w(t42, t43);
			let t45: [u32; 16] = words1(t32);
			let t46: [u32; 16] = core::array::from_fn(|j| if t45[j] != 0 { let e = words1(lo(t44))[j] / 4; assert!(e < 65); e } else { 0 });
			let t47: [u32; 16] = words1(t32);
			let t48 = words1(t41);
			for j in 0..16 { if t47[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t46[j] as usize * 16 + h * 16 + j) = t48[h * 16 + j]; } } }
			x13 = t39;
			let t49 = ix_on(t32, x11);
			let t50 = ld_u8(x0.wrapping_add(64u64 as usize) as *const u8, t49, 80);
			let t51: R<1> = R([vtstq_u32(t50[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(t32[0], t51[0])]);
			let mut t53: R<1> = t51;
			if any(&t52) {
				let t54 = i8b2711e692edbda9(l, lid0, t52, x0, x11, x13);
				let t55 = ne64(t54, x2);
				t53 = R([vbslq_u32(t52[0], t55[0], t53[0])]);
			}
			let t56: R<1> = R([vandq_u32(t32[0], t53[0])]);
			if any(&t56) {
				t9 = R([vorrq_u32(t9[0], t56[0])]);
			}
			let t57: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t9[0])]);
			if any(&t57) {
				let t58 = if804f3aef80d692f(l, lid0, t57, x0, x11, x2, x13);
				let t59: R<1> = R([vandq_u32(t57[0], t58[0])]);
				if any(&t59) {
					t9 = R([vorrq_u32(t9[0], t59[0])]);
				}
				let t60: R<1> = R([vbicq_u32(vandq_u32(t57[0], live[0]), t9[0])]);
				if any(&t60) {
					if ((x3) != (((0u64) as u64 as usize as *const u8))) {
						x14 = 0u32;
						let mut t61 = t60;
						loop {
							let t62 = ix_on(t61, x11);
							let t63 = ld_u32(x0.wrapping_add(56u64 as usize) as *const u8, t62, 80);
							let t64 = splat(x14);
							let t65: R<1> = R([vcltq_u32(t64[0], t63[0])]);
							t61 = R([vandq_u32(t61[0], t65[0])]);
							if !any(&t61) { break; }
							let t66: R<1> = R([vaddq_u32(x4[0], x8[0])]);
							let t67 = splat(x14);
							let t68 = id81b0da1aaf04284(l, lid0, t61, x0, x11, x13, t67);
							let t69 = bits(&t61);
							if t69.count_ones() <= 2 {
								let t70 = core::mem::transmute::<R<1>, [u32; 16]>(t66);
								let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
								let mut t72 = t69;
								while t72 != 0 {
									let j = t72.trailing_zeros() as usize;
									t72 &= t72 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t70[j], x14, ((t71[16 + j] as u64) << 32 | t71[j] as u64) as i64);
								}
							} else {
								let t73 = splat64(x3 as usize as u64);
								let t74 = splat(x14);
								ib268247b768f5e80(l, lid0, t61, t73, t66, t74, t68);
							}
							let t75: R<1> = R([vandq_u32(t61[0], live[0])]);
							let t76 = x14;
							x14 = x14.wrapping_add(1u32);
						}
						let t77: R<1> = R([vaddq_u32(x4[0], x8[0])]);
						let t78 = splat64(x3 as usize as u64);
						let t79 = splat(x5 as u32);
						if6fcc8334666a24c(l, lid0, t60, t78, t77, t79);
					}
					let t80 = x8;
					x8 = R([vsubq_u32(x8[0], t60[0])]);
				}
			}
		}
		let t81: R<1> = R([vandq_u32(t7[0], live[0])]);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `gone_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a19a05081eed008(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1>;
	if ((x5) != (0u32)) {
		t0 = ia1f3fac478caefe0(l, lid0, live, arg0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i0da99e0a977cf0bc(l, lid0, live, arg0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `consolidate_xpasses_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a3013f4c78d2ca2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = i6531413071c4047c(l, lid0, live, t21, 24u32, t22);
		let t23: R<1> = R([vcltq_u32(t0[0], x15[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = i951cd31b1ec4a04a(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<1>;
			let t35 = bits(&t24);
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
				t34 = iafa774092d0910a3(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
				let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t29);
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(t31);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(t33);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					ic391731326a70e7b(l, lid0, t47, ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[16 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i6a932a09aea4f183(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48: R<1> = R([vbicq_u32(live[0], t23[0])]);
		if any(&t48) {
			let t49 = i155971bb4d3d76a8(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = if76647ba64daa2da(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = i62c20ef25663bf5f(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = i62c20ef25663bf5f(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65: R<1> = R([vaddq_u32(t61[0], t64[0])]);
			let t66: R<1>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 16];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = ibb398414e703c345(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				t66 = iea67eccbc5506dda(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72: R<1> = R([vmulq_u32(t65[0], t66[0])]);
			let t73: R<1> = R([vsubq_u32(t0[0], x15[0])]);
			i8c5b2236957143e1(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `wv_end_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aeafa8ebf8d091d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x5 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = i40d7fc972253f69e(l, lid0, live, x0, x5);
	let t2: R<1>;
	if ((t1) == (0u32)) {
		t2 = splat(4294967295u32);
	} else {
		let t3 = iefafc038501827ae(l, lid0, live, x0, x5, x4);
		let t4 = i45f0b33370fd0a0b(l, lid0, live, x0, t3);
		t2 = ia84cdeba6a5c086c(l, lid0, live, x1, t4);
	}
	res = t2;
	return res;
}


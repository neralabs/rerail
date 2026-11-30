//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f2539142256a337(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t22 = i99b1509467d301e2(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i99b1509467d301e2(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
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

/// `merge_ranges_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f599019a54d4b6d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t22 = i6f158967ec48fa3f(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i6f158967ec48fa3f(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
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

/// `ukl_stc_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fb008987893e92e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: R<2>, x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R([live[0], live[0]]);
	let t1 = x1 & t0;
	let t2 = splat64(x0 as usize as u64) + t1;
	let t3 = splat64(x0 as usize as u64) + x1;
	let t4 = splat(7u32);
	let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x4 = t2 - cat_w(t6, Z1);
	let t7 = addrs_w(x4, live);
	let t8 = splat64(x0 as usize as u64) + x1;
	let t9: R<1> = R([vandq_u32(t8[0], t4[0])]);
	let t10 = splat(8u32);
	x5 = R([vmulq_u32(t9[0], t10[0])]);
	x6 = iff8cac079a8055fb(l, lid0, live, x3);
	x2 = x2 & splat64(x6);
	let t11 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
	let t12: R<1> = R([x5[0]]);
	let t13 = shlv64(splat64(x6), t12);
	let t14 = !t13;
	let t15 = t11 & t14;
	let t16: R<1> = R([x5[0]]);
	let t17 = shlv64(x2, t16);
	let t18 = t15 | t17;
	sta_u64(x4, live, t18);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(x5[0], t19[0])]);
	let t21 = splat(x3);
	let t22: R<1> = R([vaddq_u32(x5[0], t21[0])]);
	let t23 = splat(64u32);
	let t24: R<1> = R([vcgtq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(t20[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		x7 = R([vsubq_u32(t23[0], x5[0])]);
		let t27 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t28: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t29 = ldj_u64(|j| (t28[j] as *const u8) as *const u8);
		let t30: R<1> = R([x7[0]]);
		let t31 = shrv64(splat64(x6), t30);
		let t32 = !t31;
		let t33 = t29 & t32;
		let t34: R<1> = R([x7[0]]);
		let t35 = shrv64(x2, t34);
		let t36 = t33 | t35;
		let t37 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t38: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64(t37, t26, t36);
	}
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802454d4e888592b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802901969627e010(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = ic32972c4114a8f9b(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t31 = [0u32; 32];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[16 + j] as u64) << 32 | t29[j] as u64, (t30[16 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[16 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 32], R<2>>(t31);
				} else {
					t27 = i611fd4470fc4c518(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t45 = [0u32; 32];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[16 + j] as u64) << 32 | t43[j] as u64, (t44[16 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[16 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

/// `cache_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d297bd6c8e7a1c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: &mut [R<1>; 4]) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t1: R<1> = R([(*x2)[t0][0]]);
		let t2 = shl64(cat_w(t1, Z1), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7: R<1> = R([veorq_u32(x0[0], t5[0])]);
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = R([t11[0]]);
	return res;
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80ebbc824f838156(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810d938260f55650(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `cache_is_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811c2976aac694ba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = iedeb92724043aa38(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `cache_commit_commit_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8123238c8c76b984(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t22 = i94de0586fcc07480(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i94de0586fcc07480(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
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

/// `ukl_ld_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814a10425bec4c3e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x5 = (x3 as *const u64).read_unaligned().wrapping_shr((x4 as u64) as u32);
	let mut t0: bool = x4 != 0u32;
	if t0 {
		t0 = x4.wrapping_add(x2.wrapping_mul(8u32)) > 64u32;
	}
	let t1: u64;
	if t0 {
		t1 = x5 | (x3.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned().wrapping_shl((64u32.wrapping_sub(x4) as u64) as u32);
	} else {
		t1 = x5;
	}
	res = t1;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i817f093a0c59cde9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 112);
	i08f10f040bc01b3c(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 112);
	res = ifcc406ae282bdf4e(l, lid0, live, t4, x1, x2);
	return res;
}

/// `kctx`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8193aa3baa35a18f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = a0;
	x1_8 = a1;
	x1_12 = a2;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `phase_sketch`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81d2782255d2106c(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x18, mut x20, mut x21] = [Z1; 3];
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = i23fa898e87babca6(l, lid0, splat(u32::MAX), a1, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i8e57f017c4174f5f(l, lid0, x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		ic51006b3beebfbb2(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x15 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x1);
	x16 = i5f24ed675e925d7d(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z1;
		let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
		if any(&t7) {
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<1>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 16];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ib8fe78b9a16cae4d(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = core::mem::transmute::<[u32; 16], R<1>>(t13);
				t10 = R([vmvnq_u32(t11[0])]);
			}
			let t16: R<1> = R([vandq_u32(t10[0], t7[0])]);
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
			x17 = 0u32;
			let t19: R<1>;
			let t20 = bits(&t7);
			let mut t21 = [0u32; 16];
			let mut t22 = t20;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x1, x15);
				t21[j] = t23;
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			x18 = t19;
			loop {
				let t24 = splat(x17);
				let t25: R<1> = R([vcltq_u32(t24[0], x18[0])]);
				let t26: R<1> = R([vandq_u32(t25[0], t7[0])]);
				if !any(&t26) { break; }
				let t27: R<2>;
				let t28 = bits(&t7);
				let mut t29 = [0u32; 32];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x1, x15, x17, x3);
					t29[j] = vgetq_lane_u32::<0>(t31[0]);
					t29[16 + j] = vgetq_lane_u32::<0>(t31[1]);
				}
				t27 = core::mem::transmute::<[u32; 32], R<2>>(t29);
				let t32 = bits(&t7);
				let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					i43fc670194d86770(l, lid0, x9, ((t33[16 + j] as u64) << 32 | t33[j] as u64) as i64, 1u64);
				}
				let t35 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x19 = 0u32;
			let t36: R<1>;
			let t37 = bits(&t7);
			let mut t38 = [0u32; 16];
			let mut t39 = t37;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x1, x16);
				t38[j] = t40;
			}
			t36 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			x20 = t36;
			loop {
				let t41 = splat(x19);
				let t42: R<1> = R([vcltq_u32(t41[0], x20[0])]);
				let t43: R<1> = R([vandq_u32(t42[0], t7[0])]);
				if !any(&t43) { break; }
				let t44: R<2>;
				let t45 = bits(&t7);
				let mut t46 = [0u32; 32];
				let mut t47 = t45;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x1, x16, x19, 1u32);
					t46[j] = vgetq_lane_u32::<0>(t48[0]);
					t46[16 + j] = vgetq_lane_u32::<0>(t48[1]);
				}
				t44 = core::mem::transmute::<[u32; 32], R<2>>(t46);
				let t49: R<1> = R([t44[0]]);
				let t50 = splat(a0);
				let t51 = splat(x3);
				let t52 = if8491bbf84a3f0c7(l, lid0, t7, a1, t50, t49, t51);
				let t53 = bits(&t7);
				let t54 = core::mem::transmute::<R<2>, [u32; 32]>(t52);
				let mut t55 = t53;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					if5c8ba4c44040527(l, lid0, x9, ((t54[16 + j] as u64) << 32 | t54[j] as u64) as i64, 1u64);
				}
				let t56 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x21 = if73bd9d42e478513(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t57 = iota(x4);
		let t58 = Z1;
		let t59: R<1> = R([vceqq_u32(t57[0], t58[0])]);
		let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
		{
			let t61 = splat(8u32);
			let t62 = i832fc4af2852afcf(l, lid0, t60, arg5, 1u32, x21, t61);
			let t63 = bits(&t60);
			if t63 != 0 {
			    let j = 31 - t63.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t62)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x22) == (4294967295u32)) {
		return;
	}
	let t64 = if73bd9d42e478513(l, lid0, x9, x1, x22, x4, x5, arg8);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t65 = iota(x4);
		let t66 = Z1;
		let t67: R<1> = R([vceqq_u32(t65[0], t66[0])]);
		let t68: R<1> = R([vandq_u32(live[0], t67[0])]);
		{
			let t69: R<1>;
			let t70 = bits(&t68);
			let mut t71 = [0u32; 16];
			let mut t72 = t70;
			while t72 != 0 {
				let j = t72.trailing_zeros() as usize;
				t72 &= t72 - 1;
				let t73 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t71[j] = t73;
			}
			t69 = core::mem::transmute::<[u32; 16], R<1>>(t71);
			let t74 = splat(8u32.wrapping_mul(x3));
			let t75: R<1> = R([vaddq_u32(t69[0], t74[0])]);
			let t76 = bits(&t68);
			let t77 = core::mem::transmute::<R<1>, [u32; 16]>(t75);
			let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
			let mut t79 = t76;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t77[j], x22, t78[j], 1u32);
			}
		}
	}
}

/// `merge_sort_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8271d1907b651ee2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i1b035fb820fbecc2(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `merge_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82c1cb90fce9c090(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t15 = i675fd771e3c8012d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21: R<1> = R([vmulq_u32(t18[0], t20[0])]);
		let t22 = id1fd849bef5655f9(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = ix_on(live, t16);
		let t24 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t23, 40);
		let t25 = ix_on(live, t16);
		let t26 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t25, 40);
		x15 = i17bf00a3e0c56580(l, lid0, live, (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, t24, t26);
		let t27 = i31094903b6b44f74(l, lid0, live, t13.as_ptr());
		let t28 = splat(t27);
		let t29: R<1> = R([vcltq_u32(t0[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			id83484e554383ba1(l, lid0, t30, t11.as_ptr(), t13.as_ptr(), x13, x10);
		}
		let t31 = i675fd771e3c8012d(l, lid0, live, t11.as_ptr());
		let t32 = ix_on(live, t16);
		let t33 = ld_u32((t31.as_ptr() as *const u8) as *const u8, t32, 184);
		let t34 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t35 = splat(t34);
		let t36: R<1> = R([vmulq_u32(t33[0], t35[0])]);
		let t37: R<1> = R([vcltq_u32(t0[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		if any(&t38) {
			let t39 = if60a7a001d938891(l, lid0, t38, t11.as_ptr(), x13);
			let t40 = bits(&t38);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t44: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i8d405efc222a9824(l, lid0, x13, t43, t44, t41[j], x10.wrapping_add(j as u32));
				}
			} else {
				i2c0476de7f451f96(l, lid0, t38, x13, t22.as_ptr() as *const u8, 0u32, t39.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
		let t45 = i675fd771e3c8012d(l, lid0, live, t11.as_ptr());
		let t46 = ix_on(live, t16);
		let t47 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t46, 184);
		let t48 = if60a7a001d938891(l, lid0, live, t11.as_ptr(), x13);
		let t49 = ix_on(live, t16);
		let t50 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t49, 200);
		let t51 = splat(1u32);
		let t52: R<1> = R([vaddq_u32(t50[0], t51[0])]);
		let t53: R<1> = R([vmulq_u32(t47[0], t52[0])]);
		let t54: R<1> = R([vcltq_u32(t0[0], t53[0])]);
		let t55: R<1> = R([vandq_u32(live[0], t54[0])]);
		if any(&t55) {
			let t56 = if60a7a001d938891(l, lid0, t55, t11.as_ptr(), x13);
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t61: *const u8 = ((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i63053bb417b59ad9(l, lid0, x13, t60, t61, t58[j], x10.wrapping_add(j as u32));
				}
			} else {
				ia43f95d1643aaaa4(l, lid0, t55, x13, t22.as_ptr() as *const u8, 0u32, t56.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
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

/// `semi_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i832ec3f553b537eb(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z1; 25];
	let [mut x26, mut x42] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = iba981afb3b278e7a(l, lid0, splat(u32::MAX), arg2);
	let t1 = i4ecaf2ebb6448d25(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let mut t4: bool = x5 != (0u64 as u64 as usize as *const u8);
	if t4 {
		t4 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	}
	x13 = t4;
	let t5 = i48bb675456ceda59(l, lid0, arg0, t0.as_ptr());
	let t6 = i48bb675456ceda59(l, lid0, arg0, t1.as_ptr());
	let t7: u32;
	if x12 {
		t7 = (t5.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t7 = 0u32;
	}
	x16 = t7;
	let mut t8: bool = x2;
	if t8 {
		let mut t9: bool = x13;
		if !t9 {
			let mut t10: bool = x12;
			if t10 {
				t10 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
			}
			t9 = t10;
		}
		t8 = t9;
	}
	let t11: u32;
	if t8 {
		t11 = (t6.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t11 = 0u32;
	}
	x17 = t11;
	let mut t12: bool = x12;
	if t12 {
		t12 = x2;
	}
	let mut t13: bool = t12;
	if t13 {
		t13 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
	}
	x18 = t13;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t14 = Z1;
	x20 = t14;
	x21 = t14;
	x22 = x6;
	loop {
		let t15 = iota(x22);
		let t16 = splat(x16);
		let t17: R<1> = R([vcltq_u32(t15[0], t16[0])]);
		if !all(&t17) { break; }
		x24 = if49125437239d744(l, lid0, splat(u32::MAX), arg0, t5.as_ptr(), t15);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x24[0], t18[0])]);
		let mut t20: R<1> = t19;
		if any(&t19) {
			let t21 = ib14b4c251137421d(l, lid0, t19, arg0, arg2, x2, x24, &mut x23);
			let t22 = splat(0i32 as u32);
			let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
			t20 = R([vbslq_u32(t19[0], t23[0], t20[0])]);
		}
		let mut t24 = Z1;
		let t25: R<1> = R([vmvnq_u32(t20[0])]);
		{
			let t26 = splat(1u32);
			t24 = R([vbslq_u32(t20[0], t26[0], t24[0])]);
		}
		{
			t24 = R([vbslq_u32(t25[0], t14[0], t24[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t24[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let mut t27 = live;
	loop {
		let t28 = iota(x22);
		let t29 = splat(x16);
		let t30: R<1> = R([vcltq_u32(t28[0], t29[0])]);
		t27 = R([vandq_u32(t27[0], t30[0])]);
		if !any(&t27) { break; }
		let t31: R<1>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let mut t33 = [0u32; 16];
			let mut t34 = t32;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i089255da15daff38(l, lid0, arg0, t5.as_ptr(), x22.wrapping_add(j as u32));
				t33[j] = vgetq_lane_u32::<0>(t35[0]);
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t33);
		} else {
			t31 = if49125437239d744(l, lid0, t27, arg0, t5.as_ptr(), t28);
		}
		x24 = t31;
		let t36 = splat(4294967295u32);
		let t37: R<1> = R([vcneq_u32(x24[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t27[0], t37[0])]);
		let mut t39: R<1> = t37;
		if any(&t38) {
			let t40 = ib14b4c251137421d(l, lid0, t38, arg0, arg2, x2, x24, &mut x23);
			let t41 = splat(0i32 as u32);
			let t42: R<1> = R([vcneq_u32(t40[0], t41[0])]);
			t39 = R([vbslq_u32(t38[0], t42[0], t39[0])]);
		}
		let mut t43 = Z1;
		let t44: R<1> = R([vandq_u32(t27[0], t39[0])]);
		let t45: R<1> = R([vbicq_u32(t27[0], t39[0])]);
		{
			let t46 = splat(1u32);
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		{
			t43 = R([vbslq_u32(t45[0], t14[0], t43[0])]);
		}
		let t47: R<1> = R([vaddq_u32(x20[0], t43[0])]);
		x20 = R([vbslq_u32(t27[0], t47[0], x20[0])]);
		let t48: R<1> = R([vandq_u32(t27[0], live[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let t49 = iota(x6);
	x25 = t49;
	let mut t50 = live;
	loop {
		let t51 = splat(x17);
		let t52: R<1> = R([vcltq_u32(x25[0], t51[0])]);
		t50 = R([vandq_u32(t50[0], t52[0])]);
		if !any(&t50) { break; }
		let mut t53 = Z1;
		let t54 = t6.as_ptr();
		let t55 = t1.as_ptr();
		let t56 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = ieb056c9903227c1d(l, lid0, t50, arg0, t54, t55, t56, x25, &mut x26);
		let t57 = splat(0i32 as u32);
		let t58: R<1> = R([vceqq_u32(x27[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(t50[0], t58[0])]);
		if any(&t59) {
			t53 = R([vorrq_u32(t53[0], t59[0])]);
		}
		let t60: R<1> = R([vbicq_u32(vandq_u32(t50[0], live[0]), t53[0])]);
		if any(&t60) {
			let t61: u32;
			if x13 {
				t61 = 1u32;
			} else {
				t61 = 0u32;
			}
			let t62 = splat(t61);
			let t63: R<1> = R([vaddq_u32(x21[0], t62[0])]);
			x21 = R([vbslq_u32(t60[0], t63[0], x21[0])]);
			if x18 {
				let t64 = id0e4e4359923a6ab(l, lid0, t60, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t57, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
				let t65: R<1> = R([vaddq_u32(x20[0], t64[0])]);
				x20 = R([vbslq_u32(t60[0], t65[0], x20[0])]);
			}
		}
		let t66: R<1> = R([vandq_u32(t50[0], live[0])]);
		let t67 = splat(x7);
		let t68: R<1> = R([vaddq_u32(x25[0], t67[0])]);
		x25 = R([vbslq_u32(t66[0], t68[0], x25[0])]);
	}
	let t69 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t69);
	let t70 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t70);
	if (((x6) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 15))) {
	} else {
		let t71: R<1> = R([vceqq_u32(t49[0], t14[0])]);
		let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
		{
			let t73: R<1>;
			if x12 {
				let t74 = splat64(x3 as usize as u64);
				t73 = i579d367207b3efc8(l, lid0, t72, t74, x20);
			} else {
				t73 = splat(4294967295u32);
			}
			let t75 = bits(&t72);
			if t75 != 0 {
			    let j = 31 - t75.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t73)[j]);
			}
			let t76: R<1>;
			if x13 {
				let t77 = splat64(x5 as usize as u64);
				t76 = i579d367207b3efc8(l, lid0, t72, t77, x21);
			} else {
				t76 = splat(4294967295u32);
			}
			let t78 = bits(&t72);
			if t78 != 0 {
			    let j = 31 - t78.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t76)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t14;
	x31 = t14;
	x32 = t14;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t79 = splat(4294967295u32);
		x35 = t79;
		let t80 = iota(x34);
		let t81 = splat(x16);
		let t82: R<1> = R([vcltq_u32(t80[0], t81[0])]);
		let mut t83 = Z1;
		let t84: R<1> = R([vmvnq_u32(t82[0])]);
		if any(&t82) {
			let t85: R<1>;
			let t86 = bits(&t82);
			if t86.count_ones() <= 2 {
				let mut t87 = [0u32; 16];
				let mut t88 = t86;
				while t88 != 0 {
					let j = t88.trailing_zeros() as usize;
					t88 &= t88 - 1;
					let t89 = i089255da15daff38(l, lid0, arg0, t5.as_ptr(), x34.wrapping_add(j as u32));
					t87[j] = vgetq_lane_u32::<0>(t89[0]);
				}
				t85 = core::mem::transmute::<[u32; 16], R<1>>(t87);
			} else {
				t85 = if49125437239d744(l, lid0, t82, arg0, t5.as_ptr(), t80);
			}
			t83 = R([vbslq_u32(t82[0], t85[0], t83[0])]);
		}
		{
			t83 = R([vbslq_u32(t84[0], t79[0], t83[0])]);
		}
		x36 = t83;
		let t90: R<1> = R([vcneq_u32(x36[0], t79[0])]);
		let mut t91 = Z1;
		let t92: R<1> = R([vmvnq_u32(t90[0])]);
		if any(&t90) {
			let t93 = ib14b4c251137421d(l, lid0, t90, arg0, arg2, x2, x36, &mut x35);
			t91 = R([vbslq_u32(t90[0], t93[0], t91[0])]);
		}
		{
			let t94 = splat(0i32 as u32);
			t91 = R([vbslq_u32(t92[0], t94[0], t91[0])]);
		}
		x37 = t91;
		let t95 = splat(0i32 as u32);
		let t96: R<1> = R([vcneq_u32(x37[0], t95[0])]);
		let mut t97 = Z1;
		let t98: R<1> = R([vmvnq_u32(t96[0])]);
		{
			let t99 = splat(1u32);
			t97 = R([vbslq_u32(t96[0], t99[0], t97[0])]);
		}
		{
			t97 = R([vbslq_u32(t98[0], t14[0], t97[0])]);
		}
		let t100 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t97, x6, x7, arg8);
		let t101 = iota(0u32);
		x38_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t101, 8);
		x38_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
		let t102: R<1> = R([vcneq_u32(x37[0], t95[0])]);
		let t103 = splat(x19);
		let t104: R<1> = R([vceqq_u32(x37[0], t103[0])]);
		let t105: R<1> = R([vandq_u32(t102[0], t104[0])]);
		let mut t106 = Z1;
		let t107: R<1> = R([vmvnq_u32(t105[0])]);
		{
			let t108 = splat(1u32);
			t106 = R([vbslq_u32(t105[0], t108[0], t106[0])]);
		}
		{
			t106 = R([vbslq_u32(t107[0], t14[0], t106[0])]);
		}
		let t109 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t106, x6, x7, arg8);
		x39_0 = ld_u32((t109.as_ptr() as *const u8) as *const u8, t101, 8);
		x39_4 = ld_u32((t109.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
		let t110: R<1> = R([vcneq_u32(x37[0], t95[0])]);
		let t111 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t112: R<1> = R([vandq_u32(t110[0], t111[0])]);
		if any(&t112) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t113 = splat(x28);
				let t114: R<1> = R([vaddq_u32(t113[0], x30[0])]);
				let t115: R<1> = R([vaddq_u32(t114[0], x38_0[0])]);
				let t116 = splat(x40);
				let t117 = i4cc3aa42911d5908(l, lid0, t112, arg0, x35, x36, t116);
				let t118 = bits(&t112);
				if t118.count_ones() <= 2 {
					let t119 = core::mem::transmute::<R<1>, [u32; 16]>(t115);
					let t120 = core::mem::transmute::<R<2>, [u32; 32]>(t117);
					let mut t121 = t118;
					while t121 != 0 {
						let j = t121.trailing_zeros() as usize;
						t121 &= t121 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t119[j], x40, ((t120[16 + j] as u64) << 32 | t120[j] as u64) as i64);
					}
				} else {
					let t122 = splat64(x3 as usize as u64);
					if2cccd7e64f25353(l, lid0, t112, t122, t115, x40, t117);
				}
				let t123 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t124 = splat(x28);
			let t125: R<1> = R([vaddq_u32(t124[0], x30[0])]);
			let t126: R<1> = R([vaddq_u32(t125[0], x38_0[0])]);
			let t127 = bits(&t112);
			if t127.count_ones() <= 2 {
				let t128 = core::mem::transmute::<R<1>, [u32; 16]>(t126);
				let t129 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
				let mut t130 = t127;
				while t130 != 0 {
					let j = t130.trailing_zeros() as usize;
					t130 &= t130 - 1;
					ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x3, t128[j], t129[j] as i32);
				}
			} else {
				let t131 = splat64(x3 as usize as u64);
				i32ca016f1705c17e(l, lid0, t112, t131, t126, x37);
			}
		}
		let t132: R<1> = R([vcneq_u32(x37[0], t95[0])]);
		let t133 = splat(x19);
		let t134: R<1> = R([vceqq_u32(x37[0], t133[0])]);
		let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
		if any(&t135) {
			let t136: R<1> = R([vaddq_u32(x31[0], x39_0[0])]);
			let t137 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t138 = i4cc3aa42911d5908(l, lid0, t135, arg0, x35, x36, t137);
			let t139 = bits(&t135);
			if t139.count_ones() <= 2 {
				let t140 = core::mem::transmute::<R<1>, [u32; 16]>(t136);
				let t141 = core::mem::transmute::<R<2>, [u32; 32]>(t138);
				let mut t142 = t139;
				while t142 != 0 {
					let j = t142.trailing_zeros() as usize;
					t142 &= t142 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x4, t140[j], ((t141[16 + j] as u64) << 32 | t141[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, t135, x4, t136, t138);
			}
		}
		x30 = R([vaddq_u32(x30[0], x38_4[0])]);
		x31 = R([vaddq_u32(x31[0], x39_4[0])]);
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		if !(x41 < x17) { break; }
		x42 = splat64(0i64 as u64);
		let t143 = iota(x6.wrapping_add(x41));
		let t144 = splat(u32::MAX);
		let t145 = t6.as_ptr();
		let t146 = t1.as_ptr();
		let t147 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = ieb056c9903227c1d(l, lid0, t144, arg0, t145, t146, t147, t143, &mut x42);
		let t148 = splat(1i32 as u32);
		let t149: R<1> = R([vceqq_u32(x43[0], t148[0])]);
		let t150: R<1> = R([vshrq_n_u32::<31>(t149[0])]);
		let t151 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t152: R<1> = R([vcneq_u32(t150[0], t151[0])]);
		let mut t153 = Z1;
		let t154: R<1> = R([vmvnq_u32(t152[0])]);
		{
			t153 = R([vbslq_u32(t152[0], t148[0], t153[0])]);
		}
		{
			let t155 = splat((-1i32) as u32);
			t153 = R([vbslq_u32(t154[0], t155[0], t153[0])]);
		}
		x44 = t153;
		let t156 = splat(0i32 as u32);
		let t157: R<1> = R([vcneq_u32(x43[0], t156[0])]);
		let t158: R<1> = R([vandq_u32(vdupq_n_u32(if x18 { u32::MAX } else { 0 }), t157[0])]);
		let mut t159 = Z1;
		let t160: R<1> = R([vmvnq_u32(t158[0])]);
		if any(&t158) {
			let t161 = i163a99885ead22b1(l, lid0, t158, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
			t159 = R([vbslq_u32(t158[0], t161[0], t159[0])]);
		}
		{
			t159 = R([vbslq_u32(t160[0], t14[0], t159[0])]);
		}
		x45 = t159;
		let t162: R<1> = R([vcneq_u32(x43[0], t156[0])]);
		let t163: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t162[0])]);
		let mut t164 = Z1;
		let t165: R<1> = R([vmvnq_u32(t163[0])]);
		{
			let t166 = splat(1u32);
			t164 = R([vbslq_u32(t163[0], t166[0], t164[0])]);
		}
		{
			t164 = R([vbslq_u32(t165[0], t14[0], t164[0])]);
		}
		let t167 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t164, x6, x7, arg8);
		let t168 = iota(0u32);
		x46_0 = ld_u32((t167.as_ptr() as *const u8) as *const u8, t168, 8);
		x46_4 = ld_u32((t167.as_ptr() as *const u8).wrapping_add(4) as *const u8, t168, 8);
		let t169 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t169.as_ptr() as *const u8) as *const u8, t168, 8);
		x47_4 = ld_u32((t169.as_ptr() as *const u8).wrapping_add(4) as *const u8, t168, 8);
		let t170 = splat(x19);
		let t171: R<1> = R([vceqq_u32(x44[0], t170[0])]);
		let mut t172 = Z1;
		let t173: R<1> = R([vmvnq_u32(t171[0])]);
		{
			t172 = R([vbslq_u32(t171[0], x45[0], t172[0])]);
		}
		{
			t172 = R([vbslq_u32(t173[0], t14[0], t172[0])]);
		}
		let t174 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t172, x6, x7, arg8);
		x48_0 = ld_u32((t174.as_ptr() as *const u8) as *const u8, t168, 8);
		x48_4 = ld_u32((t174.as_ptr() as *const u8).wrapping_add(4) as *const u8, t168, 8);
		let t175: R<1> = R([vcneq_u32(x43[0], t156[0])]);
		let t176: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t175[0])]);
		let t177 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t178: R<1> = R([vandq_u32(t176[0], t177[0])]);
		{
			let t179 = splat(x29);
			let t180: R<1> = R([vaddq_u32(t179[0], x32[0])]);
			let t181: R<1> = R([vaddq_u32(t180[0], x46_0[0])]);
			let t182 = bits(&t178);
			if t182.count_ones() <= 2 {
				let t183 = core::mem::transmute::<R<1>, [u32; 16]>(t181);
				let t184 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
				let mut t185 = t182;
				while t185 != 0 {
					let j = t185.trailing_zeros() as usize;
					t185 &= t185 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x5, t183[j], 0u32, ((t184[16 + j] as u64) << 32 | t184[j] as u64) as i64);
				}
			} else {
				let t186 = splat64(x5 as usize as u64);
				if2cccd7e64f25353(l, lid0, t178, t186, t181, 0u32, x42);
			}
			let t187 = splat(x29);
			let t188: R<1> = R([vaddq_u32(t187[0], x32[0])]);
			let t189: R<1> = R([vaddq_u32(t188[0], x46_0[0])]);
			let t190 = bits(&t178);
			if t190.count_ones() <= 2 {
				let t191 = core::mem::transmute::<R<1>, [u32; 16]>(t189);
				let t192 = core::mem::transmute::<R<1>, [u32; 16]>(x43);
				let mut t193 = t190;
				while t193 != 0 {
					let j = t193.trailing_zeros() as usize;
					t193 &= t193 - 1;
					ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x5, t191[j], t192[j] as i32);
				}
			} else {
				let t194 = splat64(x5 as usize as u64);
				i32ca016f1705c17e(l, lid0, t178, t194, t189, x43);
			}
		}
		let t195: R<1> = R([vcneq_u32(x45[0], t14[0])]);
		if any(&t195) {
			let t196: *const u8;
			if ((x28) != (4294967295u32)) {
				t196 = x3;
			} else {
				t196 = 0u64 as u64 as usize as *const u8;
			}
			let t197 = splat(x28);
			let t198: R<1> = R([vaddq_u32(t197[0], x30[0])]);
			let t199: R<1> = R([vaddq_u32(t198[0], x47_0[0])]);
			let t200: R<1> = R([vaddq_u32(x31[0], x48_0[0])]);
			let t201 = i163a99885ead22b1(l, lid0, t195, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t196, t199, x4, t200, x19);
		}
		x32 = R([vaddq_u32(x32[0], x46_4[0])]);
		x30 = R([vaddq_u32(x30[0], x47_4[0])]);
		x31 = R([vaddq_u32(x31[0], x48_4[0])]);
		x41 = x41.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 15))) {
	} else {
		let t202: R<1> = R([vceqq_u32(t49[0], t14[0])]);
		let t203: R<1> = R([vandq_u32(live[0], t202[0])]);
		{
			let t204: R<1>;
			let t205 = bits(&t203);
			let t206 = core::mem::transmute::<R<1>, [u32; 16]>(x31);
			let mut t207 = [0u32; 16];
			let mut t208 = t205;
			while t208 != 0 {
				let j = t208.trailing_zeros() as usize;
				t208 &= t208 - 1;
				let t209 = i9bd58a46392f8eaa(l, lid0, x4, t206[j]);
				t207[j] = t209;
			}
			t204 = core::mem::transmute::<[u32; 16], R<1>>(t207);
		}
	}
}

/// `claim`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i832fc4af2852afcf(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1> = R([vaddq_u32(x5[0], x3[0])]);
		let t3 = splat(1u32);
		let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
		let t5: R<1> = R([vsubq_u32(x3[0], t3[0])]);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		x6 = R([vandq_u32(t4[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t7, Z1) + cat_w(t8, Z1);
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15: R<1> = R([vaddq_u32(x6[0], x2[0])]);
			x7 = i1b5328221757a009(l, lid0, t14, x4, x5, t15);
			let t16: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
			{
				res = R([vbslq_u32(t17[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			let t18: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t18) {
				x5 = x7;
			}
		}
		let t19: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `replaced_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i838c7c4559d7c363(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x8 = [[0u8; 112]; 16];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x14] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x3);
	let t1 = i4fd22e2028110f7e(l, lid0, live, x2, t0);
	let t2 = splat(0i32 as u32);
	let t3: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<2>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 32];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
				let t11: u64 = t10 as u64;
				t8[j] = t11 as u32;
				t8[16 + j] = (t11 >> 32) as u32;
			}
			t6 = core::mem::transmute::<[u32; 32], R<2>>(t8);
		} else {
			let t12 = Z1;
			t6 = i50324dceb910903e(l, lid0, live, x2, t0, t12);
		}
		let t13 = i65d377a3920645a7(l, lid0, live, arg0, x1, 0u32, t6);
		let t14 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t14[j] != 0 { core::ptr::copy(((t13.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		x9 = id79adc32ab226b29(l, lid0, live, x8.as_mut_ptr() as *const u8, 0u32);
		let mut t15 = live;
		loop {
			let t16 = splat(4294967295u32);
			let t17: R<1> = R([vcneq_u32(x9[0], t16[0])]);
			t15 = R([vandq_u32(t15[0], t17[0])]);
			if !any(&t15) { break; }
			let t18 = i6f360ce469673ba0(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
			{
				let t20 = Z1;
				res = R([vbslq_u32(t19[0], t20[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t21: R<1> = R([vandq_u32(t15[0], live[0])]);
			x9 = id79adc32ab226b29(l, lid0, t21, x8.as_mut_ptr() as *const u8, 0u32);
			t15 = R([vandq_u32(t15[0], live[0])]);
		}
		if any(&live) {
			let t22 = Z1;
			x10 = t22;
			if ((x5) > (0u32)) {
				let t23: R<2>;
				let t24 = bits(&live);
				if t24.count_ones() <= 2 {
					let mut t25 = [0u32; 32];
					let mut t26 = t24;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
						let t28: u64 = t27 as u64;
						t25[j] = t28 as u32;
						t25[16 + j] = (t28 >> 32) as u32;
					}
					t23 = core::mem::transmute::<[u32; 32], R<2>>(t25);
				} else {
					t23 = i50324dceb910903e(l, lid0, live, x2, t0, t22);
				}
				let t29 = i65d377a3920645a7(l, lid0, live, arg0, x1, 0u32, t23);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t30[j] != 0 { core::ptr::copy(((t29.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				x11 = id79adc32ab226b29(l, lid0, live, x8.as_mut_ptr() as *const u8, 0u32);
				let mut t31 = live;
				loop {
					let t32 = splat(4294967295u32);
					let t33: R<1> = R([vcneq_u32(x11[0], t32[0])]);
					t31 = R([vandq_u32(t31[0], t33[0])]);
					if !any(&t31) { break; }
					let t34 = i6f360ce469673ba0(l, lid0, t31, arg0, x1, x11, x2, x3, x5);
					let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
					if any(&t35) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t36: R<1> = R([vaddq_u32(x7[0], x10[0])]);
								let t37 = splat(x1);
								let t38 = splat(x12);
								let t39 = iddf65cd1658678f6(l, lid0, t35, arg0, t37, x11, t38);
								let t40 = bits(&t35);
								if t40.count_ones() <= 2 {
									let t41 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
									let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
									let mut t43 = t40;
									while t43 != 0 {
										let j = t43.trailing_zeros() as usize;
										t43 &= t43 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t41[j], x12, ((t42[16 + j] as u64) << 32 | t42[j] as u64) as i64);
									}
								} else {
									let t44 = splat64(x6 as usize as u64);
									iafb49baa218721ba(l, lid0, t35, t44, t36, x12, t39);
								}
								let t45 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t46: R<1> = R([vaddq_u32(x7[0], x10[0])]);
							let t47 = bits(&t35);
							if t47.count_ones() <= 2 {
								let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
								let mut t49 = t47;
								while t49 != 0 {
									let j = t49.trailing_zeros() as usize;
									t49 &= t49 - 1;
									ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t48[j], -1i32);
								}
							} else {
								let t50 = splat64(x6 as usize as u64);
								let t51 = splat((-1i32) as u32);
								i32ca016f1705c17e(l, lid0, t35, t50, t46, t51);
							}
						}
						let t52 = x10;
						x10 = R([vsubq_u32(x10[0], t35[0])]);
					}
					let t53: R<1> = R([vandq_u32(t31[0], live[0])]);
					x11 = id79adc32ab226b29(l, lid0, t53, x8.as_mut_ptr() as *const u8, 0u32);
				}
			} else {
				x13 = 0u32;
				let t54: R<1>;
				let t55 = bits(&live);
				if t55.count_ones() <= 2 {
					let mut t56 = [0u32; 16];
					let mut t57 = t55;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i6619cdf7bed41e78(l, lid0, splat(u32::MAX), arg0, x1);
						t56[j] = t58;
					}
					t54 = core::mem::transmute::<[u32; 16], R<1>>(t56);
				} else {
					let t59 = i6619cdf7bed41e78(l, lid0, live, arg0, x1);
					t54 = splat(t59);
				}
				x14 = t54;
				loop {
					let t60 = splat(x13);
					let t61: R<1> = R([vcltq_u32(t60[0], x14[0])]);
					let t62: R<1> = R([vandq_u32(t61[0], live[0])]);
					if !any(&t62) { break; }
					let t63 = i22823a5c67be5cdd(l, lid0, live, arg0, x1, x13);
					let t64: R<1> = R([vandq_u32(live[0], t63[0])]);
					{
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t65: R<1> = R([vaddq_u32(x7[0], x10[0])]);
								let t66 = i8eac5bc2a490a78f(l, lid0, t64, arg0, x1, x13, x15);
								let t67 = bits(&t64);
								if t67.count_ones() <= 2 {
									let t68 = core::mem::transmute::<R<1>, [u32; 16]>(t65);
									let t69 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
									let mut t70 = t67;
									while t70 != 0 {
										let j = t70.trailing_zeros() as usize;
										t70 &= t70 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t68[j], x15, ((t69[16 + j] as u64) << 32 | t69[j] as u64) as i64);
									}
								} else {
									let t71 = splat64(x6 as usize as u64);
									iafb49baa218721ba(l, lid0, t64, t71, t65, x15, t66);
								}
								let t72 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t73: R<1> = R([vaddq_u32(x7[0], x10[0])]);
							let t74 = bits(&t64);
							if t74.count_ones() <= 2 {
								let t75 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
								let mut t76 = t74;
								while t76 != 0 {
									let j = t76.trailing_zeros() as usize;
									t76 &= t76 - 1;
									ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t75[j], -1i32);
								}
							} else {
								let t77 = splat64(x6 as usize as u64);
								let t78 = splat((-1i32) as u32);
								i32ca016f1705c17e(l, lid0, t64, t77, t73, t78);
							}
						}
						let t79 = x10;
						x10 = R([vsubq_u32(x10[0], t64[0])]);
					}
					let t80 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t81: R<1> = R([vaddq_u32(x7[0], x10[0])]);
					let t82: R<2>;
					let t83 = bits(&live);
					if t83.count_ones() <= 2 {
						let mut t84 = [0u32; 32];
						let mut t85 = t83;
						while t85 != 0 {
							let j = t85.trailing_zeros() as usize;
							t85 &= t85 - 1;
							let t86 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x16);
							let t87: u64 = t86 as u64;
							t84[j] = t87 as u32;
							t84[16 + j] = (t87 >> 32) as u32;
						}
						t82 = core::mem::transmute::<[u32; 32], R<2>>(t84);
					} else {
						let t88 = splat(x16);
						t82 = i50324dceb910903e(l, lid0, live, x2, t0, t88);
					}
					let t89 = bits(&live);
					if t89.count_ones() <= 2 {
						let t90 = core::mem::transmute::<R<1>, [u32; 16]>(t81);
						let t91 = core::mem::transmute::<R<2>, [u32; 32]>(t82);
						let mut t92 = t89;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t90[j], x16, ((t91[16 + j] as u64) << 32 | t91[j] as u64) as i64);
						}
					} else {
						let t93 = splat64(x6 as usize as u64);
						iafb49baa218721ba(l, lid0, live, t93, t81, x16, t82);
					}
					let t94 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t95: R<1> = R([vaddq_u32(x7[0], x10[0])]);
				let t96 = bits(&live);
				if t96.count_ones() <= 2 {
					let t97 = core::mem::transmute::<R<1>, [u32; 16]>(t95);
					let mut t98 = t96;
					while t98 != 0 {
						let j = t98.trailing_zeros() as usize;
						t98 &= t98 - 1;
						ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t97[j], 1i32);
					}
				} else {
					let t99 = splat64(x6 as usize as u64);
					let t100 = splat(1i32 as u32);
					i32ca016f1705c17e(l, lid0, live, t99, t95, t100);
				}
			}
			let t101 = splat(1u32);
			let t102: R<1> = R([vaddq_u32(x10[0], t101[0])]);
			res = R([vbslq_u32(live[0], t102[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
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

/// `k0_args`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84663a88f7aa8339(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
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
	x7 = i01db6121af90ccc3(l, lid0, live, t5, x4);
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
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i44cc0483fd77e7fd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			let t16: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
			let t17: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = i84ba200539be6069(l, lid0, t6, t20, x7);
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
			let t29 = bits(&t23);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
				let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t28);
				let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t35 = t29;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t30[16 + j] as u64) << 32 | t30[j] as u64) as i64, ((t31[j] as usize).wrapping_mul(1) as u64) as i64, ((t32[16 + j] as u64) << 32 | t32[j] as u64) as i64, (-1i32) as i64, ((t33[16 + j] as u64) << 32 | t33[j] as u64) as i64, ((t34[j] as usize).wrapping_mul(1) as u64) as i64);
				}
			} else {
				let t36 = cat_w(lo(x2), Z1);
				let t37 = cat_w(lo(x7), Z1);
				i0f063624a8c4b0a8(l, lid0, t23, x1b, x1i, 2u32, t25, t36, t26, (-1i32) as i64, t28, t37);
			}
			let mut t38 = t23;
			loop {
				x8 = ifb4c01a0ea2588d4(l, lid0, t38, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t39: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
				{
					res = R([vbslq_u32(t40[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t40[0])]);
				}
				t38 = R([vandq_u32(t38[0], live[0])]);
				if any(&t38) {
					let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t38 = R([vandq_u32(t38[0], t41[0])]);
				}
				if !any(&t38) { break; }
			}
		}
		let t42: R<1> = R([vandq_u32(t6[0], live[0])]);
		let t43: R<1>;
		let t44 = bits(&t42);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t47 = [0u32; 16];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t45[j], t46[j]);
				t47[j] = vgetq_lane_u32::<0>(t49[0]);
			}
			t43 = core::mem::transmute::<[u32; 16], R<1>>(t47);
		} else {
			let t50: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
			let t51: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
			let t52 = cat_w(lo(t50), lo(t51));
			let t53 = splat64(x0b as usize as u64) + t52;
			let t54 = cat_w(lo(t53), hi(t53));
			t43 = i9aa1d53949db50ef(l, lid0, t42, t54, x4, x7);
		}
		x7 = R([vbslq_u32(t42[0], t43[0], x7[0])]);
		t6 = R([vandq_u32(t6[0], live[0])]);
	}
	if any(&live) {
		let t55 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t55[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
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

/// `merge_digests_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84e20a6b1f937570(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `k0_doc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i850d01b020f3be37(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 168] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8 = i3ccf0fb077a7a3b2(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t5, x2);
	res = (t8.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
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

/// `order_passes_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85e4018073360878(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t22 = i9a603481e8dcc4d6(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i9a603481e8dcc4d6(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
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

/// `consolidate_sketch_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86ea6c8de539bc1f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i9358ee3d391b3bc3(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i81d2782255d2106c(l, lid0, t15.as_ptr(), x17, t18, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `phase_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i871fb3d55e6cc4d8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = i5d1e6755a9f85b05(l, lid0, live, x2);
		x5 = iae1f517d99912b43(l, lid0, live, x2, t0);
		let t1 = i5f24ed675e925d7d(l, lid0, live, x2);
		x6 = iae1f517d99912b43(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x2);
		let t3 = iae1f517d99912b43(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(48u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t4 = i31094903b6b44f74(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t4 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t5: u32;
	if ((x4) == (0u32)) {
		t5 = i2d18f17336e42db6(l, lid0, live, a1, a2, x5.wrapping_add(x6));
	} else {
		t5 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t5 as u64);
}

/// `merge_rowsout_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8720513c2ba2b25c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t22 = i8d063044b1ad055b(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i8d063044b1ad055b(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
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

/// `consolidate_ranks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i873b49a79c09ccb1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t22 = i972e908a6ebbc8cc(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i972e908a6ebbc8cc(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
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

/// `src_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i888d1507059e05f6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i831f1dd950df02ec(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = i677c6e072c383a2f(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], x3[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], x3[0])]);
	{
		let t6 = splat((-1i32) as u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(1i32 as u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89862a7674892ff4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, x2);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x5 = id5fca817e27ac488(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = i021962cfc8765814(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x4[0])]);
	let t4 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t14 = [0u32; 32];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ibda2be0d5585d43e(l, lid0, ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t9 = ib940b9b5d8b706a0(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	{
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x7[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `ix_ordered`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a6d629d79eb7252(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = icef0c0fa5b07427b(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z1;
	res = R([vcneq_u32(t4[0], t5[0])]);
	return res;
}

/// `consolidate_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a736af0189a1ff8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a825e8e26862416(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z1; 4];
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
		let t3 = splat64(x0 as usize as u64);
		let t4 = i31d82b423585544f(l, lid0, t0, t3, x3);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		x4_32 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(32) as *const u8, t6, 64);
		let t7 = ix_on(t0, t5);
		x4_36 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(36) as *const u8, t7, 64);
		let t8 = ix_on(t0, t5);
		x4_40 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(40) as *const u8, t8, 64);
		let t9: R<1> = R([vcgeq_u32(x2[0], x4_32[0])]);
		let t10: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			let t11: R<1> = R([vcltq_u32(x2[0], x4_36[0])]);
			let mut t12 = Z1;
			let t13: R<1> = R([vandq_u32(t10[0], t11[0])]);
			let t14: R<1> = R([vbicq_u32(t10[0], t11[0])]);
			{
				t12 = R([vbslq_u32(t13[0], x3[0], t12[0])]);
			}
			{
				t12 = R([vbslq_u32(t14[0], t1[0], t12[0])]);
			}
			res = R([vbslq_u32(t10[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t15) {
			x3 = x4_40;
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_unzigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b094cc3a77ea835(l: &Launch, lid0: u32, x0: u64) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `layer_index_on`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b1a6ccce6a20687(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 112u32;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(x2 as u64);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64(8i64 as u64);
	let t7 = splat64(((x2 & (!7u32)) as i64) as u64) + t6;
	x3 = R([t7[0]]);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = t9 + splat64(36u64);
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		let t12 = splat(x4);
		let t13: R<1> = R([vcltq_u32(t12[0], x5[0])]);
		t11 = R([vandq_u32(t11[0], t13[0])]);
		if !any(&t11) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: R<1> = R([x3[0]]);
		let t17 = t15 + cat_w(t16, Z1);
		x6 = t17 + splat64(x4.wrapping_mul(120u32) as u64);
		let t18 = addrs_w(x6, t11);
		let t19 = x6 + splat64(0u64);
		let t20: [usize; 16] = core::array::from_fn(|j| t18[j].wrapping_add(0u64 as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
		let t24 = x6 + splat64(4u64);
		let t25: [usize; 16] = core::array::from_fn(|j| t18[j].wrapping_add(4u64 as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
		let t30 = x6 + splat64(8u64);
		let t31: [usize; 16] = core::array::from_fn(|j| t18[j].wrapping_add(8u64 as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33: R<1> = R([vceqq_u32(t32[0], x1[0])]);
		let t34: R<1> = R([vandq_u32(t29[0], t33[0])]);
		let t35: R<1> = R([vandq_u32(t11[0], t34[0])]);
		{
			let t36 = splat(x4);
			res = R([vbslq_u32(t35[0], t36[0], res[0])]);
			live = R([vbicq_u32(live[0], t35[0])]);
		}
		let t37: R<1> = R([vandq_u32(t11[0], live[0])]);
		let t38 = x4;
		x4 = x4.wrapping_add(1u32);
		t11 = R([vandq_u32(t11[0], live[0])]);
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t39[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b1d068e472eaaf5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>);
	return res;
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b95d107efad8ea8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = ic79e5f9823173c29(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

/// `rr_leaf`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c74771390034355(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ibfe5968a097745a0(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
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
				let t8 = i83c2795d7adc6a05(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = i83c2795d7adc6a05(l, lid0, t2, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		}
		let t9 = splat(4294967295u32);
		let t10: R<1> = R([vceqq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `merge_places_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c7ca904b3145032(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7c59c0dbdd9200f0(l, lid0, live, t0.as_ptr());
		let t7 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t8 = i3587e9efd9ca59e9(l, lid0, live, t5, (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
		let t9 = i7c59c0dbdd9200f0(l, lid0, live, t0.as_ptr());
		let t10 = if5998b2119306dbb(l, lid0, live, t0.as_ptr(), x8);
		let t11: u32 = (t9.as_ptr() as *const u32).read_unaligned().wrapping_mul((t10.as_ptr().wrapping_add(196usize) as *const u32).read_unaligned().wrapping_add(1u32));
		t4 = i3587e9efd9ca59e9(l, lid0, live, t8, t11);
	}
	res = t4;
	return res;
}

/// `merge_rowsout_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d063044b1ad055b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7c59c0dbdd9200f0(l, lid0, live, t0.as_ptr());
		let t7 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5, (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}


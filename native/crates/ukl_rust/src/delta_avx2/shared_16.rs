//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_args`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5b36a882439928b(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i8eecae6bb3aff9a3(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i6a517830a1071330(l, lid0, t0, &mut (*x0), x7);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = R([vsubq_u32(x6[0], t7[0])]);
			let t10 = sx64(t9);
			let t11 = bits(&t7);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[21]);
				let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
				let t15 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t17 = t11;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as i64, ((t13[j] as usize).wrapping_mul(1) as u64) as i64, ((t14[8 + j] as u64) << 32 | t14[j] as u64) as i64, (-1i32) as i64, ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64, ((t16[j] as usize).wrapping_mul(1) as u64) as i64);
				}
			} else {
				let t18 = cat_w(lo(x2), Z1);
				let t19 = cat_w(lo(x7), Z1);
				i0e6e5d808e3990d6(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t18, t8, (-1i32) as i64, t10, t19);
			}
			let mut t20 = t7;
			loop {
				x8 = i6248a0e54fb93eb8(l, lid0, t20, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t21: R<1> = R([vcneq_u32(x8[0], t1[0])]);
				let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
				{
					res = R([vbslq_u32(t22[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t22[0])]);
				}
				t20 = R([vandq_u32(t20[0], live[0])]);
				if any(&t20) {
					let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t20 = R([vandq_u32(t20[0], t23[0])]);
				}
				if !any(&t20) { break; }
			}
		}
		let t24: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t25 = i76e260b73685eb2f(l, lid0, t24, &mut (*x0), x4, x7);
		x7 = R([vbslq_u32(t24[0], t25[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t26 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t26[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_segments_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5cbc43d45a0dfd8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i11cff90ecba970d6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i11cff90ecba970d6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_vput`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `refs_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic655205f4cd1e91a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(0usize), 30u32);
	}
}

/// `rr_nodes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c76029baab2bd9(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(32usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c85442021b11c9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = idc7d0578fbe271c7(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t13[0], t14[0], x8[0])]);
		let t15: R<1> = R([vcneq_u32(t14[0], t0[0])]);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vcneq_u32(x8[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		t13 = R([vandq_u32(t13[0], t18[0])]);
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21: R<1> = R([vcltq_u32(t20[0], x8[0])]);
			t19 = R([vandq_u32(t19[0], t21[0])]);
			if !any(&t19) { break; }
			let t22: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t23 = splat(x3);
			let t24: R<1> = R([vaddq_u32(t23[0], x4[0])]);
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t28 = splat(255u32);
			let t29: R<1> = R([vandq_u32(t27[0], t28[0])]);
			let t30: R<1> = R([vcneq_u32(t26[0], t29[0])]);
			let t31: R<1> = R([vorrq_u32(t22[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], t19[0])]);
			if any(&t32) {
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t19[0], t33[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t34: R<1> = R([vandq_u32(t19[0], live[0])]);
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t34[0])]);
			t19 = R([vandq_u32(t19[0], live[0])]);
		}
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t37: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t38: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t39: R<1> = R([vandq_u32(t37[0], t38[0])]);
		res = R([vbslq_u32(live[0], t39[0], res[0])]);
		return res;
	}
	res
}

/// `parts_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `rel_continue_far`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a97ec65ebd02c0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(x4);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = splat(x2);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words1(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17: R<1> = R([vorrq_u32(t15[0], t16[0])]);
	let t18 = words1(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `drop_parts_drop_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b9d6ba740827b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic827996828c2f257(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = i401d7a93a3995089(l, lid0, live, x0, x3);
		x4_32 = (t1.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t1.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t1.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		if ((x2) >= (x4_32)) {
			let t2: u32;
			if ((x2) < (x4_36)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_40;
	}
	res = 4294967295u32;
	return res;
}

/// `l9_check_l9_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8cda3688995a93c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `drop_part`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8f3ea8f6891619e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: i32) -> R<1> {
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
		let t0 = iff29e01f8c7d96a0(l, lid0, live, x0.wrapping_add((x9 as u64).wrapping_mul(64u64) as usize), x2);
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
					let t23: [u32; 8] = words1(t17);
					let t24: [u32; 8] = core::array::from_fn(|j| if t23[j] != 0 { let e = words1(lo(t22))[j] / 4; assert!(e < 65); e } else { 0 });
					let t25 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t24[j] as usize * 8 + j)));
					let t26 = i0795a6e92a798c63(l, lid0, t17, x0.wrapping_add((x12 as u64).wrapping_mul(64u64) as usize), x6[t19], x0, x11, t25);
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
			let t36: [u32; 8] = words1(t32);
			let t37: [u32; 8] = core::array::from_fn(|j| if t36[j] != 0 { let e = words1(lo(t35))[j] / 4; assert!(e < 65); e } else { 0 });
			let t38 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t37[j] as usize * 8 + j)));
			let t39 = t38;
			let t40 = splat(1u32);
			let t41: R<1> = R([vaddq_u32(t38[0], t40[0])]);
			let t42: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
			let t43: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
			let t44 = cat_w(t42, t43);
			let t45: [u32; 8] = words1(t32);
			let t46: [u32; 8] = core::array::from_fn(|j| if t45[j] != 0 { let e = words1(lo(t44))[j] / 4; assert!(e < 65); e } else { 0 });
			let t47: [u32; 8] = words1(t32);
			let t48 = words1(t41);
			for j in 0..8 { if t47[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t46[j] as usize * 8 + h * 8 + j) = t48[h * 8 + j]; } } }
			x13 = t39;
			let t49 = i05b064b23d6287f6(l, lid0, t32, x0, x11, x2, x13);
			let t50: R<1> = R([vandq_u32(t32[0], t49[0])]);
			if any(&t50) {
				t9 = R([vorrq_u32(t9[0], t50[0])]);
			}
			let t51: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t9[0])]);
			if any(&t51) {
				if ((x3) != (((0u64) as u64 as usize as *const u8))) {
					x14 = 0u32;
					let mut t52 = t51;
					loop {
						let t53 = ix_on(t52, x11);
						let t54 = ld_u32(x0.wrapping_add(44u64 as usize) as *const u8, t53, 64);
						let t55 = splat(x14);
						let t56: R<1> = R([vcltq_u32(t55[0], t54[0])]);
						t52 = R([vandq_u32(t52[0], t56[0])]);
						if !any(&t52) { break; }
						let t57: R<1> = R([vaddq_u32(x4[0], x8[0])]);
						let t58 = splat(x14);
						let t59 = i92d6e58a580f7487(l, lid0, t52, x0, x11, x13, t58);
						let t60 = bits(&t52);
						if t60.count_ones() <= 2 {
							let t61 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
							let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
							let mut t63 = t60;
							while t63 != 0 {
								let j = t63.trailing_zeros() as usize;
								t63 &= t63 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t61[j], x14, ((t62[8 + j] as u64) << 32 | t62[j] as u64) as i64);
							}
						} else {
							let t64 = splat64(x3 as usize as u64);
							if2cccd7e64f25353(l, lid0, t52, t64, t57, x14, t59);
						}
						let t65: R<1> = R([vandq_u32(t52[0], live[0])]);
						let t66 = x14;
						x14 = x14.wrapping_add(1u32);
					}
					let t67: R<1> = R([vaddq_u32(x4[0], x8[0])]);
					let t68 = bits(&t51);
					if t68.count_ones() <= 2 {
						let t69 = core::mem::transmute::<R<1>, [u32; 8]>(t67);
						let mut t70 = t68;
						while t70 != 0 {
							let j = t70.trailing_zeros() as usize;
							t70 &= t70 - 1;
							ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x3, t69[j], x5);
						}
					} else {
						let t71 = splat64(x3 as usize as u64);
						let t72 = splat(x5 as u32);
						i32ca016f1705c17e(l, lid0, t51, t71, t67, t72);
					}
				}
				let t73 = x8;
				x8 = R([vsubq_u32(x8[0], t51[0])]);
			}
		}
		let t74: R<1> = R([vandq_u32(t7[0], live[0])]);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b2a2b6cf15b18b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `refs_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c5ec104d5cbdcc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_stats_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica55068f7890c5cc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((0i32) != 0) {
		res = 0u32;
		return res;
	}
	let t0 = i770c2eec7078d30e(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i44d0312f3f0ca9ca(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
		let t6 = i3d894787257a3a37(l, lid0, live, x8, t5);
		t4 = i98854e79d964f87d(l, lid0, live, t6.as_ptr());
	}
	res = t4;
	return res;
}

/// `kill_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica97e196d42c3aff(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
			} else {
				t14 = i2c6b2c14cad040fb(l, lid0, t12, x0, x6, t0);
			}
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t22: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t23 = splat(1u32);
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			let t24 = Z1;
			t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
		}
		let t25: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		x5 = R([vbslq_u32(t9[0], t25[0], x5[0])]);
		let t26: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t27 = splat(1u32);
		let t28: R<1> = R([vaddq_u32(x6[0], t27[0])]);
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb50dad11b4d16d0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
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
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = live;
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
		x37 = ib3a71fb5f5be7744(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t53 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t53, live);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t54 = splat(x41);
		x42 = ib3a71fb5f5be7744(l, lid0, live, x0, t54, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `text_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb91da51dea94249(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> [[u8; 24]; 8] {
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [Z1; 2];
	let mut x3_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	x3_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x3_0, live);
	let t1 = Z1;
	x3_8 = t1;
	x3_12 = t1;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	let t2 = addrs_w(x3_0, live);
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t3 = [[0u8; 24]; 8];
	let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
	let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x3_8);
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x3_12);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t6[j]); (t3[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t3[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t3[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t3[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `delta_sort_to`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbb71b0266e4bfc8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `phase_sketch`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbee321255d81238(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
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
	let mut x18: u32 = 0;
	let mut x17 = Z1;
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
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z1;
		let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
		{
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
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ibf0c11b4d563f5fb(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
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
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	i66a76163be35577e(l, lid0, x9, x1, x15, x3, x4, x5, arg8);
	i3045a97abba62788(l, lid0, x9, a1, a0, x1, x16, x3, x4, x5, arg8);
	x17 = ic48fcf99ce2b09a1(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t19 = iota(x4);
		let t20 = Z1;
		let t21: R<1> = R([vceqq_u32(t19[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		{
			let t23 = splat(8u32);
			let t24 = i54fb8c1b97ac96db(l, lid0, t22, arg5, 1u32, x17, t23);
			let t25 = bits(&t22);
			if t25 != 0 {
			    let j = 31 - t25.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x18 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t26 = ic48fcf99ce2b09a1(l, lid0, x9, x1, x18, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t27 = iota(x4);
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31: R<1>;
			let t32 = bits(&t30);
			let mut t33 = [0u32; 8];
			let mut t34 = t32;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t33[j] = t35;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t33);
			let t36 = splat(8u32.wrapping_mul(x3));
			let t37: R<1> = R([vaddq_u32(t31[0], t36[0])]);
			let t38 = bits(&t30);
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
			let mut t41 = t38;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t39[j], x18, t40[j], 1u32);
			}
		}
	}
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc415fb23895d727(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if08c45f306bdab5c(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i9590188bda3ff516(l, lid0, live, x0, &mut (*x1), x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `order_fences_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc41a53a5e5c36f2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = iea833c3bf6a27219(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12: R<1>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned()) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(8 * r))));
		} else {
			let mut t14 = Z1;
			if ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned()) as usize) * 1);
				let t16 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))]);
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x12 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19: u32 = (t11.as_ptr().wrapping_add(64usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t20 = splat(t19);
		let t21 = i6079ac00896baee9(l, lid0, live, t11.as_ptr(), t12, t20);
		let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add((t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
		let t23 = words1(t22);
		stj_u64(live, t21, |j| (x12 as *mut u8).add(t23[j] as usize * 1));
	}
}

/// `src_arity`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc6aaa53443cdadb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `consolidate_ranges_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icca4dc0d29eae397(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i770c2eec7078d30e(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), t11.as_ptr());
					t24[j] = t26;
				}
				t22 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				let t27 = icc6aaa53443cdadb(l, lid0, t21, t11.as_ptr());
				t22 = splat(t27);
			}
			let t28 = iddf32ab631c1516c(l, lid0, t21, x13, t22);
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let mut t30 = t29;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if06b8ef10f4b7d90(l, lid0, x13, t17.as_ptr(), t28.as_ptr(), x10.wrapping_add(j as u32));
				}
			} else {
				i19d245481e9bfca3(l, lid0, t21, x13, t17.as_ptr(), t28.as_ptr(), x10);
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
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
			} else {
				let t42 = ied48224a11c59d7f(l, lid0, t35, (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
				t37 = splat(t42);
			}
			let t43 = bits(&t35);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					i4f3a8fe7de368d80(l, lid0, x13, t17.as_ptr(), t36.as_ptr(), t44[j], x10.wrapping_add(j as u32));
				}
			} else {
				i2996d51483348e3a(l, lid0, t35, x13, t17.as_ptr(), t36.as_ptr(), t37, x10);
			}
		}
	}
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icde82adcecd6e1b9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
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
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = i709c37d14276f459(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `cache_slots`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdebbcf750390b4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32;
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `clif_rows_width`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice917ba9f9d7e38d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = Z1;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x4);
	x5 = i4d811ae6bb673851(l, lid0, live, t0, x3, t1);
	let t2 = ix_on(live, x5);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	res = x6;
	return res;
}

/// `k0_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceafdc90f1ed83ce(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie25ff1a8c290d453(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t4[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t5 = splat(4u32);
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = R([vandq_u32(t4[0], t6[0])]);
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z1;
		x6 = t8;
		x7 = i8eecae6bb3aff9a3(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10: R<1> = R([vcneq_u32(x7[0], t7[0])]);
			t9 = R([vandq_u32(t9[0], t10[0])]);
			if !any(&t9) { break; }
			let t11 = i14b461351522eb6d(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			{
				let t15: R<1> = R([vceqq_u32(x6[0], t8[0])]);
				let mut t16 = Z1;
				let t17: R<1> = R([vandq_u32(t14[0], t15[0])]);
				let t18: R<1> = R([vbicq_u32(t14[0], t15[0])]);
				{
					t16 = R([vbslq_u32(t17[0], x7[0], t16[0])]);
				}
				{
					t16 = R([vbslq_u32(t18[0], x5[0], t16[0])]);
				}
				x5 = R([vbslq_u32(t14[0], t16[0], x5[0])]);
				let t19 = x6;
				x6 = R([vsubq_u32(x6[0], t14[0])]);
			}
			let t20: R<1> = R([vandq_u32(t9[0], live[0])]);
			x7 = i76e260b73685eb2f(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vcneq_u32(x6[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t24[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t25 = splat(5u32);
				res = R([vbslq_u32(t24[0], t25[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
				t24 = R([vandq_u32(t24[0], live[0])]);
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = R([vandq_u32(t24[0], t26[0])]);
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = i3ee1ea622b494770(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28: R<1> = R([vcneq_u32(t27[0], t7[0])]);
			let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t31 = splat(6u32);
					res = R([vbslq_u32(t30[0], t31[0], res[0])]);
					live = R([vbicq_u32(live[0], t30[0])]);
					t30 = R([vandq_u32(t30[0], live[0])]);
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = R([vandq_u32(t30[0], t32[0])]);
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = i3ee1ea622b494770(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34: R<1> = R([vcneq_u32(t33[0], t7[0])]);
				let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t36[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t37 = splat(7u32);
						res = R([vbslq_u32(t36[0], t37[0], res[0])]);
						live = R([vbicq_u32(live[0], t36[0])]);
						t36 = R([vandq_u32(t36[0], live[0])]);
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = R([vandq_u32(t36[0], t38[0])]);
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = ibfe3dd6f31930ba6(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40: R<1> = R([vcneq_u32(x9[0], t7[0])]);
						let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
						{
							res = R([vbslq_u32(t41[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t41[0])]);
						}
						t39 = R([vandq_u32(t39[0], live[0])]);
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = R([vandq_u32(t39[0], t42[0])]);
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						let t43 = bits(&live);
						if t43.count_ones() <= 2 {
							let t44 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[21]);
							let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
							let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
							let mut t47 = t43;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 0u32, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[j] as usize).wrapping_mul(1) as u64) as i64, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64, 0i64, 0i64, 0i64);
							}
						} else {
							let t48 = cat_w(lo(x2), Z1);
							let t49 = splat64(0i64 as u64);
							i0e6e5d808e3990d6(l, lid0, live, x1b, x1i, 0u32, (*x0)[21], t48, x8, 0i64, t49, t49);
						}
						x10 = i3ee1ea622b494770(l, lid0, live, &mut (*x0), x5, 30u32);
						let t50: R<1> = R([vcneq_u32(x10[0], t7[0])]);
						let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
						if any(&t51) {
							let mut t52 = t51;
							loop {
								let t53 = splat((-1i32) as u32);
								x11 = ic5b36a882439928b(l, lid0, t52, &mut (*x0), x1b, x1i, x2, t53, x10, &mut (*x3));
								let t54: R<1> = R([vcneq_u32(x11[0], t7[0])]);
								let t55: R<1> = R([vandq_u32(t52[0], t54[0])]);
								{
									res = R([vbslq_u32(t55[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t55[0])]);
								}
								t52 = R([vandq_u32(t52[0], live[0])]);
								if any(&t52) {
									let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t52 = R([vandq_u32(t52[0], t56[0])]);
								}
								if !any(&t52) { break; }
							}
						}
						if any(&live) {
							x12 = i3ee1ea622b494770(l, lid0, live, &mut (*x0), x2, 27u32);
							let t57: R<1> = R([vceqq_u32(x12[0], t7[0])]);
							let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
							{
								res = R([vbslq_u32(t58[0], t7[0], res[0])]);
								live = R([vbicq_u32(live[0], t58[0])]);
							}
							if any(&live) {
								let t59 = ie25ff1a8c290d453(l, lid0, live, &mut (*x0), x12);
								let t60 = splat(23u32);
								let t61: R<1> = R([vcneq_u32(t59[0], t60[0])]);
								let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
								if any(&t62) {
									let mut t63 = t62;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t63[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t64 = splat(8u32);
										res = R([vbslq_u32(t63[0], t64[0], res[0])]);
										live = R([vbicq_u32(live[0], t63[0])]);
										t63 = R([vandq_u32(t63[0], live[0])]);
										if any(&t63) {
											let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t63 = R([vandq_u32(t63[0], t65[0])]);
										}
										if !any(&t63) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									x14 = i8eecae6bb3aff9a3(l, lid0, live, &mut (*x0), x12);
									let mut t66 = live;
									loop {
										let t67: R<1> = R([vcneq_u32(x14[0], t7[0])]);
										t66 = R([vandq_u32(t66[0], t67[0])]);
										if !any(&t66) { break; }
										let mut t68 = Z1;
										let t69 = i6a517830a1071330(l, lid0, t66, &mut (*x0), x14);
										let t70: R<1> = R([vmvnq_u32(t69[0])]);
										let t71: R<1> = R([vandq_u32(t66[0], t70[0])]);
										if any(&t71) {
											t68 = R([vorrq_u32(t68[0], t71[0])]);
										}
										let t72: R<1> = R([vbicq_u32(vandq_u32(t66[0], live[0]), t68[0])]);
										if any(&t72) {
											x15 = ie25ff1a8c290d453(l, lid0, t72, &mut (*x0), x14);
											let t73 = splat(25u32);
											let t74: R<1> = R([vceqq_u32(x15[0], t73[0])]);
											let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
											if any(&t75) {
												let mut t76 = t75;
												loop {
													let t77 = (*x0)[22];
													x16 = ib2773e67b615215b(l, lid0, t76, &mut (*x0), x1b, x1i, x2, x13, t77, x14, &mut (*x3));
													let t78: R<1> = R([vcneq_u32(x16[0], t7[0])]);
													let t79: R<1> = R([vandq_u32(t76[0], t78[0])]);
													{
														res = R([vbslq_u32(t79[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t79[0])]);
													}
													t76 = R([vandq_u32(t76[0], live[0])]);
													if any(&t76) {
														let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t76 = R([vandq_u32(t76[0], t80[0])]);
													}
													if !any(&t76) { break; }
												}
											}
											let t81: R<1> = R([vbicq_u32(t72[0], t74[0])]);
											if any(&t81) {
												let t82 = splat(26u32);
												let t83: R<1> = R([vceqq_u32(x15[0], t82[0])]);
												let t84: R<1> = R([vandq_u32(t81[0], t83[0])]);
												if any(&t84) {
													x17 = i3ee1ea622b494770(l, lid0, t84, &mut (*x0), x14, 33u32);
													let t85: R<1> = R([vceqq_u32(x17[0], t7[0])]);
													let t86: R<1> = R([vandq_u32(t84[0], t85[0])]);
													if any(&t86) {
														let mut t87 = t86;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t87[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t88 = splat(9u32);
															res = R([vbslq_u32(t87[0], t88[0], res[0])]);
															live = R([vbicq_u32(live[0], t87[0])]);
															t87 = R([vandq_u32(t87[0], live[0])]);
															if any(&t87) {
																let t89 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t87 = R([vandq_u32(t87[0], t89[0])]);
															}
															if !any(&t87) { break; }
														}
													}
													let t90: R<1> = R([vbicq_u32(vandq_u32(t84[0], live[0]), t68[0])]);
													if any(&t90) {
														let t91 = ie25ff1a8c290d453(l, lid0, t90, &mut (*x0), x17);
														let t92: R<1> = R([vcneq_u32(t91[0], t73[0])]);
														let t93: R<1> = R([vandq_u32(t90[0], t92[0])]);
														if any(&t93) {
															let mut t94 = t93;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t94[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t95 = splat(10u32);
																res = R([vbslq_u32(t94[0], t95[0], res[0])]);
																live = R([vbicq_u32(live[0], t94[0])]);
																t94 = R([vandq_u32(t94[0], live[0])]);
																if any(&t94) {
																	let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t94 = R([vandq_u32(t94[0], t96[0])]);
																}
																if !any(&t94) { break; }
															}
														}
														let t97: R<1> = R([vbicq_u32(vandq_u32(t90[0], live[0]), t68[0])]);
														if any(&t97) {
															let mut t98 = t97;
															loop {
																let t99 = (*x0)[23];
																x18 = ib2773e67b615215b(l, lid0, t98, &mut (*x0), x1b, x1i, x2, x13, t99, x17, &mut (*x3));
																let t100: R<1> = R([vcneq_u32(x18[0], t7[0])]);
																let t101: R<1> = R([vandq_u32(t98[0], t100[0])]);
																{
																	res = R([vbslq_u32(t101[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t101[0])]);
																}
																t98 = R([vandq_u32(t98[0], live[0])]);
																if any(&t98) {
																	let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t98 = R([vandq_u32(t98[0], t102[0])]);
																}
																if !any(&t98) { break; }
															}
														}
													}
												}
												let t103: R<1> = R([vbicq_u32(t81[0], t83[0])]);
												if any(&t103) {
													let t104 = splat(27u32);
													let t105: R<1> = R([vceqq_u32(x15[0], t104[0])]);
													let t106: R<1> = R([vandq_u32(t103[0], t105[0])]);
													if any(&t106) {
														x19 = i3ee1ea622b494770(l, lid0, t106, &mut (*x0), x14, 35u32);
														let t107: R<1> = R([vceqq_u32(x19[0], t7[0])]);
														let t108: R<1> = R([vandq_u32(t106[0], t107[0])]);
														if any(&t108) {
															let mut t109 = t108;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t109[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t110 = splat(11u32);
																res = R([vbslq_u32(t109[0], t110[0], res[0])]);
																live = R([vbicq_u32(live[0], t109[0])]);
																t109 = R([vandq_u32(t109[0], live[0])]);
																if any(&t109) {
																	let t111 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t109 = R([vandq_u32(t109[0], t111[0])]);
																}
																if !any(&t109) { break; }
															}
														}
														let t112: R<1> = R([vbicq_u32(vandq_u32(t106[0], live[0]), t68[0])]);
														if any(&t112) {
															let t113 = sx64(x13);
															let t114 = ie8a881b8ff706423(l, lid0, t112, &mut (*x0), x19);
															let t115 = bits(&t112);
															if t115.count_ones() <= 2 {
																let t116 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[21]);
																let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
																let t118 = core::mem::transmute::<R<2>, [u32; 16]>(t113);
																let t119 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[24]);
																let t120 = core::mem::transmute::<R<2>, [u32; 16]>(t114);
																let mut t121 = t115;
																while t121 != 0 {
																	let j = t121.trailing_zeros() as usize;
																	t121 &= t121 - 1;
																	id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, ((t116[8 + j] as u64) << 32 | t116[j] as u64) as i64, ((t117[j] as usize).wrapping_mul(1) as u64) as i64, ((t118[8 + j] as u64) << 32 | t118[j] as u64) as i64, (-1i32) as i64, ((t119[8 + j] as u64) << 32 | t119[j] as u64) as i64, ((t120[8 + j] as u64) << 32 | t120[j] as u64) as i64);
																}
															} else {
																let t122 = cat_w(lo(x2), Z1);
																i0e6e5d808e3990d6(l, lid0, t112, x1b, x1i, 1u32, (*x0)[21], t122, t113, (-1i32) as i64, (*x0)[24], t114);
															}
															x20 = 0u32;
															let mut t123 = t112;
															loop {
																let t124 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t123 = R([vandq_u32(t123[0], t124[0])]);
																if !any(&t123) { break; }
																let t125: u32;
																if ((x20) == (0u32)) {
																	t125 = 34u32;
																} else {
																	t125 = 36u32;
																}
																x21 = i3ee1ea622b494770(l, lid0, t123, &mut (*x0), x14, t125);
																let t126: R<1> = R([vceqq_u32(x21[0], t7[0])]);
																let t127: R<1> = R([vandq_u32(t123[0], t126[0])]);
																if any(&t127) {
																	let mut t128 = t127;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t128[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t129 = splat(12u32);
																		res = R([vbslq_u32(t128[0], t129[0], res[0])]);
																		live = R([vbicq_u32(live[0], t128[0])]);
																		t128 = R([vandq_u32(t128[0], live[0])]);
																		if any(&t128) {
																			let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t128 = R([vandq_u32(t128[0], t130[0])]);
																		}
																		if !any(&t128) { break; }
																	}
																}
																let t131: R<1> = R([vandq_u32(t123[0], live[0])]);
																if any(&t131) {
																	let t132 = sx64(x13);
																	let t133 = bits(&t131);
																	if t133.count_ones() <= 2 {
																		let t134 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[21]);
																		let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
																		let t136 = core::mem::transmute::<R<2>, [u32; 16]>(t132);
																		let t137 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
																		let mut t138 = t133;
																		while t138 != 0 {
																			let j = t138.trailing_zeros() as usize;
																			t138 &= t138 - 1;
																			id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t134[8 + j] as u64) << 32 | t134[j] as u64) as i64, ((t135[j] as usize).wrapping_mul(1) as u64) as i64, ((t136[8 + j] as u64) << 32 | t136[j] as u64) as i64, (-1i32) as i64, x20 as i64, ((t137[j] as usize).wrapping_mul(1) as u64) as i64);
																		}
																	} else {
																		let t139 = cat_w(lo(x2), Z1);
																		let t140 = splat64((x20 as i64) as u64);
																		let t141 = cat_w(lo(x21), Z1);
																		i0e6e5d808e3990d6(l, lid0, t131, x1b, x1i, 2u32, (*x0)[21], t139, t132, (-1i32) as i64, t140, t141);
																	}
																	let mut t142 = t131;
																	loop {
																		x22 = i6248a0e54fb93eb8(l, lid0, t142, &mut (*x0), x1b, x1i, x21, &mut (*x3));
																		let t143: R<1> = R([vcneq_u32(x22[0], t7[0])]);
																		let t144: R<1> = R([vandq_u32(t142[0], t143[0])]);
																		{
																			res = R([vbslq_u32(t144[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t144[0])]);
																		}
																		t142 = R([vandq_u32(t142[0], live[0])]);
																		if any(&t142) {
																			let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t142 = R([vandq_u32(t142[0], t145[0])]);
																		}
																		if !any(&t142) { break; }
																	}
																}
																let t146: R<1> = R([vandq_u32(t123[0], live[0])]);
																let t147 = x20;
																x20 = x20.wrapping_add(1u32);
																t123 = R([vandq_u32(t123[0], live[0])]);
															}
														}
													}
													let t148: R<1> = R([vbicq_u32(t103[0], t105[0])]);
													if any(&t148) {
														let mut t149 = t148;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t149[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t150 = splat(13u32);
															res = R([vbslq_u32(t149[0], t150[0], res[0])]);
															live = R([vbicq_u32(live[0], t149[0])]);
															t149 = R([vandq_u32(t149[0], live[0])]);
															if any(&t149) {
																let t151 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t149 = R([vandq_u32(t149[0], t151[0])]);
															}
															if !any(&t149) { break; }
														}
													}
												}
											}
											let t152: R<1> = R([vbicq_u32(vandq_u32(t72[0], live[0]), t68[0])]);
											if any(&t152) {
												let t153 = x13;
												x13 = R([vsubq_u32(x13[0], t152[0])]);
											}
										}
										let t154: R<1> = R([vandq_u32(t66[0], live[0])]);
										let t155 = i76e260b73685eb2f(l, lid0, t154, &mut (*x0), x12, x14);
										x14 = R([vbslq_u32(t154[0], t155[0], x14[0])]);
										t66 = R([vandq_u32(t66[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t7[0], res[0])]);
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

/// `ix_ordered`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icee69bb5ece9cecd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ib3d2cb72f158fd81(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `consolidate_seal_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceee0e18b9e1e48c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i770c2eec7078d30e(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 1i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i0826f4db77f54f51(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i1acbae37792d6ecf(l, lid0, live, t11.as_ptr(), x13);
		}
		let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1a491fc114ed9318(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16, 1i32 != 0, 0i32 != 0);
		let t17 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t17) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t18 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if t18 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `ix_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icef0c0fa5b07427b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = ife8caae31023a113(l, lid0, live, x0, t4, 8u32);
	let t6 = splat(120u32);
	let t7: R<1> = R([vmulq_u32(x2[0], t6[0])]);
	res = R([vaddq_u32(t5[0], t7[0])]);
	return res;
}

/// `probe_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf50099c90b7217b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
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
			let t6 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t5, 136);
			let t7 = ix_on(t3, t4);
			let t8 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t7, 136);
			let t9: R<1> = R([vcltq_u32(t6[0], t8[0])]);
			t3 = R([vandq_u32(t3[0], t9[0])]);
			if !any(&t3) { break; }
			let mut t10 = Z1;
			let t11 = ix_on(t3, t4);
			let t12 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t11, 136);
			let t13 = splat(1u32);
			let t14: R<1> = R([vceqq_u32(t12[0], t13[0])]);
			let mut t15 = Z1;
			let t16: R<1> = R([vandq_u32(t3[0], t14[0])]);
			let t17: R<1> = R([vbicq_u32(t3[0], t14[0])]);
			if any(&t16) {
				let t18 = ix_on(t16, t4);
				let t19 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t18, 136);
				let t20 = ix_on(t16, t4);
				let t21 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t20, 136);
				let t22 = ix_on(t16, t4);
				let t23 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t22, 136);
				let t24: R<1>;
				let t25 = bits(&t16);
				if t25.count_ones() <= 2 {
					let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
					let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
					let t28 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
					let mut t29 = [0u32; 8];
					let mut t30 = t25;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, 0u32, t27[j], t28[j]);
						t29[j] = t31;
					}
					t24 = core::mem::transmute::<[u32; 8], R<1>>(t29);
				} else {
					t24 = ibaa008ab1e0cd56f(l, lid0, t16, t19, 0u32, t21, t23);
				}
				t15 = R([vbslq_u32(t16[0], t24[0], t15[0])]);
			}
			if any(&t17) {
				let t32 = ix_on(t17, t4);
				let t33 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t32, 136);
				t15 = R([vbslq_u32(t17[0], t33[0], t15[0])]);
			}
			x1 = t15;
			let t34 = ix_on(t3, t4);
			let t35 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t34, 136);
			let t36 = t35;
			let t37: R<1> = R([vaddq_u32(t35[0], t13[0])]);
			let t38 = words1(t4);
			stj_u32(t3, t37, |j| (x0b.wrapping_add(112u64 as usize) as *mut u8).add(t38[j] as usize * 136));
			let t39 = ix_on(t3, t4);
			let t40 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t39, 136);
			let t41: R<1> = R([vcltq_u32(x1[0], t40[0])]);
			let t42 = ix_on(t3, t4);
			let t43 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(36u64 as usize) as *const u8, t42, 136);
			let t44: R<1> = R([vcgeq_u32(x1[0], t43[0])]);
			let t45: R<1> = R([vorrq_u32(t41[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(t3[0], t45[0])]);
			if any(&t46) {
				t10 = R([vorrq_u32(t10[0], t46[0])]);
			}
			let t47: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t10[0])]);
			if any(&t47) {
				let t48 = ix_on(t47, t4);
				let t49 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t48, 136);
				let t50 = Z1;
				let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
				let t52 = ix_on(t47, t4);
				let t53 = ld_u32(x0b.wrapping_add(128u64 as usize) as *const u8, t52, 136);
				let t54: R<1> = R([vcgtq_u32(t53[0], t13[0])]);
				let t55: R<1> = R([vandq_u32(t51[0], t54[0])]);
				let mut t56 = Z1;
				let t57: R<1> = R([vandq_u32(t47[0], t55[0])]);
				let t58: R<1> = R([vbicq_u32(t47[0], t55[0])]);
				if any(&t57) {
					let t59 = ix_on(t57, t4);
					let t60 = ld_u32(x0b.wrapping_add(128u64 as usize) as *const u8, t59, 136);
					let t61 = if1692a76ccdb4145(l, lid0, t57, x0b, x0i, x0b.wrapping_add(16u64 as usize), x0i, x1, t60);
					let t62 = splat(0i32 as u32);
					let t63: R<1> = R([vcneq_u32(t61[0], t62[0])]);
					let t64: R<1> = R([vshrq_n_u32::<31>(t63[0])]);
					t56 = R([vbslq_u32(t57[0], t64[0], t56[0])]);
				}
				if any(&t58) {
					let t65 = ix_on(t58, t4);
					let t66 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t65, 136);
					let t67 = ie950c424c6c8de99(l, lid0, t58, x0b.wrapping_add(16u64 as usize), x0i, x1, t66);
					let t68 = ix_on(t58, t4);
					let t69 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t68, 136);
					let t70 = ne64(t67, t69);
					let t71: R<1> = R([vshrq_n_u32::<31>(t70[0])]);
					t56 = R([vbslq_u32(t58[0], t71[0], t56[0])]);
				}
				x2 = R([vtstq_u32(t56[0], t56[0])]);
				let t72: R<1> = R([vandq_u32(t47[0], x2[0])]);
				if any(&t72) {
					let t73 = ix_on(t72, t4);
					let t74 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t73, 136);
					let t75: R<1> = R([vceqq_u32(t74[0], t50[0])]);
					let t76: R<1> = R([vandq_u32(t72[0], t75[0])]);
					if any(&t76) {
						let t77 = ix_on(t76, t4);
						let t78 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t77, 136);
						let t79 = words1(t4);
						stj_u32(t76, t78, |j| (x0b.wrapping_add(112u64 as usize) as *mut u8).add(t79[j] as usize * 136));
					}
					t10 = R([vorrq_u32(t10[0], t72[0])]);
				}
				let t80: R<1> = R([vbicq_u32(vandq_u32(t47[0], live[0]), t10[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t4);
					let t82 = ld_u64(x0b as *const u8, t81, 136);
					let t83 = ix_on(t80, t4);
					let t84 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t83, 136);
					let t85 = ix_on(t80, t4);
					let t86 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t85, 136);
					let t87 = ie6733c7c4a7bf197(l, lid0, t80, t82, t84, t86, x0b.wrapping_add(16u64 as usize), x0i, x1);
					let t88: R<1> = R([vandq_u32(t80[0], t87[0])]);
					{
						res = R([vbslq_u32(t88[0], x1[0], res[0])]);
						live = R([vbicq_u32(live[0], t88[0])]);
					}
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t89: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t89) {
			let t90 = iota(x0i);
			let t91 = ix_on(t89, t90);
			let t92 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t91, 136);
			let t93 = splat(4294967295u32);
			let t94: R<1> = R([vceqq_u32(t92[0], t93[0])]);
			let t95: R<1> = R([vandq_u32(t89[0], t94[0])]);
			{
				res = R([vbslq_u32(t95[0], t93[0], res[0])]);
				live = R([vbicq_u32(live[0], t95[0])]);
			}
			let t96: R<1> = R([vbicq_u32(vandq_u32(t89[0], live[0]), t2[0])]);
			if any(&t96) {
				let t97 = ix_on(t96, t90);
				let t98 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t97, 136);
				if00d9d5d05260780(l, lid0, t96, x0b, x0i, t98);
			}
		}
		let t99: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `r64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf62698554079511(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(63u32);
	let t1: R<1> = R([vaddq_u32(x0[0], t0[0])]);
	let t2 = splat(!63u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf82ceb38bc2948b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `cache_index_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf96c2d4c774a9d8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x5: [R<1>; 4] = [Z1; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = iedeb92724043aa38(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = R([vbslq_u32(live[0], t2[0], x5[t1][0])]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i80d297bd6c8e7a1c(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = R([vandq_u32(t5[0], t6[0])]);
	let mut t7 = live;
	loop {
		let t8 = bits(&t7);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut x7_j: u32 = t10[j];
				loop {
					if !((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t11 = words1(x7);
				t11[j] = x7_j as u32;
				x7 = regs1(t11);
			}
			break;
		}
		let t12 = splat(4u32);
		let t13: R<1> = R([vmulq_u32(t12[0], x7[0])]);
		let t14 = splat(x3);
		let t15: R<1> = R([vaddq_u32(t14[0], t13[0])]);
		let t16 = ix_on(t7, t15);
		let t17 = ld_u32(x0 as *const u8, t16, 1);
		let t18 = Z1;
		let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
		t7 = R([vandq_u32(t7[0], t19[0])]);
		if !any(&t7) { break; }
		let t20 = splat(1u32);
		let t21: R<1> = R([vaddq_u32(x7[0], t20[0])]);
		let t22 = splat(x2.wrapping_sub(1u32));
		let t23: R<1> = R([vandq_u32(t21[0], t22[0])]);
		x7 = R([vbslq_u32(t7[0], t23[0], x7[0])]);
	}
	let t24 = splat(4u32);
	let t25: R<1> = R([vmulq_u32(t24[0], x7[0])]);
	let t26 = splat(x3);
	let t27: R<1> = R([vaddq_u32(t26[0], t25[0])]);
	let t28 = splat(x1);
	let t29 = words1(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `clif_rows_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfa297f5b042d1cb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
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
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x5 as i32) as u32;
	x7 = x3.wrapping_add(24u32);
	x8 = x7 & (18446744073709551608u64 as u32);
	x9 = x6.wrapping_mul(8u32);
	x10 = x8.wrapping_add(x9);
	x11 = x4;
	x12 = x11.wrapping_mul(776u32);
	x13 = x10.wrapping_add(x12);
	res = x13;
	return res;
}

/// `clif_col_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfaa2b786918e018(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x14: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x12, mut x13, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z1; 22];
	let [mut x9, mut x10, mut x11, mut x15, mut x16, mut x17, mut x18] = [Z2; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = ix_on(live, x4);
	x7 = ld_u32(x0 as *const u8, t1, 1);
	x8 = x5;
	x9 = cat_w(lo(x6), Z1);
	let t2 = splat(63u32);
	let t3: R<1> = R([vandq_u32(x8[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	x10 = shrv64(x9, t4);
	x11 = x10 + splat64(1u64);
	x12 = i61797481f6227663(l, lid0, live, x11);
	x13 = R([vsubq_u32(t2[0], x12[0])]);
	x14 = 1u64;
	let t5: R<1> = R([vandq_u32(x13[0], t2[0])]);
	let t6: R<1> = R([t5[0]]);
	x15 = shlv64(splat64(x14), t6);
	x16 = x15 + splat64(18446744073709551615u64);
	let t7: R<1> = R([vandq_u32(x8[0], t2[0])]);
	let t8: R<1> = R([t7[0]]);
	x17 = shlv64(x16, t8);
	x18 = x9 - x17;
	x19 = R([vaddq_u32(x8[0], x13[0])]);
	let t9 = splat(18446744073709551614u64 as u32);
	x20 = R([vaddq_u32(x19[0], t9[0])]);
	let t10: R<1> = R([vandq_u32(x20[0], t2[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = shrv64(x18, t11);
	x21 = R([t12[0]]);
	let t13: R<1>;
	if ((2u32) < (32u32)) {
		t13 = R([vshlq_u32(x13[0], vdupq_n_s32((2u32 & 31) as i32))]);
	} else {
		t13 = t0;
	}
	x22 = t13;
	x23 = R([vaddq_u32(x22[0], x21[0])]);
	let t14: R<1> = R([vandq_u32(x20[0], t2[0])]);
	let t15 = splat(32u32);
	let t16: R<1> = R([vcltq_u32(t14[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		let t20 = splat(31u32);
		let t21: R<1> = R([vandq_u32(x20[0], t20[0])]);
		let t22 = splat(x14 as u32);
		let t23: R<1> = R([vshlq_u32(t22[0], vreinterpretq_s32_u32(vandq_u32(t21[0], vdupq_n_u32(31))))]);
		t17 = R([vbslq_u32(t18[0], t23[0], t17[0])]);
	}
	{
		t17 = R([vbslq_u32(t19[0], t0[0], t17[0])]);
	}
	x24 = t17;
	let t24 = splat(18446744073709551615u64 as u32);
	x25 = R([vaddq_u32(x24[0], t24[0])]);
	let t25: R<1> = R([x18[0]]);
	x26 = R([vandq_u32(t25[0], x25[0])]);
	let t26: R<1>;
	if ((3u32) < (32u32)) {
		t26 = R([vshlq_u32(x23[0], vdupq_n_s32((3u32 & 31) as i32))]);
	} else {
		t26 = t0;
	}
	x27 = t26;
	x28 = R([vaddq_u32(x4[0], x27[0])]);
	let t27 = splat(8u32);
	let t28: R<1> = R([vaddq_u32(x28[0], t27[0])]);
	let t29 = ix_on(live, t28);
	x29 = ld_u32(x0 as *const u8, t29, 1);
	x30 = R([vaddq_u32(x4[0], x29[0])]);
	x31 = x7;
	x32 = R([vmulq_u32(x26[0], x31[0])]);
	x33 = R([vaddq_u32(x30[0], x32[0])]);
	res = x33;
	return res;
}

/// `consolidate_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfaceab8d05d9acd(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let mut x22 = Z1;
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
	let t15 = i770c2eec7078d30e(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	x15_36 = (t15.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i44d0312f3f0ca9ca(l, lid0, splat(u32::MAX), t16, x15_36);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let t21 = iota(x21);
		let t22 = splat(x15_36);
		let t23: R<1> = R([vcltq_u32(t21[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
		let mut t25 = Z1;
		let t26: R<1> = R([vmvnq_u32(t24[0])]);
		if any(&t24) {
			let t27: R<1>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(8 * r))));
			} else {
				let mut t29 = Z1;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t33 = ix_on(t24, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = R([vbslq_u32(t24[0], t27[0], t25[0])]);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = R([vbslq_u32(t26[0], t34[0], t25[0])]);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36: R<1> = R([vcneq_u32(x22[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(t36[0])]);
		{
			let t39 = splat(1u32);
			t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
		}
		{
			let t40 = Z1;
			t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
		}
		let t41 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x22[0]), vreinterpretq_s32_u32(t35[0]))]);
		let mut t43 = Z1;
		let t44: R<1> = R([vmvnq_u32(t42[0])]);
		{
			let t45 = splat(1u32);
			t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
		}
		{
			let t46 = Z1;
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		let t47 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z1;
		let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `cache_next`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfbf9a2ce19e136f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add((x1.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
	res = x1.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x2).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x3));
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id22197b571ecb72b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x3 = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x4 = ide9609e8fea1c079(l, lid0, live, x0, x1, x3);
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
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i1949ce74b563d1ed(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			t5 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13: R<1> = R([vceqq_u32(t5[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t13[0], live[0])]);
		if any(&t14) {
			let t15: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t16: R<1>;
			let t17 = bits(&live);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i232915115eac4db6(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t16 = id5fca817e27ac488(l, lid0, live, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25: R<1> = R([vandq_u32(x5[0], t24[0])]);
			let t26: R<2>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t26 = id54357cdfcf8d192(l, lid0, live, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37: R<1> = R([vsubq_u32(t36[0], x6[0])]);
			let t38: R<1> = R([vmulq_u32(t37[0], t0[0])]);
			let t39: R<1> = R([t38[0]]);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t51[r], x7[r])));
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t55[r], x7[r])));
				let t56 = splat(4294967295u32);
				let t57: R<1> = R([vandq_u32(x7[0], t56[0])]);
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z1) + t58;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t59[r], x7[r])));
				let t60 = x4 + x7;
				let t61: R<1> = R([t60[0]]);
				res = R([vbslq_u32(t47[0], t61[0], res[0])]);
				live = R([vbicq_u32(live[0], t47[0])]);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = R([vaddq_u32(x5[0], t12[0])]);
			let mut t62 = live;
			loop {
				let t63: R<1> = R([vcleq_u32(x12[0], x2[0])]);
				t62 = R([vandq_u32(t62[0], t63[0])]);
				if !any(&t62) { break; }
				let t64: R<2>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = ied1403fe4c287308(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 16], R<2>>(t69);
				} else {
					t64 = i190e9ae4ce8c7bf1(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t72[r], x11[r])));
				let t73: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t74: R<1> = R([vaddq_u32(x12[0], t12[0])]);
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<1> = R([x11[0]]);
			res = R([vbslq_u32(live[0], t76[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_pass_docs_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id25c15af1b80a0bb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x26: u32 = 0;
	let [mut x22, mut x24] = [Z1; 2];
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
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	let t15 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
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
			if !(x20 < 3u32) { break; }
			let t28: R<1>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i45693f05a5128d5e(l, lid0, x17);
				t30[j] = t32;
			}
			t28 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			let t33 = splat(3u32);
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
			let t57 = bits(&t20);
			if t57 != 0 {
			    let j = 31 - t57.leading_zeros() as usize;
			    (x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t54)[j]);
			}
			let t58 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t59 = i0f3d26cd9a417fea(l, lid0, arg0, x16, x17, x13);
	x24 = t18;
	x25 = i8c2e34f872a36041(l, lid0, arg0, x16, x13);
	x26 = x9;
	loop {
		let t60 = iota(x26);
		let t61 = splat(x25);
		let t62: R<1> = R([vcltq_u32(t60[0], t61[0])]);
		if !all(&t62) { break; }
		let t63 = idfa63674960025f0(l, lid0, splat(u32::MAX), t59.as_ptr(), x26);
		let mut t64 = Z1;
		let t65: R<1> = R([vmvnq_u32(t63[0])]);
		{
			let t66 = splat(1u32);
			t64 = R([vbslq_u32(t63[0], t66[0], t64[0])]);
		}
		{
			t64 = R([vbslq_u32(t65[0], t18[0], t64[0])]);
		}
		x24 = R([vaddq_u32(x24[0], t64[0])]);
		x26 = x26.wrapping_add(x10);
	}
	let mut t67 = live;
	loop {
		let t68 = iota(x26);
		let t69 = splat(x25);
		let t70: R<1> = R([vcltq_u32(t68[0], t69[0])]);
		t67 = R([vandq_u32(t67[0], t70[0])]);
		if !any(&t67) { break; }
		let t71: R<1>;
		let t72 = bits(&t67);
		if t72.count_ones() <= 2 {
			let mut t73 = [0u32; 8];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i2fd310648bc5bb27(l, lid0, t59.as_ptr(), x26.wrapping_add(j as u32));
				t73[j] = vgetq_lane_u32::<0>(t75[0]);
			}
			t71 = core::mem::transmute::<[u32; 8], R<1>>(t73);
		} else {
			t71 = idfa63674960025f0(l, lid0, t67, t59.as_ptr(), x26);
		}
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t67[0], t71[0])]);
		let t78: R<1> = R([vbicq_u32(t67[0], t71[0])]);
		{
			let t79 = splat(1u32);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], t18[0], t76[0])]);
		}
		let t80: R<1> = R([vaddq_u32(x24[0], t76[0])]);
		x24 = R([vbslq_u32(t67[0], t80[0], x24[0])]);
		let t81: R<1> = R([vandq_u32(t67[0], live[0])]);
		x26 = x26.wrapping_add(x10);
	}
	let t82 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t82);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t83: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
		{
			let t85 = bits(&t84);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x24)[j]);
			}
		}
	}
}

/// `clif_f16_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id29635c653196f5d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = id22197b571ecb72b(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2cae2631114fa6e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2ecb3c4445ceaac(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3f687ad0e2f3038(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x0) < (128u32)) {
		(x1 as *mut u32).write_unaligned(x0);
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		(x1 as *mut u32).write_unaligned((192u32 | x0.wrapping_shr(6u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(8u32 as u32));
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		(x1 as *mut u32).write_unaligned(((224u32 | x0.wrapping_shr(12u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(16u32 as u32));
		res = 3u32;
		return res;
	}
	(x1 as *mut u32).write_unaligned((((240u32 | x0.wrapping_shr(18u32 as u32)) | (128u32 | (x0.wrapping_shr(12u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(16u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(24u32 as u32));
	res = 4u32;
	return res;
}

/// `k0_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4852f5a57736384(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = ifaeaa7447b81b56f(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e36aed394043d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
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
	loop {
		let t4: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
		if !any(&t5) { break; }
		let t6: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t6[0], vdupq_n_s32(-1))]);
		let t7: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12: R<1> = R([vcltq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = R([vaddq_u32(x6[0], t14[0])]);
		} else {
			x5 = x6;
		}
	}
	let t15: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t16: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
	let t17: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21: R<1> = R([vceqq_u32(t20[0], x1[0])]);
	let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
	let mut t23 = Z2;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t27: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t29[r], t23[r])));
	}
	{
		let t30 = splat64(0u64);
		t23 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t30[r], t23[r])));
	}
	res = t23;
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id54357cdfcf8d192(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = if247f00e12432f3f(l, lid0, live, x0, x2, x3, x4);
	return res;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id11e8c81a2e6e6b9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = i3a009b85300785f3(l, lid0, live, x1, x2, t0);
		let t2 = splat64(0u64);
		x3 = i9746db4fcee249a6(l, lid0, live, t2, 0u32, x3, t1);
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t4, 0u32, x3, t5);
	let t6 = iota(x0i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t8);
	let t9 = addrs_w(x5, live);
	let t10 = ix_on(live, t6);
	let t11 = ld_u64(x0b as *const u8, t10, 80);
	let t12 = t11 + splat64(632u64);
	x6 = lda_u32(t12, live);
	let t13: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t13[0], x6[0])]);
	let mut t14 = live;
	loop {
		let t15 = splat(if true { u32::MAX } else { 0 });
		t14 = R([vandq_u32(t14[0], t15[0])]);
		if !any(&t14) { break; }
		let t16: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t17: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t18 = cat_w(t16, t17);
		let t19 = x5 + t18;
		let t20: R<1>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as u64 as usize as *const u8);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = i37864869d0862691(l, lid0, t14, t19);
		}
		x8 = t20;
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(x8[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t14[0], t27[0])]);
		{
			let t29 = splat(0i32 as u32);
			res = R([vbslq_u32(t28[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t28[0])]);
		}
		let t30: R<1> = R([vandq_u32(t14[0], live[0])]);
		if any(&t30) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t31 = t30;
			loop {
				let t32: R<1> = R([vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[0])]);
				t31 = R([vandq_u32(t31[0], t32[0])]);
				if !any(&t31) { break; }
				let t33 = ix_on(t31, t6);
				let t34 = ld_u64(x0b as *const u8, t33, 80);
				let t35 = splat(1u32);
				let t36: R<1> = R([vsubq_u32(x8[0], t35[0])]);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
					let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
					let mut t41 = [0u32; 32];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], x10);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[16 + j] = (t44 >> 32) as u32;
					}
					t37 = core::mem::transmute::<[u32; 32], R<2>>(t41);
				} else {
					let t45 = splat(x10);
					t37 = ida10d64194e4ab8c(l, lid0, t31, t34, t36, t45);
				}
				let t46 = splat(x10);
				let t47 = i3a009b85300785f3(l, lid0, t31, x1, x2, t46);
				let t48 = eq64(t37, t47);
				x9 = R([vbslq_u32(t31[0], t48[0], x9[0])]);
				let t49: R<1> = R([vandq_u32(t31[0], live[0])]);
				let t50 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t30[0], x9[0])]);
			if any(&t51) {
				let t52 = ix_on(t51, t6);
				let t53 = ld_u64(x0b as *const u8, t52, 80);
				let t54: R<1>;
				let t55 = bits(&t51);
				if t55.count_ones() <= 2 {
					let t56 = core::mem::transmute::<R<2>, [u32; 32]>(t53);
					let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t58 = [0u32; 16];
					let mut t59 = t55;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t56[16 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						t58[j] = t60 as u32;
					}
					t54 = core::mem::transmute::<[u32; 16], R<1>>(t58);
				} else {
					t54 = icf1759c879d72208(l, lid0, t51, t53, x7);
				}
				res = R([vbslq_u32(t51[0], t54[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
		}
		let t61: R<1> = R([vandq_u32(t14[0], live[0])]);
		let t62 = splat(1u32);
		let t63: R<1> = R([vaddq_u32(x7[0], t62[0])]);
		x7 = R([vandq_u32(t63[0], x6[0])]);
		t14 = R([vandq_u32(t14[0], live[0])]);
	}
	res
}

/// `consolidate_sort_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id13aa0ee5adc1771(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i815b680a5681f277(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i815b680a5681f277(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id17566fa036f6862(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = R([vandq_u32(x5[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	x7 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x8 = R([vandq_u32(t2[0], t0[0])]);
	let t3: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], x2[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t5 = splat(6u32);
		let t6: R<1> = R([vceqq_u32(x7[0], t5[0])]);
		let t7: R<1> = R([vceqq_u32(x6[0], t0[0])]);
		let t8: R<1> = R([vorrq_u32(t6[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			let t12 = Z1;
			t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
		}
		if any(&t11) {
			let t13 = splat(4u32);
			let t14: R<1> = R([vaddq_u32(t13[0], x6[0])]);
			let t15: R<1>;
			let t16 = bits(&t11);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t19 = [0u32; 16];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x3, t17[j], t18[j]);
					t19[j] = t21;
				}
				t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
			} else {
				let t22 = splat64(x3 as usize as u64);
				t15 = i5eb6b67aede8ef98(l, lid0, t11, t22, x4, t14);
			}
			let t23 = ix_on(t11, t15);
			let t24 = ld_u32(x3 as *const u8, t23, 1);
			t9 = R([vbslq_u32(t11[0], t24[0], t9[0])]);
		}
		x9 = t9;
		let t25: R<2>;
		let t26 = bits(&live);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t32 = [0u32; 32];
			let mut t33 = t26;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i3869d1f6d01309a5(l, lid0, splat(u32::MAX), x0, ((t27[16 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, ((t28[16 + j] as u64) << 32 | t28[j] as u64) as i64, t29[j], t30[j], t31[j]);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[16 + j] = vgetq_lane_u32::<0>(t34[1]);
			}
			t25 = core::mem::transmute::<[u32; 32], R<2>>(t32);
		} else {
			t25 = i1bbcb10ecf4a725e(l, lid0, live, x0, x1, x2, x7, x9, x8);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_digests_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id17aab0d465c8866(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i2c9bed2bcd406934(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = i9f1df5d194b99a0f(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ifaf1a6fbb6f826b8(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	i318060ae086acfb8(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1e6d6f514178b21(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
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
		let t11 = i034dcc8d62770ea2(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id22ba007aeb83b19(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5f0fe974c520be0a(l, lid0, live, x0, x1, x2);
	res = iee3a3e14b9716773(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2cae2631114fa6e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2ecb3c4445ceaac(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `fx_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id372fcee3b6545ed(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: R<2>, x3: u32, x4: u32, x5: u32) -> [[u8; 48]; 16] {
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_24: u32 = 0;
	let mut x6_28: u32 = 0;
	let mut x6_32: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut x6_40: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut x6_16 = Z2;
	let mut live = k;
	let mut res: [[u8; 48]; 16] = [[0u8; 48]; 16];
	if !any(&live) { return res; }
	x6_0 = arg1;
	x6_8 = x1;
	x6_16 = x2;
	let t0 = addrs_w(x6_16, live);
	x6_24 = x3;
	x6_28 = x4;
	x6_32 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x6_36 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x6_40 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x6_44 = x5;
	let mut t1 = [[0u8; 48]; 16];
	let t2 = core::mem::transmute::<R<2>, [u32; 32]>(x6_16);
	for j in 0..16 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t1[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8); (t1[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t2[16 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); (t1[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24); (t1[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28); (t1[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32); (t1[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36); (t1[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40); (t1[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44); }
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
	return res;
}

/// `one_level`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id388127f2b172b8d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z1; 8];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = R([vsubq_u32(t0[0], t1[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t4 + cat_w(t9, Z1);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 40);
	x7 = i051c5544fdb829b0(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z1;
		let t17: R<1> = R([vcgtq_u32(x5[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		let mut t19: R<1> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24: R<1> = R([vsubq_u32(x5[0], t1[0])]);
			let t25 = splat(4u32);
			let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
			let t27: R<1> = R([vaddq_u32(t23[0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t21 + cat_w(t28, Z1);
			let t30 = lda_u32(t29, t18);
			let t31 = i41adb8247628e496(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = R([vbslq_u32(t18[0], t31[0], t19[0])]);
		}
		t15 = R([vandq_u32(t15[0], t19[0])]);
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = R([vaddq_u32(x5[0], t15[0])]);
	}
	let mut t33 = live;
	loop {
		let t34: R<1>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 16];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i31094903b6b44f74(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
		} else {
			t34 = iafa774092d0910a3(l, lid0, t33, x1b, x1i);
		}
		let t39: R<1> = R([vcltq_u32(x6[0], t34[0])]);
		let t40: R<1> = R([vandq_u32(t33[0], t39[0])]);
		let mut t41: R<1> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x6[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, t40);
			let t52 = i41adb8247628e496(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = R([vbslq_u32(t40[0], t52[0], t41[0])]);
		}
		t33 = R([vandq_u32(t33[0], t41[0])]);
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = R([vsubq_u32(x6[0], t33[0])]);
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55: R<1> = R([vcltq_u32(x8[0], x6[0])]);
		t54 = R([vandq_u32(t54[0], t55[0])]);
		if !any(&t54) { break; }
		let t56: R<1> = R([vcneq_u32(x8[0], t11[0])]);
		let t57 = ix_on(t54, t2);
		let t58 = ld_u64(x1b as *const u8, t57, 64);
		let t59 = ix_on(t54, t2);
		let t60 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t59, 64);
		let t61 = splat(4u32);
		let t62: R<1> = R([vmulq_u32(t61[0], x8[0])]);
		let t63: R<1> = R([vaddq_u32(t60[0], t62[0])]);
		let t64: R<1> = R([t63[0]]);
		let t65 = t58 + cat_w(t64, Z1);
		let t66 = lda_u32(t65, t54);
		let t67: R<1> = R([vceqq_u32(t66[0], t1[0])]);
		let t68: R<1> = R([vandq_u32(t56[0], t67[0])]);
		let t69: R<1> = R([vandq_u32(t54[0], t68[0])]);
		{
			let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t69[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t69[0])]);
		}
		let t71: R<1> = R([vandq_u32(t54[0], live[0])]);
		let t72: R<1> = R([vaddq_u32(x8[0], t1[0])]);
		let t73 = x8;
		x8 = t72;
		t54 = R([vandq_u32(t54[0], live[0])]);
	}
	if any(&live) {
		let t74 = ix_on(live, t12);
		let t75 = ld_u64(x0b as *const u8, t74, 40);
		let t76 = ix_on(live, t12);
		let t77 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t76, 40);
		let t78 = ix_on(live, t12);
		let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 40);
		let t80 = i3ae1c9a0aef7b0ff(l, lid0, live, t75, t77, t79, x4, x7, x3);
		x10 = i5605a1ae00724536(l, lid0, live, t80.as_ptr() as *const u8, 0u32);
		let mut t81 = live;
		loop {
			let t82 = splat(4294967295u32);
			let t83: R<1> = R([vcneq_u32(x10[0], t82[0])]);
			t81 = R([vandq_u32(t81[0], t83[0])]);
			if !any(&t81) { break; }
			let t84 = ix_on(t81, t12);
			let t85 = ld_u64(x0b as *const u8, t84, 40);
			let t86 = ix_on(t81, t12);
			let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 40);
			x11 = i35c2d45e0abb7129(l, lid0, t81, t85, t87, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t88 = t81;
			loop {
				let t89: R<1> = R([vcltq_u32(x13[0], x6[0])]);
				let t90: R<1> = R([vmvnq_u32(x12[0])]);
				let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
				t88 = R([vandq_u32(t88[0], t91[0])]);
				if !any(&t88) { break; }
				let t92 = ix_on(t88, t2);
				let t93 = ld_u64(x1b as *const u8, t92, 64);
				let t94 = ix_on(t88, t2);
				let t95 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t94, 64);
				let t96 = splat(4u32);
				let t97: R<1> = R([vmulq_u32(t96[0], x13[0])]);
				let t98: R<1> = R([vaddq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([t98[0]]);
				let t100 = t93 + cat_w(t99, Z1);
				let t101 = lda_u32(t100, t88);
				let t102: R<1> = R([vcneq_u32(t101[0], t1[0])]);
				let t103: R<1> = R([vandq_u32(t88[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t2);
					let t106 = ld_u64(x1b as *const u8, t105, 64);
					let t107 = ix_on(t103, t2);
					let t108 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t107, 64);
					let t109: R<1> = R([vmulq_u32(t96[0], x13[0])]);
					let t110: R<1> = R([vaddq_u32(t108[0], t109[0])]);
					let t111: R<1> = R([t110[0]]);
					let t112 = t106 + cat_w(t111, Z1);
					let t113 = lda_u32(t112, t103);
					let t114 = i3c2fd6a4e63a2fcc(l, lid0, t103, x0b, x0i, t113, x3);
					let t115 = eq64(t114, x11);
					t104 = R([vbslq_u32(t103[0], t115[0], t104[0])]);
				}
				x12 = R([vbslq_u32(t88[0], t104[0], x12[0])]);
				let t116: R<1> = R([vandq_u32(t88[0], live[0])]);
				let t117 = x13;
				x13 = R([vsubq_u32(x13[0], t116[0])]);
			}
			let t118: R<1> = R([vmvnq_u32(x12[0])]);
			let t119: R<1> = R([vandq_u32(t81[0], t118[0])]);
			{
				let t120 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t119[0], t120[0], res[0])]);
				live = R([vbicq_u32(live[0], t119[0])]);
			}
			let t121: R<1> = R([vandq_u32(t81[0], live[0])]);
			x10 = i5605a1ae00724536(l, lid0, t121, t80.as_ptr() as *const u8, 0u32);
			t81 = R([vandq_u32(t81[0], live[0])]);
		}
		if any(&live) {
			let t122 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t122[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3957cb2441e3f89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i05d971dbe78ad06f(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `wave_filter_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id441bb6f431e4221(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if352d85262c0d3d9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if352d85262c0d3d9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4650edfb250ca89(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z1;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = ic32972c4114a8f9b(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5: R<1> = R([vcneq_u32(t4[0], t2[0])]);
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vcneq_u32(x3[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(t5[0], t7[0])]);
		t3 = R([vandq_u32(t3[0], t8[0])]);
		if !any(&t3) { break; }
		let t9: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t3[0], t9[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `wv_kernel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id46bae68a696b38f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (4u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (7u32)) {
			t1 = 1u32;
		} else {
			let t2: u32;
			if ((x0) == (8u32)) {
				t2 = 6u32;
			} else {
				t2 = x0;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `k0_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `rl_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id498eff907f92423(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(4294967295u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<1>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t8 = [0u32; 16];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				t5 = i7565f67111ae4a23(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12: R<1> = R([vcltq_u32(t11[0], t5[0])]);
			t4 = R([vandq_u32(t4[0], t12[0])]);
			if !any(&t4) { break; }
			let t13: R<1>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t16 = [0u32; 16];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
			} else {
				let t19 = splat(x2);
				t13 = i5fc9e3d704c246fd(l, lid0, t4, x0, t19, 0u32);
			}
			let t20: R<1> = R([vceqq_u32(t13[0], x1[0])]);
			let t21: R<1> = R([vandq_u32(t4[0], t20[0])]);
			{
				let t22 = splat(x2);
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4b06221d51aeabb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4f92de0a7d7b1fd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i0811a12302195364(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if83b8e17a12650f2(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	ia24cedc4624d8b5a(l, lid0, live, x0);
	x3 = if83b8e17a12650f2(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `live_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id55ee64a0e2e9091(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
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
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 40);
		let t6 = i134db8613b1ab0de(l, lid0, t0, t5, x3);
		x5 = i345083535ffa7d2e(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		let mut t9: R<1> = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 40);
			let t12 = i7bc7563cee853aa9(l, lid0, t8, t11, x1, x5);
			t9 = R([vbslq_u32(t8[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			res = R([vbslq_u32(t13[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_segments_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58535ca2e06e01c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i14eaa9677bd50713(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i14eaa9677bd50713(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_entries`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58af15ebada9a13(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		t0 = (a1.wrapping_add(36usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id592e9fd1849dd25(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = ic267aa2fe6fa075e(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i524ceb8a82eb5d04(l, lid0, live, x0);
	let t2 = core::mem::transmute::<R<2>, [u32; 32]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[16 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t7 = bits(&live);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t9 = bits(&live);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t11 = bits(&live);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12 = i096028717b329210(l, lid0, live, x2);
		let t13 = bits(&live);
		if t13 != 0 {
		    let j = 31 - t13.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t12)[j]);
		}
		let t14 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		let t15 = i919ded468555fc39(l, lid0, live, x0, t14);
		let t16 = bits(&live);
		if t16 != 0 {
		    let j = 31 - t16.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t15)[j]);
		}
		let t17 = ifffd04008e69d207(l, lid0, live, x2);
		let t18 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
		let t20 = bits(&live);
		if t20 != 0 {
		    let j = 31 - t20.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t19)[j]);
		}
		let t21 = x2 + splat64(344u64);
		let t22: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
		let t24 = bits(&live);
		if t24 != 0 {
		    let j = 31 - t24.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t23)[j]);
		}
		let t25 = x2 + splat64(348u64);
		let t26: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t27 = ldj_u32(|j| (t26[j] as *const u8) as *const u8);
		let t28 = bits(&live);
		if t28 != 0 {
		    let j = 31 - t28.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t27)[j]);
		}
		let t29 = x2 + splat64(344u64);
		let t30: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t31 = t29 + splat64(48u64);
		let t32: [usize; 16] = core::array::from_fn(|j| t30[j].wrapping_add(48u64 as u64 as usize));
		let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t31);
		let t34 = bits(&live);
		if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t33[16 + j] as u64) << 32 | t33[j] as u64) as u64 as usize as *const u8); }
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	let t35 = x2 + splat64(336u64);
	let t36: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38 = x2 + t37;
	let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t38);
	let t40 = bits(&live);
	if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t39[16 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8); }
	let t41 = x2 + splat64(344u64);
	let t42: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t43 = ldj_u64(|j| (t42[j] as *const u8) as *const u8);
	let t44 = x2 + t43;
	let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
	let t46 = bits(&live);
	if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t45[16 + j] as u64) << 32 | t45[j] as u64) as u64 as usize as *const u8); }
	let t47 = x2 + splat64(352u64);
	let t48: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
	let t50 = x2 + t49;
	let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t50);
	let t52 = bits(&live);
	if t52 != 0 { let j = 31 - t52.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t51[16 + j] as u64) << 32 | t51[j] as u64) as u64 as usize as *const u8); }
	let t53 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t53);
	let t54 = x2 + splat64(444u64);
	let t55: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
	let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
	let t57 = bits(&live);
	if t57 != 0 {
	    let j = 31 - t57.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t56)[j]);
	}
	let mut t58 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
	if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
		let t59 = x2 + splat64(392u64);
		let t60: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t61 = ldj_u64(|j| (t60[j] as *const u8) as *const u8);
		t58 = ne64(t61, splat64(0u64));
	}
	let mut t62 = Z2;
	let t63: R<1> = R([vandq_u32(live[0], t58[0])]);
	let t64: R<1> = R([vbicq_u32(live[0], t58[0])]);
	{
		let t65 = x2 + splat64(392u64);
		let t66: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t67 = ldj_u64(|j| (t66[j] as *const u8) as *const u8);
		let t68 = x2 + t67;
		t62 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t68[r], t62[r])));
	}
	{
		let t69 = splat64(0u64);
		t62 = R(core::array::from_fn(|r| vbslq_u32(t64[0], t69[r], t62[r])));
	}
	let t70 = core::mem::transmute::<R<2>, [u32; 32]>(t62);
	let t71 = bits(&live);
	if t71 != 0 { let j = 31 - t71.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t70[16 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8); }
	let t72 = i26a900c89fcabc81(l, lid0, live, x2);
	let t73 = bits(&live);
	if t73 != 0 {
	    let j = 31 - t73.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t72)[j]);
	}
	let t74: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t74 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t74 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t74);
	let t75 = x2 + splat64(432u64);
	let t76: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = bits(&live);
	if t78 != 0 {
	    let j = 31 - t78.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t77)[j]);
	}
	let t79 = x2 + splat64(436u64);
	let t80: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
	let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
	let t82 = bits(&live);
	if t82 != 0 {
	    let j = 31 - t82.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t81)[j]);
	}
	let t83 = x2 + splat64(432u64);
	let t84: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t85 = t83 + splat64(48u64);
	let t86: [usize; 16] = core::array::from_fn(|j| t84[j].wrapping_add(48u64 as u64 as usize));
	let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
	let t88 = bits(&live);
	if t88 != 0 { let j = 31 - t88.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t87[16 + j] as u64) << 32 | t87[j] as u64) as u64 as usize as *const u8); }
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5a76611d9de28ac(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x26: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x35: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x14, mut x15, mut x16, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x33, mut x34] = [Z1; 25];
	let mut x17 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = Z1;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		res = R([vbslq_u32(t9[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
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
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 88);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 88);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 88);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 88);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
				let mut t41 = [0u32; 16];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = i23753609bf7f5270(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t56: R<1> = R([vandq_u32(t21[0], t55[0])]);
			{
				res = R([vbslq_u32(t56[0], t6[0], res[0])]);
				live = R([vbicq_u32(live[0], t56[0])]);
			}
			let t57: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t57) {
				let t58 = ix_on(t57, t0);
				let t59 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t58, 88);
				let t60: R<1>;
				let t61 = bits(&t57);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t64 = [0u32; 16];
					let mut t65 = t61;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j]);
						t64[j] = t66;
					}
					t60 = core::mem::transmute::<[u32; 16], R<1>>(t64);
				} else {
					t60 = i4e7f85ed6c92bde8(l, lid0, t57, t59, x1);
				}
				let t67 = splat(4u32);
				x8 = R([vceqq_u32(t60[0], t67[0])]);
				let t68 = ix_on(t57, t0);
				let t69 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t68, 88);
				let t70: R<1>;
				let t71 = bits(&t57);
				if t71.count_ones() <= 2 {
					let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
					let t73 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t74 = [0u32; 16];
					let mut t75 = t71;
					while t75 != 0 {
						let j = t75.trailing_zeros() as usize;
						t75 &= t75 - 1;
						let t76 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t72[16 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], 2u32);
						t74[j] = t76;
					}
					t70 = core::mem::transmute::<[u32; 16], R<1>>(t74);
				} else {
					t70 = i5fc9e3d704c246fd(l, lid0, t57, t69, x5, 2u32);
				}
				x9 = t70;
				let t77: R<1> = R([vceqq_u32(x9[0], t7[0])]);
				let t78: R<1> = R([vandq_u32(x8[0], t77[0])]);
				let t79: R<1> = R([vandq_u32(t57[0], t78[0])]);
				{
					res = R([vbslq_u32(t79[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t79[0])]);
				}
				let t80: R<1> = R([vandq_u32(t57[0], live[0])]);
				if any(&t80) {
					let mut t81 = Z1;
					let t82: R<1> = R([vandq_u32(t80[0], x8[0])]);
					let t83: R<1> = R([vbicq_u32(t80[0], x8[0])]);
					if any(&t82) {
						let t84 = ix_on(t82, t0);
						let t85 = ld_u64(x0b as *const u8, t84, 88);
						let t86: R<1>;
						let t87 = bits(&t82);
						if t87.count_ones() <= 2 {
							let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
							let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let mut t90 = [0u32; 16];
							let mut t91 = t87;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j]);
								t90[j] = vgetq_lane_u32::<0>(t92[0]);
							}
							t86 = core::mem::transmute::<[u32; 16], R<1>>(t90);
						} else {
							t86 = i1076c85d08a18ff8(l, lid0, t82, t85, x9);
						}
						t81 = R([vbslq_u32(t82[0], t86[0], t81[0])]);
					}
					{
						t81 = R([vbslq_u32(t83[0], t6[0], t81[0])]);
					}
					x10 = t81;
					let t93 = ix_on(t80, t0);
					let t94 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t93, 88);
					let t95: R<1>;
					let t96 = bits(&t80);
					if t96.count_ones() <= 2 {
						let t97 = core::mem::transmute::<R<2>, [u32; 32]>(t94);
						let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t99 = [0u32; 16];
						let mut t100 = t96;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t102 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t97[16 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t101, t98[j]);
							t99[j] = t102;
						}
						t95 = core::mem::transmute::<[u32; 16], R<1>>(t99);
					} else {
						t95 = i633422854b9495ab(l, lid0, t80, t94, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x11 = t95;
					let t103 = i15e852446dc57311(l, lid0, t80, x0b, x0i, x1, x5, x7);
					x13 = i5605a1ae00724536(l, lid0, t80, t103.as_ptr() as *const u8, 0u32);
					let mut t104 = t80;
					loop {
						let t105: R<1> = R([vcneq_u32(x13[0], t7[0])]);
						t104 = R([vandq_u32(t104[0], t105[0])]);
						if !any(&t104) { break; }
						let mut t106 = Z1;
						let t107: R<1> = R([vandq_u32(t104[0], x8[0])]);
						let mut t108: R<1> = x8;
						if any(&t107) {
							let t109: R<1> = R([vcgeq_u32(x13[0], x10[0])]);
							let t110: R<1> = R([vbicq_u32(t107[0], t109[0])]);
							let mut t111: R<1> = t109;
							if any(&t110) {
								let t112 = ix_on(t110, t0);
								let t113 = ld_u64(x0b as *const u8, t112, 88);
								let t114 = i7bc7563cee853aa9(l, lid0, t110, t113, x9, x13);
								let t115: R<1> = R([vmvnq_u32(t114[0])]);
								t111 = R([vbslq_u32(t110[0], t115[0], t111[0])]);
							}
							t108 = R([vbslq_u32(t107[0], t111[0], t108[0])]);
						}
						let t116: R<1> = R([vandq_u32(t104[0], t108[0])]);
						if any(&t116) {
							t106 = R([vorrq_u32(t106[0], t116[0])]);
						}
						let t117: R<1> = R([vbicq_u32(vandq_u32(t104[0], live[0]), t106[0])]);
						if any(&t117) {
							let t118 = ieea6679302a50dfe(l, lid0, t117, x0b, x0i, x1, x5, x7, x13);
							let t119: R<1> = R([vmvnq_u32(t118[0])]);
							let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
							if any(&t120) {
								t106 = R([vorrq_u32(t106[0], t120[0])]);
							}
							let t121: R<1> = R([vbicq_u32(vandq_u32(t117[0], live[0]), t106[0])]);
							if any(&t121) {
								let t122: R<1> = R([vcneq_u32(x11[0], t7[0])]);
								let t123: R<1> = R([vandq_u32(t121[0], t122[0])]);
								let mut t124: R<1> = t122;
								if any(&t123) {
									let t125 = ix_on(t123, t0);
									let t126 = ld_u64(x0b as *const u8, t125, 88);
									let t127 = ix_on(t123, t0);
									let t128 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t127, 88);
									let t129 = i6ffff27b1040a31a(l, lid0, t123, t126, t128, x0b.wrapping_add(40u64 as usize), x0i, x5, x11, x7, x13);
									let t130: R<1> = R([vmvnq_u32(t129[0])]);
									t124 = R([vbslq_u32(t123[0], t130[0], t124[0])]);
								}
								let t131: R<1> = R([vandq_u32(t121[0], t124[0])]);
								if any(&t131) {
									t106 = R([vorrq_u32(t106[0], t131[0])]);
								}
								let t132: R<1> = R([vbicq_u32(vandq_u32(t121[0], live[0]), t106[0])]);
								if any(&t132) {
									let t133: R<1>;
									let t134 = bits(&t132);
									if t134.count_ones() <= 2 {
										let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
										let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t138 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t139 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t140 = [0u32; 16];
										let mut t141 = t134;
										while t141 != 0 {
											let j = t141.trailing_zeros() as usize;
											t141 &= t141 - 1;
											let t142 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t135[j], t136[j], 1i32, ((t137[16 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8, t138[j], t139[j]);
											t140[j] = t142;
										}
										t133 = core::mem::transmute::<[u32; 16], R<1>>(t140);
									} else {
										let t143 = splat(1i32 as u32);
										t133 = i212f76536f2d5c7a(l, lid0, t132, x0b, x0i, x1, x13, t143, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t132[0], t133[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t132[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t132[0])]);
									}
								}
							}
						}
						let t144: R<1> = R([vandq_u32(t104[0], live[0])]);
						let t145 = i5605a1ae00724536(l, lid0, t144, t103.as_ptr() as *const u8, 0u32);
						x13 = R([vbslq_u32(t144[0], t145[0], x13[0])]);
						t104 = R([vandq_u32(t104[0], live[0])]);
					}
					let t146: R<1> = R([vandq_u32(t80[0], live[0])]);
					if any(&t146) {
						res = R([vbslq_u32(t146[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t146[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t147 = ix_on(live, t0);
			let t148 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t147, 88);
			let t149: R<1>;
			let t150 = bits(&live);
			if t150.count_ones() <= 2 {
				let t151 = core::mem::transmute::<R<2>, [u32; 32]>(t148);
				let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t153 = [0u32; 16];
				let mut t154 = t150;
				while t154 != 0 {
					let j = t154.trailing_zeros() as usize;
					t154 &= t154 - 1;
					let t155: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t156 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t151[16 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8, t155, t152[j]);
					t153[j] = t156;
				}
				t149 = core::mem::transmute::<[u32; 16], R<1>>(t153);
			} else {
				t149 = ie2eafda16d6e3230(l, lid0, live, t148, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x14 = t149;
			let t157: R<1> = R([vcneq_u32(x14[0], t7[0])]);
			let t158: R<1> = R([vandq_u32(live[0], t157[0])]);
			if any(&t158) {
				let t159: R<1>;
				let t160 = bits(&t158);
				if t160.count_ones() <= 2 {
					let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t162 = [0u32; 16];
					let mut t163 = t160;
					while t163 != 0 {
						let j = t163.trailing_zeros() as usize;
						t163 &= t163 - 1;
						let t164: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t165 = i652e6620f433241a(l, lid0, splat(u32::MAX), t164, t161[j]);
						t162[j] = t165;
					}
					t159 = core::mem::transmute::<[u32; 16], R<1>>(t162);
				} else {
					t159 = i9f7bdbe58f46332b(l, lid0, t158, x0b.wrapping_add(40u64 as usize), x0i, x14);
				}
				x15 = t159;
				let t166: R<1>;
				let t167 = bits(&t158);
				if t167.count_ones() <= 2 {
					let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t169 = [0u32; 16];
					let mut t170 = t167;
					while t170 != 0 {
						let j = t170.trailing_zeros() as usize;
						t170 &= t170 - 1;
						let t171: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t172 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t171, t168[j]);
						t169[j] = t172;
					}
					t166 = core::mem::transmute::<[u32; 16], R<1>>(t169);
				} else {
					t166 = i96b5d874534095ab(l, lid0, t158, x0b.wrapping_add(40u64 as usize), x0i, x14);
				}
				x16 = t166;
				let t173: R<1> = R([vcgeq_u32(x15[0], x16[0])]);
				let t174: R<1> = R([vandq_u32(t158[0], t173[0])]);
				{
					res = R([vbslq_u32(t174[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t174[0])]);
				}
				let t175: R<1> = R([vandq_u32(t158[0], live[0])]);
				if any(&t175) {
					let t176 = ix_on(t175, t0);
					let t177 = ld_u64(x0b as *const u8, t176, 88);
					let t178: R<2>;
					let t179 = bits(&t175);
					if t179.count_ones() <= 2 {
						let t180 = core::mem::transmute::<R<2>, [u32; 32]>(t177);
						let t181 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
						let mut t182 = [0u32; 32];
						let mut t183 = t179;
						while t183 != 0 {
							let j = t183.trailing_zeros() as usize;
							t183 &= t183 - 1;
							let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t185 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t180[16 + j] as u64) << 32 | t180[j] as u64) as usize as *const u8, t184, t181[j]);
							let t186: u64 = t185 as usize as u64;
							t182[j] = t186 as u32;
							t182[16 + j] = (t186 >> 32) as u32;
						}
						t178 = core::mem::transmute::<[u32; 32], R<2>>(t182);
					} else {
						t178 = i38b11d8700c3f011(l, lid0, t175, t177, x0b.wrapping_add(40u64 as usize), x0i, x14);
					}
					x17 = t178;
					let t187 = addrs_w(x17, t175);
					x18 = x15;
					let mut t188 = t175;
					loop {
						let t189: R<1> = R([vcltq_u32(x18[0], x16[0])]);
						t188 = R([vandq_u32(t188[0], t189[0])]);
						if !any(&t188) { break; }
						let mut t190 = Z1;
						let t191 = ieaae13b614197faa(l, lid0, t188, x0b, x0i, x1, x17, x18);
						let t192: R<1> = R([vmvnq_u32(t191[0])]);
						let t193: R<1> = R([vandq_u32(t188[0], t192[0])]);
						if any(&t193) {
							t190 = R([vorrq_u32(t190[0], t193[0])]);
						}
						let t194: R<1> = R([vbicq_u32(vandq_u32(t188[0], live[0]), t190[0])]);
						if any(&t194) {
							let t195: R<1>;
							let t196 = bits(&t194);
							if t196.count_ones() <= 2 {
								let t197 = core::mem::transmute::<R<2>, [u32; 32]>(x17);
								let t198 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
								let mut t199 = [0u32; 16];
								let mut t200 = t196;
								while t200 != 0 {
									let j = t200.trailing_zeros() as usize;
									t200 &= t200 - 1;
									let t201 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t197[16 + j] as u64) << 32 | t197[j] as u64) as usize as *const u8, t198[j]);
									t199[j] = t201 as u32;
								}
								t195 = core::mem::transmute::<[u32; 16], R<1>>(t199);
							} else {
								t195 = i1c16358baa90b734(l, lid0, t194, x17, x18);
							}
							let t202: R<1>;
							let t203 = bits(&t194);
							if t203.count_ones() <= 2 {
								let t204 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t205 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
								let t206 = core::mem::transmute::<R<1>, [u32; 16]>(t195);
								let t207 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t208 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t209 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t210 = [0u32; 16];
								let mut t211 = t203;
								while t211 != 0 {
									let j = t211.trailing_zeros() as usize;
									t211 &= t211 - 1;
									let t212 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t204[j], t205[j], t206[j] as i32, ((t207[16 + j] as u64) << 32 | t207[j] as u64) as usize as *const u8, t208[j], t209[j]);
									t210[j] = t212;
								}
								t202 = core::mem::transmute::<[u32; 16], R<1>>(t210);
							} else {
								t202 = i212f76536f2d5c7a(l, lid0, t194, x0b, x0i, x1, x18, t195, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t194[0], t202[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t194[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t194[0])]);
							}
						}
						let t213: R<1> = R([vandq_u32(t188[0], live[0])]);
						let t214 = x18;
						x18 = R([vsubq_u32(x18[0], t213[0])]);
						t188 = R([vandq_u32(t188[0], live[0])]);
					}
					let t215: R<1> = R([vandq_u32(t175[0], live[0])]);
					if any(&t215) {
						res = R([vbslq_u32(t215[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t215[0])]);
					}
				}
			}
			if any(&live) {
				let t216: R<1>;
				let t217 = bits(&live);
				if t217.count_ones() <= 2 {
					let mut t218 = [0u32; 16];
					let mut t219 = t217;
					while t219 != 0 {
						let j = t219.trailing_zeros() as usize;
						t219 &= t219 - 1;
						let t220: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t221 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t220);
						t218[j] = if t221 { u32::MAX } else { 0 };
					}
					t216 = core::mem::transmute::<[u32; 16], R<1>>(t218);
				} else {
					t216 = i8e38b58981893d2e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t222: R<1> = R([vmvnq_u32(t216[0])]);
				let t223: R<1> = R([vandq_u32(live[0], t222[0])]);
				{
					res = R([vbslq_u32(t223[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t223[0])]);
				}
				if any(&live) {
					let t224 = ix_on(live, t0);
					let t225 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t224, 88);
					let t226: R<1>;
					let t227 = bits(&live);
					if t227.count_ones() <= 2 {
						let t228 = core::mem::transmute::<R<2>, [u32; 32]>(t225);
						let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t230 = [0u32; 16];
						let mut t231 = t227;
						while t231 != 0 {
							let j = t231.trailing_zeros() as usize;
							t231 &= t231 - 1;
							let t232 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t228[16 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, t229[j], 2u32);
							t230[j] = t232;
						}
						t226 = core::mem::transmute::<[u32; 16], R<1>>(t230);
					} else {
						t226 = i5fc9e3d704c246fd(l, lid0, live, t225, x5, 2u32);
					}
					x19 = R([vbslq_u32(live[0], t226[0], x19[0])]);
					let t233 = ix_on(live, t0);
					let t234 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t233, 88);
					let t235: R<1>;
					let t236 = bits(&live);
					if t236.count_ones() <= 2 {
						let t237 = core::mem::transmute::<R<2>, [u32; 32]>(t234);
						let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t239 = [0u32; 16];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t237[16 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t238[j], 3u32);
							t239[j] = t241;
						}
						t235 = core::mem::transmute::<[u32; 16], R<1>>(t239);
					} else {
						t235 = i5fc9e3d704c246fd(l, lid0, live, t234, x5, 3u32);
					}
					x20 = t235;
					let t242 = ix_on(live, t0);
					let t243 = ld_u64(x0b as *const u8, t242, 88);
					let t244: R<1>;
					let t245 = bits(&live);
					if t245.count_ones() <= 2 {
						let t246 = core::mem::transmute::<R<2>, [u32; 32]>(t243);
						let t247 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let mut t248 = [0u32; 16];
						let mut t249 = t245;
						while t249 != 0 {
							let j = t249.trailing_zeros() as usize;
							t249 &= t249 - 1;
							let t250 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t246[16 + j] as u64) << 32 | t246[j] as u64) as usize as *const u8, t247[j]);
							t248[j] = vgetq_lane_u32::<0>(t250[0]);
						}
						t244 = core::mem::transmute::<[u32; 16], R<1>>(t248);
					} else {
						t244 = i1076c85d08a18ff8(l, lid0, live, t243, x19);
					}
					x21 = t244;
					let t251 = ix_on(live, t0);
					let t252 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t251, 88);
					let t253: R<1>;
					let t254 = bits(&live);
					if t254.count_ones() <= 2 {
						let t255 = core::mem::transmute::<R<2>, [u32; 32]>(t252);
						let t256 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t257 = [0u32; 16];
						let mut t258 = t254;
						while t258 != 0 {
							let j = t258.trailing_zeros() as usize;
							t258 &= t258 - 1;
							let t259 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t255[16 + j] as u64) << 32 | t255[j] as u64) as usize as *const u8, t256[j]);
							t257[j] = if t259 { u32::MAX } else { 0 };
						}
						t253 = core::mem::transmute::<[u32; 16], R<1>>(t257);
					} else {
						t253 = i9b718872bf565273(l, lid0, live, t252, x1);
					}
					let mut t260 = Z1;
					let t261: R<1> = R([vandq_u32(live[0], t253[0])]);
					let t262: R<1> = R([vbicq_u32(live[0], t253[0])]);
					{
						let t263 = splat((-1i32) as u32);
						t260 = R([vbslq_u32(t261[0], t263[0], t260[0])]);
					}
					{
						let t264 = splat(1i32 as u32);
						t260 = R([vbslq_u32(t262[0], t264[0], t260[0])]);
					}
					x22 = t260;
					let t265: R<1>;
					let t266 = bits(&live);
					if t266.count_ones() <= 2 {
						let mut t267 = [0u32; 16];
						let mut t268 = t266;
						while t268 != 0 {
							let j = t268.trailing_zeros() as usize;
							t268 &= t268 - 1;
							let t269 = i01089102cb6f5ae7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t267[j] = vgetq_lane_u32::<0>(t269[0]);
						}
						t265 = core::mem::transmute::<[u32; 16], R<1>>(t267);
					} else {
						t265 = ib4d838bf73f2190d(l, lid0, live, x0b, x0i);
					}
					x23 = R([vbslq_u32(live[0], t265[0], x23[0])]);
					let t270: R<1>;
					let t271 = bits(&live);
					if t271.count_ones() <= 2 {
						let t272 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
						let t273 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t274 = [0u32; 16];
						let mut t275 = t271;
						while t275 != 0 {
							let j = t275.trailing_zeros() as usize;
							t275 &= t275 - 1;
							let t276: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t277 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t276, t272[j] as i32, t273[j] != 0);
							t274[j] = if t277 { u32::MAX } else { 0 };
						}
						t270 = core::mem::transmute::<[u32; 16], R<1>>(t274);
					} else {
						t270 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x22, x23);
					}
					x24 = t270;
					let t278: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
					let t279: R<1>;
					let t280 = bits(&live);
					if t280.count_ones() <= 2 {
						let t281 = core::mem::transmute::<R<1>, [u32; 16]>(t278);
						let t282 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t283 = [0u32; 16];
						let mut t284 = t280;
						while t284 != 0 {
							let j = t284.trailing_zeros() as usize;
							t284 &= t284 - 1;
							let t285: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t286 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t285, t281[j] as i32, t282[j] != 0);
							t283[j] = if t286 { u32::MAX } else { 0 };
						}
						t279 = core::mem::transmute::<[u32; 16], R<1>>(t283);
					} else {
						t279 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t278, x23);
					}
					x25 = t279;
					let t287: R<1> = R([vceqq_u32(x20[0], t7[0])]);
					let t288: R<1> = R([vandq_u32(live[0], t287[0])]);
					if any(&t288) {
						let t289: R<1> = R([vceqq_u32(x19[0], t7[0])]);
						let t290: R<1> = R([vmvnq_u32(x25[0])]);
						let t291: R<1> = R([vorrq_u32(t289[0], t290[0])]);
						let t292: R<1> = R([vandq_u32(t288[0], t291[0])]);
						{
							res = R([vbslq_u32(t292[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t292[0])]);
						}
						let t293: R<1> = R([vandq_u32(t288[0], live[0])]);
						if any(&t293) {
							let t294 = ix_on(t293, t0);
							let t295 = ld_u64(x0b as *const u8, t294, 88);
							let t296 = i3eb5ce835ddec95b(l, lid0, t293, t295, x19);
							x27 = i5605a1ae00724536(l, lid0, t293, t296.as_ptr() as *const u8, 0u32);
							let mut t297 = t293;
							loop {
								let t298: R<1> = R([vcneq_u32(x27[0], t7[0])]);
								t297 = R([vandq_u32(t297[0], t298[0])]);
								if !any(&t297) { break; }
								let mut t299 = Z1;
								let t300 = ieea6679302a50dfe(l, lid0, t297, x0b, x0i, x1, x5, x19, x27);
								let t301: R<1> = R([vmvnq_u32(t300[0])]);
								let t302: R<1> = R([vbicq_u32(t297[0], t301[0])]);
								let mut t303: R<1> = t301;
								if any(&t302) {
									let t304 = i8a5ef8573d8f9e52(l, lid0, t302, x0b, x0i, x1, x5, x27, -1i32);
									let t305: R<1> = R([vmvnq_u32(t304[0])]);
									t303 = R([vbslq_u32(t302[0], t305[0], t303[0])]);
								}
								let t306: R<1> = R([vandq_u32(t297[0], t303[0])]);
								if any(&t306) {
									t299 = R([vorrq_u32(t299[0], t306[0])]);
								}
								let t307: R<1> = R([vbicq_u32(vandq_u32(t297[0], live[0]), t299[0])]);
								if any(&t307) {
									let t308: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
									let t309: R<1>;
									let t310 = bits(&t307);
									if t310.count_ones() <= 2 {
										let t311 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t312 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
										let t313 = core::mem::transmute::<R<1>, [u32; 16]>(t308);
										let t314 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t315 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t316 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t317 = [0u32; 16];
										let mut t318 = t310;
										while t318 != 0 {
											let j = t318.trailing_zeros() as usize;
											t318 &= t318 - 1;
											let t319 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t311[j], t312[j], t313[j] as i32, ((t314[16 + j] as u64) << 32 | t314[j] as u64) as usize as *const u8, t315[j], t316[j]);
											t317[j] = t319;
										}
										t309 = core::mem::transmute::<[u32; 16], R<1>>(t317);
									} else {
										t309 = i212f76536f2d5c7a(l, lid0, t307, x0b, x0i, x1, x27, t308, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t307[0], t309[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t307[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t307[0])]);
									}
								}
								let t320: R<1> = R([vandq_u32(t297[0], live[0])]);
								let t321 = i5605a1ae00724536(l, lid0, t320, t296.as_ptr() as *const u8, 0u32);
								x27 = R([vbslq_u32(t320[0], t321[0], x27[0])]);
								t297 = R([vandq_u32(t297[0], live[0])]);
							}
							let t322: R<1> = R([vandq_u32(t293[0], live[0])]);
							if any(&t322) {
								res = R([vbslq_u32(t322[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t322[0])]);
							}
						}
					}
					if any(&live) {
						x28 = R([vbslq_u32(live[0], x21[0], x28[0])]);
						let mut t323 = Z1;
						let t324: R<1> = R([vandq_u32(live[0], x24[0])]);
						let t325: R<1> = R([vbicq_u32(live[0], x24[0])]);
						if any(&t324) {
							let t326 = ix_on(t324, t0);
							let t327 = ld_u64(x0b as *const u8, t326, 88);
							let t328: R<1>;
							let t329 = bits(&t324);
							if t329.count_ones() <= 2 {
								let t330 = core::mem::transmute::<R<2>, [u32; 32]>(t327);
								let t331 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t332 = [0u32; 16];
								let mut t333 = t329;
								while t333 != 0 {
									let j = t333.trailing_zeros() as usize;
									t333 &= t333 - 1;
									let t334 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t330[16 + j] as u64) << 32 | t330[j] as u64) as usize as *const u8, t331[j]);
									t332[j] = vgetq_lane_u32::<0>(t334[0]);
								}
								t328 = core::mem::transmute::<[u32; 16], R<1>>(t332);
							} else {
								t328 = i1076c85d08a18ff8(l, lid0, t324, t327, x20);
							}
							t323 = R([vbslq_u32(t324[0], t328[0], t323[0])]);
						}
						{
							t323 = R([vbslq_u32(t325[0], x21[0], t323[0])]);
						}
						x29 = R([vbslq_u32(live[0], t323[0], x29[0])]);
						let mut t335 = live;
						loop {
							let t336: R<1> = R([vcltq_u32(x28[0], x29[0])]);
							t335 = R([vandq_u32(t335[0], t336[0])]);
							if !any(&t335) { break; }
							let mut t337 = Z1;
							let t338 = ix_on(t335, t0);
							let t339 = ld_u64(x0b as *const u8, t338, 88);
							let t340 = i7bc7563cee853aa9(l, lid0, t335, t339, x20, x28);
							let t341: R<1> = R([vmvnq_u32(t340[0])]);
							let t342: R<1> = R([vbicq_u32(t335[0], t341[0])]);
							let mut t343: R<1> = t341;
							if any(&t342) {
								let t344 = ieea6679302a50dfe(l, lid0, t342, x0b, x0i, x1, x5, x20, x28);
								let t345: R<1> = R([vmvnq_u32(t344[0])]);
								t343 = R([vbslq_u32(t342[0], t345[0], t343[0])]);
							}
							let t346: R<1> = R([vbicq_u32(t335[0], t343[0])]);
							let mut t347: R<1> = t343;
							if any(&t346) {
								let t348 = i8a5ef8573d8f9e52(l, lid0, t346, x0b, x0i, x1, x5, x28, 1i32);
								let t349: R<1> = R([vmvnq_u32(t348[0])]);
								t347 = R([vbslq_u32(t346[0], t349[0], t347[0])]);
							}
							let t350: R<1> = R([vandq_u32(t335[0], t347[0])]);
							if any(&t350) {
								t337 = R([vorrq_u32(t337[0], t350[0])]);
							}
							let t351: R<1> = R([vbicq_u32(vandq_u32(t335[0], live[0]), t337[0])]);
							if any(&t351) {
								let t352: R<1>;
								let t353 = bits(&t351);
								if t353.count_ones() <= 2 {
									let t354 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t355 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
									let t356 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
									let t357 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t358 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t359 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t360 = [0u32; 16];
									let mut t361 = t353;
									while t361 != 0 {
										let j = t361.trailing_zeros() as usize;
										t361 &= t361 - 1;
										let t362 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t354[j], t355[j], t356[j] as i32, ((t357[16 + j] as u64) << 32 | t357[j] as u64) as usize as *const u8, t358[j], t359[j]);
										t360[j] = t362;
									}
									t352 = core::mem::transmute::<[u32; 16], R<1>>(t360);
								} else {
									t352 = i212f76536f2d5c7a(l, lid0, t351, x0b, x0i, x1, x28, x22, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t351[0], t352[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t351[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t351[0])]);
								}
							}
							let t363: R<1> = R([vandq_u32(t335[0], live[0])]);
							let t364 = x28;
							x28 = R([vsubq_u32(x28[0], t363[0])]);
							t335 = R([vandq_u32(t335[0], live[0])]);
						}
						if any(&live) {
							let t365: R<1> = R([vceqq_u32(x19[0], t7[0])]);
							let t366: R<1> = R([vmvnq_u32(x25[0])]);
							let t367: R<1> = R([vorrq_u32(t365[0], t366[0])]);
							let t368: R<1> = R([vandq_u32(live[0], t367[0])]);
							{
								res = R([vbslq_u32(t368[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t368[0])]);
							}
							if any(&live) {
								x30 = R([vbslq_u32(live[0], x20[0], x30[0])]);
								let mut t369 = live;
								loop {
									let t370: R<1> = R([vcneq_u32(x30[0], t7[0])]);
									let t371: R<1> = R([vcneq_u32(x30[0], x19[0])]);
									let t372: R<1> = R([vandq_u32(t370[0], t371[0])]);
									t369 = R([vandq_u32(t369[0], t372[0])]);
									if !any(&t369) { break; }
									let t373 = ix_on(t369, t0);
									let t374 = ld_u64(x0b as *const u8, t373, 88);
									let t375 = i134db8613b1ab0de(l, lid0, t369, t374, x30);
									let t376 = iota(0u32);
									let t377 = ix_on(t369, t376);
									let t378 = ld_u32((t375.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t377, 80);
									x30 = R([vbslq_u32(t369[0], t378[0], x30[0])]);
								}
								let t379: R<1> = R([vceqq_u32(x30[0], x19[0])]);
								let t380: R<1> = R([vandq_u32(live[0], t379[0])]);
								if any(&t380) {
									x30 = x20;
									let mut t381 = t380;
									loop {
										let t382: R<1> = R([vcneq_u32(x30[0], x19[0])]);
										t381 = R([vandq_u32(t381[0], t382[0])]);
										if !any(&t381) { break; }
										let mut t383 = Z1;
										let t384 = ix_on(t381, t0);
										let t385 = ld_u64(x0b as *const u8, t384, 88);
										let t386 = i134db8613b1ab0de(l, lid0, t381, t385, x30);
										x32 = 0u32;
										let t387: R<1>;
										let t388 = bits(&t381);
										if t388.count_ones() <= 2 {
											let mut t389 = [0u32; 16];
											let mut t390 = t388;
											while t390 != 0 {
												let j = t390.trailing_zeros() as usize;
												t390 &= t390 - 1;
												let t391: *const u8 = ((t386.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t392 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t391);
												t389[j] = t392;
											}
											t387 = core::mem::transmute::<[u32; 16], R<1>>(t389);
										} else {
											t387 = i042de1e4b481dca5(l, lid0, t381, t386.as_ptr() as *const u8, 0u32);
										}
										x33 = t387;
										let mut t393 = t381;
										loop {
											let t394 = splat(x32);
											let t395: R<1> = R([vcltq_u32(t394[0], x33[0])]);
											t393 = R([vandq_u32(t393[0], t395[0])]);
											if !any(&t393) { break; }
											let mut t396 = Z1;
											let t397 = ix_on(t393, t0);
											let t398 = ld_u64(x0b as *const u8, t397, 88);
											let t399 = splat(x32);
											x34 = i153c5dcbe3832841(l, lid0, t393, t398, t386.as_ptr() as *const u8, 0u32, t399);
											let t400: R<1> = R([vceqq_u32(x34[0], t7[0])]);
											let t401: R<1> = R([vcgeq_u32(x34[0], x21[0])]);
											let t402: R<1> = R([vorrq_u32(t400[0], t401[0])]);
											let t403: R<1> = R([vbicq_u32(t393[0], t402[0])]);
											let mut t404: R<1> = t402;
											if any(&t403) {
												let t405 = ix_on(t403, t0);
												let t406 = ld_u64(x0b as *const u8, t405, 88);
												let t407 = iota(0u32);
												let t408 = ix_on(t403, t407);
												let t409 = ld_u32((t386.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t408, 80);
												let t410 = i7bc7563cee853aa9(l, lid0, t403, t406, t409, x34);
												let t411: R<1> = R([vmvnq_u32(t410[0])]);
												t404 = R([vbslq_u32(t403[0], t411[0], t404[0])]);
											}
											let t412: R<1> = R([vbicq_u32(t393[0], t404[0])]);
											let mut t413: R<1> = t404;
											if any(&t412) {
												let t414 = ieea6679302a50dfe(l, lid0, t412, x0b, x0i, x1, x5, x19, x34);
												let t415: R<1> = R([vmvnq_u32(t414[0])]);
												t413 = R([vbslq_u32(t412[0], t415[0], t413[0])]);
											}
											let t416: R<1> = R([vbicq_u32(t393[0], t413[0])]);
											let mut t417: R<1> = t413;
											if any(&t416) {
												let t418 = i8a5ef8573d8f9e52(l, lid0, t416, x0b, x0i, x1, x5, x34, -1i32);
												let t419: R<1> = R([vmvnq_u32(t418[0])]);
												t417 = R([vbslq_u32(t416[0], t419[0], t417[0])]);
											}
											let t420: R<1> = R([vandq_u32(t393[0], t417[0])]);
											if any(&t420) {
												t396 = R([vorrq_u32(t396[0], t420[0])]);
											}
											let t421: R<1> = R([vbicq_u32(vandq_u32(t393[0], live[0]), t396[0])]);
											if any(&t421) {
												let t422: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
												let t423: R<1>;
												let t424 = bits(&t421);
												if t424.count_ones() <= 2 {
													let t425 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t426 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
													let t427 = core::mem::transmute::<R<1>, [u32; 16]>(t422);
													let t428 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t429 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t430 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t431 = [0u32; 16];
													let mut t432 = t424;
													while t432 != 0 {
														let j = t432.trailing_zeros() as usize;
														t432 &= t432 - 1;
														let t433 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t425[j], t426[j], t427[j] as i32, ((t428[16 + j] as u64) << 32 | t428[j] as u64) as usize as *const u8, t429[j], t430[j]);
														t431[j] = t433;
													}
													t423 = core::mem::transmute::<[u32; 16], R<1>>(t431);
												} else {
													t423 = i212f76536f2d5c7a(l, lid0, t421, x0b, x0i, x1, x34, t422, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t421[0], t423[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t421[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t421[0])]);
												}
											}
											let t434: R<1> = R([vandq_u32(t393[0], live[0])]);
											let t435 = x32;
											x32 = x32.wrapping_add(1u32);
											t393 = R([vandq_u32(t393[0], live[0])]);
										}
										let t436: R<1> = R([vbicq_u32(vandq_u32(t381[0], live[0]), t383[0])]);
										if any(&t436) {
											let t437 = iota(0u32);
											let t438 = ix_on(t436, t437);
											let t439 = ld_u32((t386.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t438, 80);
											x30 = R([vbslq_u32(t436[0], t439[0], x30[0])]);
										}
										let t440: R<1> = R([vandq_u32(t381[0], live[0])]);
										t381 = R([vandq_u32(t381[0], live[0])]);
									}
									let t441: R<1> = R([vandq_u32(t380[0], live[0])]);
									if any(&t441) {
										res = R([vbslq_u32(t441[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t441[0])]);
									}
								}
								if any(&live) {
									x35 = 0u32;
									let mut t442 = live;
									loop {
										let t443 = splat(x35);
										let t444: R<1> = R([vcltq_u32(t443[0], x21[0])]);
										t442 = R([vandq_u32(t442[0], t444[0])]);
										if !any(&t442) { break; }
										let mut t445 = Z1;
										let t446 = ix_on(t442, t0);
										let t447 = ld_u64(x0b as *const u8, t446, 88);
										let t448 = splat(x35);
										let t449 = i7bc7563cee853aa9(l, lid0, t442, t447, x19, t448);
										let t450: R<1> = R([vmvnq_u32(t449[0])]);
										let t451: R<1> = R([vbicq_u32(t442[0], t450[0])]);
										let mut t452: R<1> = t450;
										if any(&t451) {
											let t453 = ix_on(t451, t0);
											let t454 = ld_u64(x0b as *const u8, t453, 88);
											let t455 = splat(x35);
											let t456 = i7bc7563cee853aa9(l, lid0, t451, t454, x20, t455);
											t452 = R([vbslq_u32(t451[0], t456[0], t452[0])]);
										}
										let t457: R<1> = R([vbicq_u32(t442[0], t452[0])]);
										let mut t458: R<1> = t452;
										if any(&t457) {
											let t459 = splat(x35);
											let t460 = ieea6679302a50dfe(l, lid0, t457, x0b, x0i, x1, x5, x19, t459);
											let t461: R<1> = R([vmvnq_u32(t460[0])]);
											t458 = R([vbslq_u32(t457[0], t461[0], t458[0])]);
										}
										let t462: R<1> = R([vbicq_u32(t442[0], t458[0])]);
										let mut t463: R<1> = t458;
										if any(&t462) {
											let t464 = splat(x35);
											let t465 = i8a5ef8573d8f9e52(l, lid0, t462, x0b, x0i, x1, x5, t464, -1i32);
											let t466: R<1> = R([vmvnq_u32(t465[0])]);
											t463 = R([vbslq_u32(t462[0], t466[0], t463[0])]);
										}
										let t467: R<1> = R([vandq_u32(t442[0], t463[0])]);
										if any(&t467) {
											t445 = R([vorrq_u32(t445[0], t467[0])]);
										}
										let t468: R<1> = R([vbicq_u32(vandq_u32(t442[0], live[0]), t445[0])]);
										if any(&t468) {
											let t469: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
											let t470: R<1>;
											let t471 = bits(&t468);
											if t471.count_ones() <= 2 {
												let t472 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t473 = core::mem::transmute::<R<1>, [u32; 16]>(t469);
												let t474 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t475 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t476 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t477 = [0u32; 16];
												let mut t478 = t471;
												while t478 != 0 {
													let j = t478.trailing_zeros() as usize;
													t478 &= t478 - 1;
													let t479 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t472[j], x35, t473[j] as i32, ((t474[16 + j] as u64) << 32 | t474[j] as u64) as usize as *const u8, t475[j], t476[j]);
													t477[j] = t479;
												}
												t470 = core::mem::transmute::<[u32; 16], R<1>>(t477);
											} else {
												let t480 = splat(x35);
												t470 = i212f76536f2d5c7a(l, lid0, t468, x0b, x0i, x1, t480, t469, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t468[0], t470[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t468[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t468[0])]);
											}
										}
										let t481: R<1> = R([vandq_u32(t442[0], live[0])]);
										let t482 = x35;
										x35 = x35.wrapping_add(1u32);
										t442 = R([vandq_u32(t442[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x6[0], res[0])]);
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

/// `choice_const`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5b56aa1e377c4f9(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64) -> [u8; 64] {
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: i64 = 0;
	let mut x2_32: i64 = 0;
	let mut x2_40: i64 = 0;
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2_0 = 0u32;
	x2_4 = 0u32;
	x2_8 = 0u32;
	x2_12 = 0u32;
	x2_16 = x0;
	x2_24 = x1;
	x2_32 = 0i64;
	x2_40 = 0i64;
	x2_48 = 1u64;
	x2_56 = 0u64;
	let mut t0 = [0u8; 64];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut i64).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(32) as *mut i64).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(40) as *mut i64).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t0.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t0.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5c67ca45cac7360(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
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
		x37 = if8d8ed746820873a(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t53 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t53, live);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t54 = splat(x41);
		x42 = if8d8ed746820873a(l, lid0, live, x0, t54, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `clif_t_ld`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5de6e8fea7fc899(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1: R<1> = R([x2[0]]);
	let t2 = cat_w(t0, Z1) + cat_w(t1, Z1);
	x4 = i18532676ed254490(l, lid0, live, x0, t2, x3);
	let t3: R<2>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = iff8cac079a8055fb(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5fca817e27ac488(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = ibec2856a1e328437(l, lid0, live, x0, x1, 40u32);
	let t1: R<1> = R([vmulq_u32(x3[0], t0[0])]);
	let t2 = ib498fee022009f6d(l, lid0, live, x0, x1, 0u32);
	x4 = R([vaddq_u32(t1[0], t2[0])]);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ibec2856a1e328437(l, lid0, live, x0, x1, 4u32);
	let t4: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
	let t6 = splat(1024u32);
	x5 = idac1e0f63776b4cc(l, lid0, live, t5, t6);
	let t7 = ib498fee022009f6d(l, lid0, live, x0, x1, x2);
	let t8: R<1> = R([vmulq_u32(x5[0], t7[0])]);
	res = R([vaddq_u32(x4[0], t8[0])]);
	return res;
}

/// `consolidate_encsum_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id668ddb0980a4300(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `docs_of_docs_of_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id66fc173a4f06fd8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9a9e9f2b2c80da33(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9a9e9f2b2c80da33(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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


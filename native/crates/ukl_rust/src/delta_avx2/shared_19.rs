//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_digests_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c0a4c585b8e49e4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i2e8a740feb0b898f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = ia88c326129157283(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ib593f34075ff0641(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	i67627301c816d0a1(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `merge_enc_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c57bacc72f3c147(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib1ef462593e5998a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib1ef462593e5998a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c77ecc72b3b2191(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i389452a28542088e(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i8606449c724b172b(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i40203ab05b57a920(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c876f4786e0a0f8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u64) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2.wrapping_shr(32u64 as u32) as u32;
	x8 = (x2 as u32) & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		x9 = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u32).read_unaligned();
		if ((x9) == (0u32)) {
			let t3 = splat(4294967295u32);
			res = R([vbslq_u32(t1[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], t1[0])]);
		}
		let t4: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t4) {
			x10 = x9.wrapping_sub(1u32);
			let mut t5: bool = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x7;
			if t5 {
				t5 = x10 >= x3;
			}
			let mut t6: bool = t5;
			if t6 {
				t6 = x10 < x4;
			}
			let mut t7 = splat(if t6 { u32::MAX } else { 0 });
			if (t6) {
				let t8: R<1>;
				let t9 = bits(&t4);
				if t9.count_ones() <= 2 {
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ic3cbac88e427dff6(l, lid0, splat(u32::MAX), x0, x10.wrapping_sub(x3), x1);
						t10[j] = vgetq_lane_u32::<0>(t12[0]);
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
				} else {
					t8 = ic3cbac88e427dff6(l, lid0, t4, x0, x10.wrapping_sub(x3), x1);
				}
				t7 = t8;
			}
			let t13: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t14 = splat(x10);
				res = R([vbslq_u32(t13[0], t14[0], res[0])]);
				live = R([vbicq_u32(live[0], t13[0])]);
			}
		}
		let t15: R<1> = R([vandq_u32(t1[0], live[0])]);
		x8 = x8.wrapping_add(1u32) & x5;
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	res
}

/// `fr_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8e98bfafafbb28(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_xany`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cb78cb2bafd8ce2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x3 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 88);
		let t12 = ix_on(live, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 88);
		let t14 = ix_on(live, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 88);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat(2u32);
			t16 = i5eb6b67aede8ef98(l, lid0, live, t13, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		let t25 = t11 + cat_w(t24, Z1);
		let t26 = lda_u32(t25, live);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t26);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t29[j], x2, t30[j] as i32);
				t31[j] = t33;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t31);
		} else {
			let t34 = splat(x2);
			t27 = i5b54aea518ae52a9(l, lid0, live, x0b, x0i, x3, t34, t26);
		}
		x4 = t27;
		let t35: R<1> = R([vceqq_u32(x4[0], t6[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		{
			let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t36[0], t37[0], res[0])]);
			live = R([vbicq_u32(live[0], t36[0])]);
		}
		if any(&live) {
			let t38 = ia8f7d01f4d90149f(l, lid0, live, x0b, x0i, x1, x3, x4);
			x6 = iefd3aa7c79041492(l, lid0, live, t38.as_ptr() as *const u8, 0u32);
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcneq_u32(x6[0], t6[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41 = i303b8b30d9feabeb(l, lid0, t39, x0b, x0i, x1, x3, x4, x6);
				let t42: R<1> = R([vandq_u32(t39[0], t41[0])]);
				{
					let t43 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t42[0], t43[0], res[0])]);
					live = R([vbicq_u32(live[0], t42[0])]);
				}
				let t44: R<1> = R([vandq_u32(t39[0], live[0])]);
				x6 = iefd3aa7c79041492(l, lid0, t44, t38.as_ptr() as *const u8, 0u32);
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t45[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd9c82ced3f1e84(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `enc_stats`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ce02311172e468e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u64(x0 as *const u8, t0, 1);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	let t4 = splat(8u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0 as *const u8, t6, 1);
	let t8 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
	let t9 = bits(&live);
	if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
	let t10 = splat(16u32);
	let t11: R<1> = R([vaddq_u32(x1[0], t10[0])]);
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0 as *const u8, t12, 1);
	let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
	let t15 = bits(&live);
	if t15 != 0 { let j = 31 - t15.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((t14[8 + j] as u64) << 32 | t14[j] as u64); }
	let t16 = splat(24u32);
	let t17: R<1> = R([vaddq_u32(x1[0], t16[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u64(x0 as *const u8, t18, 1);
	let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
	let t21 = bits(&live);
	if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64); }
	let t22 = splat(32u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x0 as *const u8, t24, 1);
	let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
	let t27 = bits(&live);
	if t27 != 0 { let j = 31 - t27.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((t26[8 + j] as u64) << 32 | t26[j] as u64); }
	let t28 = splat(40u32);
	let t29: R<1> = R([vaddq_u32(x1[0], t28[0])]);
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
	let t33 = bits(&live);
	if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64); }
	let t34 = splat(48u32);
	let t35: R<1> = R([vaddq_u32(x1[0], t34[0])]);
	let t36 = ix_on(live, t35);
	let t37 = ld_u64(x0 as *const u8, t36, 1);
	let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t37);
	let t39 = bits(&live);
	if t39 != 0 { let j = 31 - t39.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((t38[8 + j] as u64) << 32 | t38[j] as u64); }
	let t40 = splat(56u32);
	let t41: R<1> = R([vaddq_u32(x1[0], t40[0])]);
	let t42 = ix_on(live, t41);
	let t43 = ld_u32(x0 as *const u8, t42, 1);
	let t44 = bits(&live);
	if t44 != 0 {
	    let j = 31 - t44.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t43)[j]);
	}
	let t45 = splat(60u32);
	let t46: R<1> = R([vaddq_u32(x1[0], t45[0])]);
	let t47 = ix_on(live, t46);
	let t48 = ld_u32(x0 as *const u8, t47, 1);
	let t49 = bits(&live);
	if t49 != 0 {
	    let j = 31 - t49.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t48)[j]);
	}
	let t50 = splat(64u32);
	let t51: R<1> = R([vaddq_u32(x1[0], t50[0])]);
	let t52 = ix_on(live, t51);
	let t53 = ld_u64(x0 as *const u8, t52, 1);
	let t54 = core::mem::transmute::<R<2>, [u32; 16]>(t53);
	let t55 = bits(&live);
	if t55 != 0 { let j = 31 - t55.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64); }
	let t56 = splat(72u32);
	let t57: R<1> = R([vaddq_u32(x1[0], t56[0])]);
	let t58 = ix_on(live, t57);
	let t59 = ld_u64(x0 as *const u8, t58, 1);
	let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
	let t61 = bits(&live);
	if t61 != 0 { let j = 31 - t61.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64); }
	let t62 = splat(80u32);
	let t63: R<1> = R([vaddq_u32(x1[0], t62[0])]);
	let t64 = ix_on(live, t63);
	let t65 = ld_u64(x0 as *const u8, t64, 1);
	let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t65);
	let t67 = bits(&live);
	if t67 != 0 { let j = 31 - t67.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cf290150e39ca08(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 80]; 8] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i46ba30499d95dd4a(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i69fd804c4ed87f4a(l, lid0, live, x0);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0); }
		let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t7 = bits(&t5);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t9 = bits(&t5);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t11 = bits(&t5);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12: R<1>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
		} else {
			t12 = i096028717b329210(l, lid0, t5, x2);
		}
		let t18 = bits(&t5);
		if t18 != 0 {
		    let j = 31 - t18.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t12)[j]);
		}
		let t19: R<1>;
		let t20 = bits(&t5);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i2caa2bd41f18fd1a(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
				t22[j] = t24;
			}
			t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			let t25 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			t19 = i315cf881aa9a2649(l, lid0, t5, x0, t25);
		}
		let t26 = bits(&t5);
		if t26 != 0 {
		    let j = 31 - t26.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t19)[j]);
		}
		let t27: R<1>;
		let t28 = bits(&t5);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
		} else {
			t27 = ifffd04008e69d207(l, lid0, t5, x2);
		}
		let t33 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t34: R<1> = R([vaddq_u32(t33[0], t27[0])]);
		let t35 = bits(&t5);
		if t35 != 0 {
		    let j = 31 - t35.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t34)[j]);
		}
		let t36 = x2 + splat64(344u64);
		let t37: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t38 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
		let t39 = bits(&t5);
		if t39 != 0 {
		    let j = 31 - t39.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t38)[j]);
		}
		let t40 = x2 + splat64(348u64);
		let t41: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t42 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
		let t43 = bits(&t5);
		if t43 != 0 {
		    let j = 31 - t43.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t42)[j]);
		}
		let t44 = x2 + splat64(344u64);
		let t45: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t46 = t44 + splat64(48u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t45[j].wrapping_add(48u64 as u64 as usize));
		let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t46);
		let t49 = bits(&t5);
		if t49 != 0 { let j = 31 - t49.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t48[8 + j] as u64) << 32 | t48[j] as u64) as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32); }
		let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t5);
		for j in 0..8 { if t50[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0); }
		let t51 = x2 + splat64(336u64);
		let t52: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
		let t54 = x2 + t53;
		let t55 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
		let t56 = bits(&live);
		if t56 != 0 { let j = 31 - t56.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t55[8 + j] as u64) << 32 | t55[j] as u64) as u64 as usize as *const u8); }
		let t57 = x2 + splat64(344u64);
		let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = core::mem::transmute::<R<2>, [u32; 16]>(t60);
		let t62 = bits(&live);
		if t62 != 0 { let j = 31 - t62.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t61[8 + j] as u64) << 32 | t61[j] as u64) as u64 as usize as *const u8); }
		let t63 = x2 + splat64(352u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = core::mem::transmute::<R<2>, [u32; 16]>(t66);
		let t68 = bits(&live);
		if t68 != 0 { let j = 31 - t68.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t67[8 + j] as u64) << 32 | t67[j] as u64) as u64 as usize as *const u8); }
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let mut t71 = [0u32; 8];
			let mut t72 = t70;
			while t72 != 0 {
				let j = t72.trailing_zeros() as usize;
				t72 &= t72 - 1;
				let t73 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
				t71[j] = t73;
			}
			t69 = core::mem::transmute::<[u32; 8], R<1>>(t71);
		} else {
			let t74 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
			t69 = splat(t74);
		}
		let t75 = bits(&live);
		if t75 != 0 {
		    let j = 31 - t75.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t69)[j]);
		}
		let t76 = x2 + splat64(444u64);
		let t77: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t78 = ldj_u32(|j| (t77[j] as *const u8) as *const u8);
		let t79 = bits(&live);
		if t79 != 0 {
		    let j = 31 - t79.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t78)[j]);
		}
		let mut t80 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
		if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
			let t81 = x2 + splat64(392u64);
			let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
			t80 = ne64(t83, splat64(0u64));
		}
		let mut t84 = Z2;
		let t85: R<1> = R([vandq_u32(live[0], t80[0])]);
		let t86: R<1> = R([vbicq_u32(live[0], t80[0])]);
		{
			let t87 = x2 + splat64(392u64);
			let t88: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
			let t90 = x2 + t89;
			t84 = R(core::array::from_fn(|r| vbslq_u32(t85[0], t90[r], t84[r])));
		}
		{
			let t91 = splat64(0u64);
			t84 = R(core::array::from_fn(|r| vbslq_u32(t86[0], t91[r], t84[r])));
		}
		let t92 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
		let t93 = bits(&live);
		if t93 != 0 { let j = 31 - t93.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8); }
		let t94: R<1>;
		let t95 = bits(&live);
		if t95.count_ones() <= 2 {
			let t96 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t97 = [0u32; 8];
			let mut t98 = t95;
			while t98 != 0 {
				let j = t98.trailing_zeros() as usize;
				t98 &= t98 - 1;
				let t99 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8);
				t97[j] = t99;
			}
			t94 = core::mem::transmute::<[u32; 8], R<1>>(t97);
		} else {
			t94 = i0922cf7e065fdad3(l, lid0, live, x2);
		}
		let t100 = bits(&live);
		if t100 != 0 {
		    let j = 31 - t100.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t94)[j]);
		}
		let t101: u32;
		if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
			t101 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
		} else {
			t101 = 4294967295u32;
		}
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t101); }
		let t102 = x2 + splat64(432u64);
		let t103: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t104 = ldj_u32(|j| (t103[j] as *const u8) as *const u8);
		let t105 = bits(&live);
		if t105 != 0 {
		    let j = 31 - t105.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t104)[j]);
		}
		let t106 = x2 + splat64(436u64);
		let t107: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t108 = ldj_u32(|j| (t107[j] as *const u8) as *const u8);
		let t109 = bits(&live);
		if t109 != 0 {
		    let j = 31 - t109.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t108)[j]);
		}
		let t110 = x2 + splat64(432u64);
		let t111: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t112 = t110 + splat64(48u64);
		let t113: [usize; 8] = core::array::from_fn(|j| t111[j].wrapping_add(48u64 as u64 as usize));
		let t114 = core::mem::transmute::<R<2>, [u32; 16]>(t112);
		let t115 = bits(&live);
		if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t114[8 + j] as u64) << 32 | t114[j] as u64) as u64 as usize as *const u8); }
		let t116 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t116[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d10e4035c4ab0cf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = idc7d0578fbe271c7(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t13 = splat(255u32);
				let t14: R<1> = R([vandq_u32(t12[0], t13[0])]);
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = R([vcneq_u32(t15[0], t14[0])]);
			}
			let t16: R<1> = R([vandq_u32(t11[0], t8[0])]);
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t18: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x8[0], t21[0])]);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		return res;
	}
	res
}

/// `kill_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d2ac677a6df5281(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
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
	let t7 = i4f9e61dfcd7fe5fe(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `delta_r64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d83eb77cf3ec40b(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	return res;
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6da425032787ca5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i51f172e069326144(l, lid0, live, x1, x0);
	let t1 = i39424e0107048d74(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `merge_rowsout_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6de96be700ce692a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i60d720b5d60e9d28(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i60d720b5d60e9d28(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `named_blocks_named_blocks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e234d32d5079401(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z1; 11];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z1;
	x19 = t15;
	x20 = t15;
	x21 = 0u32;
	x22 = iccbc2e91b7e306fc(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..8 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t16 = iota(0u32);
		let t17 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 12));
		let t18 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t18[j] as usize * 12));
		let t19 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t19[j] as usize * 12));
		x25 = t15;
		let t20 = iota(x23);
		let t21 = splat(x22);
		let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
		let mut t23: R<1> = t22;
		if any(&t22) {
			let t24 = splat64(arg0 as usize as u64);
			let t25 = splat(x18);
			let t26 = i528d0ba5eb22eeb9(l, lid0, t22, t24, t25, t20);
			t23 = R([vbslq_u32(t22[0], t26[0], t23[0])]);
		}
		x26 = t23;
		if any(&x26) {
			let mut t27 = [0u8; 40];
			(t27.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t27.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t27.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t27.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t27.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t27.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t27.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t27.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t27.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t28 = i5bfaf5ffb4192445(l, lid0, x26, arg0, t27.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = R([vbslq_u32(x26[0], t28[0], x25[0])]);
		}
		let t29 = splat(1u32);
		let t30: R<1> = R([vandq_u32(x25[0], t29[0])]);
		let t31: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
		let t32: R<1> = R([vandq_u32(t31[0], t29[0])]);
		let t33: R<1> = R([vaddq_u32(t30[0], t32[0])]);
		let t34: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))]);
		let t35: R<1> = R([vandq_u32(t34[0], t29[0])]);
		x27 = R([vaddq_u32(t33[0], t35[0])]);
		let t36 = splat(3u32);
		let t37: R<1> = R([vandq_u32(x25[0], t36[0])]);
		let t38: R<1> = R([vcneq_u32(t37[0], t36[0])]);
		x28 = R([vandq_u32(x26[0], t38[0])]);
		let t39 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t16, 8);
		x29_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		let mut t40 = Z1;
		let t41: R<1> = R([vmvnq_u32(x28[0])]);
		{
			t40 = R([vbslq_u32(x28[0], t29[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t41[0], t15[0], t40[0])]);
		}
		let t42 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		x30_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t16, 8);
		x30_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x31 = 0u32;
		x32 = t15;
		loop {
			if !(x31 < 3u32) { break; }
			let t43: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))]);
			let t44: R<1> = R([vandq_u32(t43[0], t29[0])]);
			let t45: R<1> = R([vcneq_u32(t44[0], t15[0])]);
			if any(&t45) {
				let t46: R<1> = R([vaddq_u32(x19[0], x29_0[0])]);
				let t47 = x32;
				x32 = R([vsubq_u32(x32[0], t45[0])]);
				let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
				let t49 = ix_on(t45, t16);
				let t50 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t49, 12);
				let t51 = bits(&t45);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t50);
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x16, t52[j], ((t53[j] as usize).wrapping_mul(1) as u64) as i64);
					}
				} else {
					let t55 = cat_w(lo(t50), Z1);
					idd78f41517331159(l, lid0, t45, x16, t48, t55);
				}
			}
			let t56 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t57: R<1> = R([vaddq_u32(x20[0], x30_0[0])]);
			let t58 = splat64(arg0 as usize as u64);
			let t59 = splat(x18);
			let t60 = splat(x15_20);
			let t61 = ie66e47c31f67939d(l, lid0, x28, t58, t59, t20, t60);
			let t62 = bits(&x28);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
				let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x17, t63[j], ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, x28, x17, t57, t61);
			}
		}
		x19 = R([vaddq_u32(x19[0], x29_4[0])]);
		x20 = R([vaddq_u32(x20[0], x30_4[0])]);
		x21 = x21.wrapping_add(x10);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t66 = i946ddbd1dfdfe129(l, lid0, x16, x19, x9, x10, arg8);
	let t67 = i946ddbd1dfdfe129(l, lid0, x17, x20, x9, x10, arg8);
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e49747e05149fcb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = idc7d0578fbe271c7(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x5[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9: R<1> = R([vcltq_u32(t8[0], x5[0])]);
			let t10: R<1> = R([vandq_u32(t9[0], t1[0])]);
			if !any(&t10) { break; }
			let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t12 = splat(255u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([t13[0]]);
			let t15 = shl64(cat_w(t14, Z1), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t16[r], x2[r])));
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<2>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t21 = [0u32; 16];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t19[8 + j] as u64) << 32 | t19[j] as u64, (t20[8 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[8 + j] = (t24 >> 32) as u32;
					}
					t17 = core::mem::transmute::<[u32; 16], R<2>>(t21);
				} else {
					t17 = i611fd4470fc4c518(l, lid0, t1, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t0[r], x2[r])));
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i611fd4470fc4c518(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i611fd4470fc4c518(l, lid0, live, x1, t27);
	return res;
}

/// `text_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e79adbd32c800ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> [u8; 24] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	x3_0 = 0usize as *const u8;
	x3_8 = 0u32;
	x3_12 = 0u32;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t0 = [0u8; 24];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t0.as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16);
	(t0.as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17);
	(t0.as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	res = (t0.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `ch_item_head`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e8e0a5e0a7139d8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6eb83b63942a8c28(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z1;
	let t5 = splat(x1);
	let t6 = i86bd19840e42dfa3(l, lid0, live, t3, t4, t5);
}

/// `ch_projects`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ecc97bc6e5c4d07(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = x1.wrapping_add(48u32);
	x4 = x3;
	x5 = 0u32;
	loop {
		if !(x5 < x2) { break; }
		x4 = x4.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x7 = 0u32;
	't1: loop {
		if !(x7 < x2) { break; }
		x8 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
		x9 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = 0u32;
		't2: loop {
			if !(x10 < x9) { break; }
			't3: {
				x11 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x10))));
				let mut t4: bool = (x0.wrapping_add((x11 as u64) as usize) as *const u32).read_unaligned() == 6u32;
				if t4 {
					let mut t5: bool = x8 == 1u32;
					if !t5 {
						t5 = x8 == 2u32;
					}
					t4 = t5;
				}
				if t4 {
					res = 1i32 != 0;
					return res;
				}
				if (((x0.wrapping_add(((x11) as u64) as usize) as *const u32).read_unaligned()) != (1u32)) {
					break 't3;
				}
				x12 = 0i32 != 0;
				x13 = 0u32;
				loop {
					let mut t6: bool = x13 < x6;
					if t6 {
						t6 = !x12;
					}
					if !t6 { break; }
					x14 = x4.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x13))));
					let mut t7: bool = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned() == 2u32;
					if t7 {
						t7 = (x0.wrapping_add((x14.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() == (x0.wrapping_add((x11.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
					}
					let mut t8: bool = t7;
					if t8 {
						t8 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == (x0.wrapping_add((x11.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					}
					x12 = t8;
					let t9 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				if !(x12) {
					res = 1i32 != 0;
					return res;
				}
			}
			let t10 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x3 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x9))));
		let t11 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ef436b29395fdf9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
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
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = splat(8u32);
				let t10: R<1> = R([vaddq_u32(x10[0], t9[0])]);
				let t11: R<1> = R([t10[0]]);
				let t12 = x0 + cat_w(t11, Z1);
				x17 = lda_u32(t12, live);
				let t13 = splat(144u32);
				let t14: R<1> = R([vaddq_u32(x10[0], t13[0])]);
				let t15: R<1> = R([t14[0]]);
				let t16 = x0 + cat_w(t15, Z1);
				x13 = lda_u64(t16, live);
				let t17: R<1> = R([vcltq_u32(x6[0], x17[0])]);
				x18 = R([vshrq_n_u32::<31>(t17[0])]);
				let t18 = ne64(x13, splat64(0u64));
				x19 = R([vshrq_n_u32::<31>(t18[0])]);
				let t19: R<1> = R([vandq_u32(x18[0], x19[0])]);
				x20 = R([vandq_u32(t19[0], vdupq_n_u32(255))]);
				let t20: R<1> = R([vcneq_u32(x20[0], t4[0])]);
				let t21: R<1> = R([vandq_u32(t20[0], live[0])]);
				if any(&t21) {
					let t22 = splat(4u32);
					let t23: R<1> = R([vaddq_u32(x10[0], t22[0])]);
					let t24: R<1> = R([t23[0]]);
					let t25 = x0 + cat_w(t24, Z1);
					x21 = lda_u32(t25, live);
					let t26 = splat(64u32);
					x22 = R([vandq_u32(x21[0], t26[0])]);
					let t27: R<1> = R([vcneq_u32(x22[0], t0[0])]);
					let mut t28 = Z1;
					let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
					let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
					{
						let t31 = splat(x8);
						t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
					}
					{
						t28 = R([vbslq_u32(t30[0], x10[0], t28[0])]);
					}
					x23 = t28;
					let t32: R<1> = R([x13[0]]);
					x24 = R([vaddq_u32(x23[0], t32[0])]);
					let t33 = splat(152u32);
					let t34: R<1> = R([vaddq_u32(x10[0], t33[0])]);
					let t35: R<1> = R([t34[0]]);
					let t36 = x0 + cat_w(t35, Z1);
					x25 = lda_u64(t36, live);
					let t37 = splat(160u32);
					let t38: R<1> = R([vaddq_u32(x10[0], t37[0])]);
					let t39: R<1> = R([t38[0]]);
					let t40 = x0 + cat_w(t39, Z1);
					x26 = lda_u32(t40, live);
					let t41 = ne64(x25, splat64(0u64));
					x27 = R([vshrq_n_u32::<31>(t41[0])]);
					let t42: R<1> = R([vcltq_u32(x6[0], x26[0])]);
					x28 = R([vshrq_n_u32::<31>(t42[0])]);
					let t43: R<1> = R([vandq_u32(x27[0], x28[0])]);
					x29 = R([vandq_u32(t43[0], vdupq_n_u32(255))]);
					let t44: R<1> = R([x25[0]]);
					x30 = R([vaddq_u32(x10[0], t44[0])]);
					let t45: R<1> = R([vcneq_u32(x29[0], t4[0])]);
					let mut t46 = Z1;
					let t47: R<1> = R([vandq_u32(live[0], t45[0])]);
					let t48: R<1> = R([vbicq_u32(live[0], t45[0])]);
					{
						t46 = R([vbslq_u32(t47[0], x30[0], t46[0])]);
					}
					{
						t46 = R([vbslq_u32(t48[0], x24[0], t46[0])]);
					}
					x31 = t46;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = R([vsubq_u32(x6[0], x12[0])]);
		let t49 = splat(40u32);
		x36 = R([vaddq_u32(x11[0], t49[0])]);
		x37 = ib3a71fb5f5be7744(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t50 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t50, live);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t51 = splat(x41);
		x42 = ib3a71fb5f5be7744(l, lid0, live, x0, t51, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `ukl_atomic_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f740536c8e71488(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let mut t2 = [0u32; 8];
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `rl_head`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f8c143ff36b8025(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2 = splat(4u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vorrq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6: R<1>;
		let t7 = bits(&t5);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 3u32);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t6 = i5fc9e3d704c246fd(l, lid0, t5, x0, x1, 3u32);
		}
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t13 = splat(1u32);
		let t14: R<1> = R([vceqq_u32(x2[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		if any(&t15) {
			let t16: R<1>;
			let t17 = bits(&t15);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t20 = [0u32; 8];
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
					t20[j] = t22;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
			} else {
				t16 = i5fc9e3d704c246fd(l, lid0, t15, x0, x1, 2u32);
			}
			res = R([vbslq_u32(t15[0], t16[0], res[0])]);
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t23 = splat(0i32 as u32);
			let t24: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x3[0]), vreinterpretq_s32_u32(t23[0]))]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(live[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(live[0], t24[0])]);
			if any(&t26) {
				let t28: R<1>;
				let t29 = bits(&t26);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t32 = [0u32; 8];
					let mut t33 = t29;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 3u32);
						t32[j] = t34;
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t32);
				} else {
					t28 = i5fc9e3d704c246fd(l, lid0, t26, x0, x1, 3u32);
				}
				t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
			}
			if any(&t27) {
				let t35: R<1>;
				let t36 = bits(&t27);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t39 = [0u32; 8];
					let mut t40 = t36;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], 2u32);
						t39[j] = t41;
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t39);
				} else {
					t35 = i5fc9e3d704c246fd(l, lid0, t27, x0, x1, 2u32);
				}
				t25 = R([vbslq_u32(t27[0], t35[0], t25[0])]);
			}
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `probe_id`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f93f05bd9060bb2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(172u64);
	let t3 = lda_u32(t2, live);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], x1[0])]);
	let t6: R<1> = R([vaddq_u32(t3[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t1 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `ukl_stc_u32`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fa391d42788715d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = ((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) & 3u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u32).write_unaligned(x2 as u32);
	} else {
		i61a0e71d612ff442(l, lid0, live, x0, x1, x2, 32u32);
	}
}

/// `consolidate_encwords_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fc72b591f7a69b8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib593f34075ff0641(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ibc991c97bc83e3d8(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i5f7fff3d3ad101e0(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x13, x10);
	}
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7027bd2a5f43b330(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = i6f740536c8e71488(l, lid0, t1, x0, t2);
	}
}

/// `wave_head_size_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i704900781760856e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3cc019015879edae(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3cc019015879edae(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_walk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7055dc65d8783df3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i71bb1b75f391f696(l, lid0, t1, t2, t3);
	}
}

/// `refs_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i705af27d74a47608(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic9c5ec104d5cbdcc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9c5ec104d5cbdcc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_kept`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70926e701b833e67(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: &mut R<1>, x3: &mut R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, 216u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat(216u32);
			t8 = ia794f45399d118eb(l, lid0, live, t7, t14);
		}
		x4 = t8;
		let t15 = Z1;
		let t16: R<1> = R([vceqq_u32(x4[0], t15[0])]);
		let t17 = splat(8u32.wrapping_mul(x1.wrapping_add(1u32)));
		let t18: R<1> = R([vcgtq_u32(t17[0], x4[0])]);
		let t19: R<1> = R([vorrq_u32(t16[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t20[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t22 = ix_on(live, t0);
			let t23 = ld_u64(x0b as *const u8, t22, 80);
			let t24: R<1>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
				let mut t27 = [0u32; 8];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, 216u32, 1u32);
					t27[j] = t29;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
			} else {
				let t30 = splat(216u32);
				t24 = i9b1c3f4b861184ea(l, lid0, live, t23, t30, 1u32);
			}
			let t31 = splat(8u32.wrapping_mul(x1));
			x5 = R([vaddq_u32(t24[0], t31[0])]);
			let t32 = ix_on(live, t0);
			let t33 = ld_u64(x0b as *const u8, t32, 80);
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
				let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j]);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				t34 = ia794f45399d118eb(l, lid0, live, t33, x5);
			}
			x6 = t34;
			let t41: R<1> = R([vceqq_u32(x6[0], t15[0])]);
			let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t42[0], t43[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			if any(&live) {
				let t44 = ix_on(live, t0);
				let t45 = ld_u64(x0b as *const u8, t44, 80);
				let t46: R<1>;
				let t47 = bits(&live);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
						t50[j] = t52;
					}
					t46 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t46 = i9b1c3f4b861184ea(l, lid0, live, t45, x5, 1u32);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t46[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t53: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], x6[0])]);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t53[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t54 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t54[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ukl_tg_reduce64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70a8d59bf6217c2c(l: &Launch, lid0: u32, x0: u32, mut x1: R<2>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x5 = x2 & 7u32;
	x6 = x2 >> 3;
	x7 = x3.checked_div(8u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		let t0 = i29748e4104ce3d49(l, lid0, x1, x8);
		x1 = i0c8f0abfc36d3c6c(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 7))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let t5: R<1> = R([x1[0]]);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<1> = R([t7[0]]);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t8)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x9 = ((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		x9 = if46d1f2ab5c86547(l, lid0, x0, x9, t10);
		let t11 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	res = splat64(x9);
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70b161821fa77060(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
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
		let t3 = i6cf290150e39ca08(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_52;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_umulhi64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71132898cbc0984b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let (mut t0l, mut t0h) = ([0u32; 8], [0u32; 8]);
	{ let v = (((((vgetq_lane_u32::<0>(x0[1]) as u64) << 32 | vgetq_lane_u32::<0>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[1]) as u64) << 32 | vgetq_lane_u32::<0>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[0] = v as u32; t0h[0] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[1]) as u64) << 32 | vgetq_lane_u32::<1>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[1]) as u64) << 32 | vgetq_lane_u32::<1>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[1] = v as u32; t0h[1] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[1]) as u64) << 32 | vgetq_lane_u32::<2>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[1]) as u64) << 32 | vgetq_lane_u32::<2>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[2] = v as u32; t0h[2] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[1]) as u64) << 32 | vgetq_lane_u32::<3>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[1]) as u64) << 32 | vgetq_lane_u32::<3>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[3] = v as u32; t0h[3] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<4>(x0[1]) as u64) << 32 | vgetq_lane_u32::<4>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<4>(x1[1]) as u64) << 32 | vgetq_lane_u32::<4>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[4] = v as u32; t0h[4] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<5>(x0[1]) as u64) << 32 | vgetq_lane_u32::<5>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<5>(x1[1]) as u64) << 32 | vgetq_lane_u32::<5>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[5] = v as u32; t0h[5] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<6>(x0[1]) as u64) << 32 | vgetq_lane_u32::<6>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<6>(x1[1]) as u64) << 32 | vgetq_lane_u32::<6>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[6] = v as u32; t0h[6] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<7>(x0[1]) as u64) << 32 | vgetq_lane_u32::<7>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<7>(x1[1]) as u64) << 32 | vgetq_lane_u32::<7>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[7] = v as u32; t0h[7] = (v >> 32) as u32; }
	let t1: R<1> = R([vld1q_u32(t0l.as_ptr().add(0))]);
	let t2: R<1> = R([vld1q_u32(t0h.as_ptr().add(0))]);
	res = cat_w(t1, t2);
	return res;
}

/// `wave_head_claim_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71571d4eb1978dfc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `entry_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71630803d8011a34(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = splat(2u32);
	let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = t0 + cat_w(t3, Z1);
	res = lda_u16(t4, live);
	return res;
}

/// `runs_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7180a5603ce6cfe3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	i697a1fbef7f4797d(l, lid0, live, x0, x1, x2);
}

/// `ukl_atomic_store`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71baa845be572bd0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0 as *mut u32).write_unaligned(x1);
}

/// `ukl_atomic_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71bb1b75f391f696(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let mut t2 = [0u32; 8];
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0))]);
	return res;
}

/// `src_written`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71d79fde6fd70dcb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1: bool = false;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = 1i32 != 0;
	x2 = 0u32;
	loop {
		if !(x2 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x3 = i369924d78e255c9f(l, lid0, live, a0, x2);
		let mut t0: bool = x1;
		if t0 {
			let mut t1: bool = x3 == 8u32;
			if !t1 {
				t1 = x3 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x3 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x3 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x1 = t0;
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	x4 = (a0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x5;
		if !t5 {
			let t6 = i369924d78e255c9f(l, lid0, live, a0, x6);
			t5 = t6 == 32u32;
		}
		x5 = t5;
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let mut t8: bool = x1;
	if t8 {
		t8 = x4 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x4 == 2u32;
		if t10 {
			t10 = x5;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		let t12 = icc6aaa53443cdadb(l, lid0, live, x0);
		t11 = t12 <= 16u32;
	}
	res = t11;
	return res;
}

/// `clif_f16_parent_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i720151a564ceabee(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let [mut x3, mut x5, mut x6] = [Z1; 3];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(4294967295u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = R([vsubq_u32(x2[0], t4[0])]);
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t10 = [0u32; 16];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ib6bcd47123af6601(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[8 + j] = vgetq_lane_u32::<0>(t12[1]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t10);
		} else {
			t5 = ida58100b7d8436d2(l, lid0, live, x0, x1, x3);
		}
		x4 = t5;
		let t13: R<1> = R([vandq_u32(x4[0], t4[0])]);
		let t14 = eq64(cat_w(t13, Z1), splat64(0u64));
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			let t16 = cat_w(lo(x3), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t15[0], t16[r], res[r])));
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t17 = shr64(x4, 2u64 as u32);
			x5 = R([t17[0]]);
			let t18: R<1> = R([vsubq_u32(x5[0], t4[0])]);
			let t19: R<1> = R([vcgeq_u32(t18[0], x2[0])]);
			let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t21 = splat64(4294967295u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t20[0], t21[r], res[r])));
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			if any(&live) {
				x6 = R([vsubq_u32(x2[0], x5[0])]);
				let t22 = splat(2u32);
				let t23: R<1> = R([vandq_u32(x4[0], t22[0])]);
				let t24 = ne64(cat_w(t23, Z1), splat64(0u64));
				let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
				{
					let t26 = cat_w(lo(x6), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(t25[0], t26[r], res[r])));
					live = R([vbicq_u32(live[0], t25[0])]);
				}
				if any(&live) {
					let t27: R<1> = R([vceqq_u32(x6[0], t0[0])]);
					let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
					{
						let t29 = splat64(4294967295u64);
						res = R(core::array::from_fn(|r| vbslq_u32(t28[0], t29[r], res[r])));
						live = R([vbicq_u32(live[0], t28[0])]);
					}
					if any(&live) {
						let t30: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t31 = splat(t30 as u32);
						let t32 = splat((t30 >> 32) as u32);
						let t33: R<1> = R([vorrq_u32(t31[0], x6[0])]);
						let t34 = cat_w(t33, lo(t32));
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t34[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `kill_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i722995c195125eb2(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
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
			t1 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, x6, x2);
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

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i726eb9c947aab882(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i97dca44da4d3ad58(l, lid0, live, x0, x1, x2);
	let t1 = i8606449c724b172b(l, lid0, live, x0, t0);
	res = i40203ab05b57a920(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `sk_group_add_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72ab38a020a7d387(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x11 = Z1;
	let [mut x10, mut x13] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x6 = i089732c819d78a5d(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x6) { break; }
		x8 = x3.wrapping_add(x7);
		x9 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x8);
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t0[0], t1[0])]);
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(t2[0])]);
		if any(&t2) {
			let t5 = splat(x2);
			let t6 = ib2c3c8e916ff6878(l, lid0, t2, x1, t0, t5);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t6[r], t3[r])));
		}
		{
			let t7 = splat64(0i64 as u64);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t3[r])));
		}
		x10 = t3;
		let mut t8 = splat(if x9 == 3u32 { u32::MAX } else { 0 });
		if !(((x9) == (3u32))) {
			let mut t9 = splat(if x9 == 1u32 { u32::MAX } else { 0 });
			if (((x9) == (1u32))) {
				let t10 = splat(x6);
				let t11: R<1> = R([vcgeq_u32(t0[0], t10[0])]);
				let t12: R<1> = R([vmvnq_u32(t11[0])]);
				let mut t13: R<1> = t11;
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
						let mut t17 = [0u32; 8];
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64);
							t17[j] = t19;
						}
						t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						t14 = ifc23fee657993e91(l, lid0, t12, x0, x10);
					}
					let t20 = splat(4294967295u32);
					let t21: R<1> = R([vcneq_u32(t14[0], t20[0])]);
					t13 = R([vbslq_u32(t12[0], t21[0], t13[0])]);
				}
				t9 = t13;
			}
			t8 = t9;
		}
		x11 = t8;
		let mut t22 = Z1;
		let t23: R<1> = R([vmvnq_u32(x11[0])]);
		{
			let t24 = splat(1u32);
			t22 = R([vbslq_u32(x11[0], t24[0], t22[0])]);
		}
		{
			let t25 = Z1;
			t22 = R([vbslq_u32(t23[0], t25[0], t22[0])]);
		}
		let t26 = i6bb0a54df7032608(l, lid0, splat(u32::MAX), t22, x3, x4, arg8);
		let t27 = splat(t26);
		let t28 = ia87517d7e8824567(l, lid0, splat(u32::MAX), t27, x3, arg8);
		x12 = t28 != 0u32;
		if x12 {
			let t29 = splat(x6);
			let t30: R<1> = R([vcltq_u32(t0[0], t29[0])]);
			let mut t31 = Z2;
			let t32: R<1> = R([vmvnq_u32(t30[0])]);
			if any(&t30) {
				let t33 = i20aac5d7a28eb9b8(l, lid0, t30, x0, x10);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t33[r], t31[r])));
			}
			{
				let t34 = splat64(0u64);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t34[r], t31[r])));
			}
			x13 = t31;
			let t35 = splat(65535u32);
			let t36: R<1> = R([vandq_u32(x13[0], t35[0])]);
			x14 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t36, x3, x4, arg8);
			let t37 = shr64(x13, 16u64 as u32);
			let t38: R<1> = R([t37[0]]);
			x15 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t38, x3, x4, arg8);
			let t39 = eq64(x13, splat64(1u64));
			let mut t40 = Z1;
			let t41: R<1> = R([vmvnq_u32(t39[0])]);
			{
				let t42 = splat(1u32);
				t40 = R([vbslq_u32(t39[0], t42[0], t40[0])]);
			}
			{
				let t43 = Z1;
				t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
			}
			x16 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t40, x3, x4, arg8);
			if (((x3) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x3) as u64) || ((0u32) as u64) > ((x3) as u64 + 7))) {
			} else {
				let t44 = iota(x3);
				let t45 = Z1;
				let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
				{
					let t48: u32;
					if (((x6).wrapping_sub(x7)) < (x4)) {
						t48 = x6.wrapping_sub(x7);
					} else {
						t48 = x4;
					}
					if any(&t47) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t48 as u64)); }
					if ((x9) == (1u32)) {
						if any(&t47) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x14 as u64).wrapping_add((x15 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t47) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x16 as u64)); }
					}
				}
			}
		} else {
			let t49 = iota(x3);
			let t50 = Z1;
			let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
			if any(&t51) {
				let t52: u32;
				if (((x6).wrapping_sub(x7)) < (x4)) {
					t52 = x6;
				} else {
					t52 = x7.wrapping_add(x4);
				}
				iffa7858e852c7994(l, lid0, t51, x0, x1, x2, x7, t52);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x7 = x7.wrapping_add(x4);
	}
}

/// `wv_ends_here`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72c8acca3779576b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x1, x2, 0u32);
	let t1 = iefafc038501827ae(l, lid0, live, x0, (x1.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned(), x3);
	let t2 = ic848a1b9e59e9e96(l, lid0, live, x0, t1);
	res = i094ffa6fb960e195(l, lid0, live, t2);
	return res;
}

/// `clif_f16_parent`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73081624b45a9101(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = i720151a564ceabee(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1> = R([x3[0]]);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(t3);
			let mut t9 = [0u32; 16];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i2bd28cdfa0766460(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			t4 = i720151a564ceabee(l, lid0, t0, x0, x1, t3);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t4[r], x3[r])));
	}
	res = R([x3[0]]);
	return res;
}

/// `own_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7357daf22c557b91(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x4 = Z1;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = idaf11e0ce7804221(l, lid0, live, x1, x2);
	let t0 = ic011848b981a63cb(l, lid0, live, x1, x2, 0u32);
	x5 = i24d8650e711916c6(l, lid0, live, x0b, x0i, x3, t0);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		x6 = splat64(2611923443488327891u64);
		x7 = 0u32;
		let mut t4 = t3;
		loop {
			let t5 = splat(x7);
			let t6: R<1> = R([vcltq_u32(t5[0], x4[0])]);
			t4 = R([vandq_u32(t4[0], t6[0])]);
			if !any(&t4) { break; }
			let t7: R<1>;
			let t8 = bits(&t4);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i45a7f71f59c91c44(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x7);
					t11[j] = t13;
				}
				t7 = core::mem::transmute::<[u32; 8], R<1>>(t11);
			} else {
				t7 = ic011848b981a63cb(l, lid0, t4, x1, x2, x7);
			}
			let t14 = i24d8650e711916c6(l, lid0, t4, x0b, x0i, x3, t7);
			let t15: R<2>;
			let t16 = bits(&t4);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
				let mut t19 = [0u32; 16];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t17[8 + j] as u64) << 32 | t17[j] as u64, (t18[8 + j] as u64) << 32 | t18[j] as u64);
					let t22: u64 = t21;
					t19[j] = t22 as u32;
					t19[8 + j] = (t22 >> 32) as u32;
				}
				t15 = core::mem::transmute::<[u32; 16], R<2>>(t19);
			} else {
				let t23 = splat64(0u64);
				t15 = i9746db4fcee249a6(l, lid0, t4, t23, 0u32, x6, t14);
			}
			x6 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t15[r], x6[r])));
			let t24: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t26: R<2>;
		let t27 = bits(&t3);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t28[8 + j] as u64) << 32 | t28[j] as u64, 24301u64);
				let t32: u64 = t31;
				t29[j] = t32 as u32;
				t29[8 + j] = (t32 >> 32) as u32;
			}
			t26 = core::mem::transmute::<[u32; 16], R<2>>(t29);
		} else {
			let t33 = splat64(0u64);
			let t34 = splat64(24301u64);
			t26 = i9746db4fcee249a6(l, lid0, t3, t33, 0u32, x6, t34);
		}
		x5 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t26[r], x5[r])));
	}
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x5);
	return res;
}

/// `bloom_word_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i738952f6d3377b6b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0x = [0u32; 8];
	let mut t0y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t0x.as_mut_ptr().add(8 * r), x3[r]); vst1q_u32(t0y.as_mut_ptr().add(8 * r), x2[r]); }
	for j in 0..8 { t0x[j] = (t0x[j] as u32).checked_div(t0y[j] as u32).unwrap_or(0) as u32; }
	let t1: R<1> = R([vld1q_u32(t0x.as_ptr().add(0))]);
	let t2 = i199f8be04ef62f9a(l, lid0, live, x1, t1);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
	let t5 = splat(400u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0 as *const u8, t7, 1);
	x4 = R([t8[0]]);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i9b1c3f4b861184ea(l, lid0, live, t9, x4, 8u32);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(8 * r), x3[r]); vst1q_u32(t11y.as_mut_ptr().add(8 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_rem(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	let t13: R<1> = R([vmulq_u32(t3[0], t12[0])]);
	res = R([vaddq_u32(t10[0], t13[0])]);
	return res;
}

/// `own_print`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73c3004ed81b3b34(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i24d8650e711916c6(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x4[r])));
		let t8: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = R([t10[0]]);
	return res;
}

/// `fx_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73d0e62144ba3ea0(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: R<2>, x3: u32, x4: u32, x5: u32) -> [[u8; 48]; 8] {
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
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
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
	let mut t1 = [[0u8; 48]; 8];
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(x6_16);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t1[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8); (t1[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); (t1[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24); (t1[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28); (t1[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32); (t1[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36); (t1[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40); (t1[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
	return res;
}


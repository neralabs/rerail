//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `fx_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i556270d6317fc0ac(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> [u8; 48] {
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_24: u32 = 0;
	let mut x6_28: u32 = 0;
	let mut x6_32: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut x6_40: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x6_0 = arg1;
	x6_8 = x1;
	x6_16 = x2;
	x6_24 = x3;
	x6_28 = x4;
	x6_32 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x6_36 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x6_40 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x6_44 = x5;
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55fab4fe745dd830(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `cache_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5616f881f1d09f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = if6c95a7c3fe7bfbf(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = i811c2976aac694ba(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `merge_rowsout_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i561b4d8b6ca028c2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5647c10caed8aa4f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>) -> R<1> {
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
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i5ed71a725af5884e(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = i0482d33391214f16(l, lid0, t0, x0, x4);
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

/// `wv_xwalk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5649a538d2c2b0b9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z1; 27];
	let [mut x19, mut x30] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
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
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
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
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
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
				let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
			} else {
				t47 = i5b54aea518ae52a9(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 88);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t64 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				t57 = i43f6c8d4c7fa56ef(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t66: R<1> = R([vandq_u32(t21[0], t65[0])]);
			if any(&t66) {
				let t67: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let mut t68 = Z1;
				let t69: R<1> = R([vandq_u32(t66[0], t67[0])]);
				let t70: R<1> = R([vbicq_u32(t66[0], t67[0])]);
				if any(&t69) {
					let t71 = i6d535546a0526cfe(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = R([vbslq_u32(t69[0], t71[0], t68[0])]);
				}
				{
					t68 = R([vbslq_u32(t70[0], t6[0], t68[0])]);
				}
				res = R([vbslq_u32(t66[0], t68[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t72: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 88);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t79);
				} else {
					t75 = i4e7f85ed6c92bde8(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = R([vceqq_u32(t75[0], t82[0])]);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 88);
				let t85: R<1>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t89);
				} else {
					t85 = i5fc9e3d704c246fd(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92: R<1> = R([vceqq_u32(x10[0], t7[0])]);
				let t93: R<1> = R([vandq_u32(x9[0], t92[0])]);
				let t94: R<1> = R([vandq_u32(t72[0], t93[0])]);
				{
					res = R([vbslq_u32(t94[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t94[0])]);
				}
				let t95: R<1> = R([vandq_u32(t72[0], live[0])]);
				if any(&t95) {
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t95[0], x9[0])]);
					let t98: R<1> = R([vbicq_u32(t95[0], x9[0])]);
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 88);
						let t101: R<1>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
							let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = core::mem::transmute::<[u32; 8], R<1>>(t105);
						} else {
							t101 = ia931b8b27c609d86(l, lid0, t97, t100, x10);
						}
						t96 = R([vbslq_u32(t97[0], t101[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], t6[0], t96[0])]);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 88);
					let t110: R<1>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = core::mem::transmute::<R<2>, [u32; 16]>(t109);
						let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t117 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = core::mem::transmute::<[u32; 8], R<1>>(t114);
					} else {
						t110 = i43f6c8d4c7fa56ef(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 88);
					let t120: R<1>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
						let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = core::mem::transmute::<[u32; 8], R<1>>(t124);
					} else {
						t120 = i4e7f85ed6c92bde8(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128: R<1> = R([vceqq_u32(t120[0], t127[0])]);
					let t129: R<1> = R([vandq_u32(t95[0], t128[0])]);
					let mut t130: R<1> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 88);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 88);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 88);
						let t137: R<1>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = core::mem::transmute::<R<2>, [u32; 16]>(t134);
							let t140 = core::mem::transmute::<R<1>, [u32; 8]>(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = core::mem::transmute::<[u32; 8], R<1>>(t141);
						} else {
							t137 = i5eb6b67aede8ef98(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<1> = R([t137[0]]);
						let t145 = t132 + cat_w(t144, Z1);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t146[0]), vreinterpretq_s32_u32(t147[0]))]);
						t130 = R([vbslq_u32(t129[0], t148[0], t130[0])]);
					}
					x13 = t130;
					let t149 = iecb507cdb57f6b41(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = ie975d13486512e61(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t150 = t95;
					loop {
						let t151: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t150 = R([vandq_u32(t150[0], t151[0])]);
						if !any(&t150) { break; }
						let mut t152 = Z1;
						let t153: R<1> = R([vandq_u32(t150[0], x9[0])]);
						let mut t154: R<1> = x9;
						if any(&t153) {
							let t155: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t156: R<1> = R([vbicq_u32(t153[0], t155[0])]);
							let mut t157: R<1> = t155;
							if any(&t156) {
								let t158 = ix_on(t156, t0);
								let t159 = ld_u64(x0b as *const u8, t158, 88);
								let t160 = i528d0ba5eb22eeb9(l, lid0, t156, t159, x10, x15);
								let t161: R<1> = R([vmvnq_u32(t160[0])]);
								t157 = R([vbslq_u32(t156[0], t161[0], t157[0])]);
							}
							t154 = R([vbslq_u32(t153[0], t157[0], t154[0])]);
						}
						let t162: R<1> = R([vandq_u32(t150[0], t154[0])]);
						if any(&t162) {
							t152 = R([vorrq_u32(t152[0], t162[0])]);
						}
						let t163: R<1> = R([vbicq_u32(vandq_u32(t150[0], live[0]), t152[0])]);
						if any(&t163) {
							let t164 = i33a0162e60b0e6cc(l, lid0, t163, x0b, x0i, x1, x5, x7, x15);
							let t165: R<1> = R([vmvnq_u32(t164[0])]);
							let t166: R<1> = R([vandq_u32(t163[0], t165[0])]);
							if any(&t166) {
								t152 = R([vorrq_u32(t152[0], t166[0])]);
							}
							let t167: R<1> = R([vbicq_u32(vandq_u32(t163[0], live[0]), t152[0])]);
							if any(&t167) {
								let t168: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t169: R<1> = R([vandq_u32(t167[0], t168[0])]);
								let mut t170: R<1> = t168;
								if any(&t169) {
									let t171 = ix_on(t169, t0);
									let t172 = ld_u64(x0b as *const u8, t171, 88);
									let t173 = ix_on(t169, t0);
									let t174 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t173, 88);
									let t175 = i5b54abb61440bca1(l, lid0, t169, t172, t174, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t176: R<1> = R([vmvnq_u32(t175[0])]);
									t170 = R([vbslq_u32(t169[0], t176[0], t170[0])]);
								}
								let t177: R<1> = R([vandq_u32(t167[0], t170[0])]);
								if any(&t177) {
									t152 = R([vorrq_u32(t152[0], t177[0])]);
								}
								let t178: R<1> = R([vbicq_u32(vandq_u32(t167[0], live[0]), t152[0])]);
								if any(&t178) {
									let t179: R<1>;
									let t180 = bits(&t178);
									if t180.count_ones() <= 2 {
										let t181 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t182 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
										let t183 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t184 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t185 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t186 = [0u32; 8];
										let mut t187 = t180;
										while t187 != 0 {
											let j = t187.trailing_zeros() as usize;
											t187 &= t187 - 1;
											let t188 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t181[j], t182[j], 1i32, ((t183[8 + j] as u64) << 32 | t183[j] as u64) as usize as *const u8, t184[j], t185[j]);
											t186[j] = t188;
										}
										t179 = core::mem::transmute::<[u32; 8], R<1>>(t186);
									} else {
										let t189 = splat(1i32 as u32);
										t179 = i1db6f251ab9851b5(l, lid0, t178, x0b, x0i, x1, x15, t189, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t178[0], t179[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t178[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t178[0])]);
									}
								}
							}
						}
						let t190: R<1> = R([vandq_u32(t150[0], live[0])]);
						let t191 = ie975d13486512e61(l, lid0, t190, t149.as_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t190[0], t191[0], x15[0])]);
						t150 = R([vandq_u32(t150[0], live[0])]);
					}
					let t192: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t192) {
						let t193: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t194 = Z1;
						let t195: R<1> = R([vandq_u32(t192[0], t193[0])]);
						let t196: R<1> = R([vbicq_u32(t192[0], t193[0])]);
						if any(&t195) {
							let t197 = i6d535546a0526cfe(l, lid0, t195, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t194 = R([vbslq_u32(t195[0], t197[0], t194[0])]);
						}
						{
							t194 = R([vbslq_u32(t196[0], x6[0], t194[0])]);
						}
						res = R([vbslq_u32(t192[0], t194[0], res[0])]);
						live = R([vbicq_u32(live[0], t192[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t198 = ix_on(live, t0);
			let t199 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t198, 88);
			let t200: R<1>;
			let t201 = bits(&live);
			if t201.count_ones() <= 2 {
				let t202 = core::mem::transmute::<R<2>, [u32; 16]>(t199);
				let t203 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t204 = [0u32; 8];
				let mut t205 = t201;
				while t205 != 0 {
					let j = t205.trailing_zeros() as usize;
					t205 &= t205 - 1;
					let t206: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t207 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t202[8 + j] as u64) << 32 | t202[j] as u64) as usize as *const u8, t206, t203[j]);
					t204[j] = t207;
				}
				t200 = core::mem::transmute::<[u32; 8], R<1>>(t204);
			} else {
				t200 = ie2eafda16d6e3230(l, lid0, live, t199, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t200;
			let t208: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t209: R<1> = R([vandq_u32(live[0], t208[0])]);
			if any(&t209) {
				let t210: R<1>;
				let t211 = bits(&t209);
				if t211.count_ones() <= 2 {
					let t212 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t213 = [0u32; 8];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t216 = i652e6620f433241a(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = core::mem::transmute::<[u32; 8], R<1>>(t213);
				} else {
					t210 = i9f7bdbe58f46332b(l, lid0, t209, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t210;
				let t217: R<1>;
				let t218 = bits(&t209);
				if t218.count_ones() <= 2 {
					let t219 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t220 = [0u32; 8];
					let mut t221 = t218;
					while t221 != 0 {
						let j = t221.trailing_zeros() as usize;
						t221 &= t221 - 1;
						let t222: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t223 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t222, t219[j]);
						t220[j] = t223;
					}
					t217 = core::mem::transmute::<[u32; 8], R<1>>(t220);
				} else {
					t217 = i96b5d874534095ab(l, lid0, t209, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t217;
				let t224: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t225: R<1> = R([vandq_u32(t209[0], t224[0])]);
				{
					res = R([vbslq_u32(t225[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t225[0])]);
				}
				let t226: R<1> = R([vandq_u32(t209[0], live[0])]);
				if any(&t226) {
					let t227 = ix_on(t226, t0);
					let t228 = ld_u64(x0b as *const u8, t227, 88);
					let t229: R<2>;
					let t230 = bits(&t226);
					if t230.count_ones() <= 2 {
						let t231 = core::mem::transmute::<R<2>, [u32; 16]>(t228);
						let t232 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut t233 = [0u32; 16];
						let mut t234 = t230;
						while t234 != 0 {
							let j = t234.trailing_zeros() as usize;
							t234 &= t234 - 1;
							let t235: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t236 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t231[8 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t235, t232[j]);
							let t237: u64 = t236 as usize as u64;
							t233[j] = t237 as u32;
							t233[8 + j] = (t237 >> 32) as u32;
						}
						t229 = core::mem::transmute::<[u32; 16], R<2>>(t233);
					} else {
						t229 = i102499986f683236(l, lid0, t226, t228, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t229;
					let t238 = addrs_w(x19, t226);
					x20 = x17;
					let mut t239 = t226;
					loop {
						let t240: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t239 = R([vandq_u32(t239[0], t240[0])]);
						if !any(&t239) { break; }
						let mut t241 = Z1;
						let t242 = ix_on(t239, t0);
						let t243 = ld_u64(x0b as *const u8, t242, 88);
						let t244: R<2>;
						let t245 = bits(&t239);
						if t245.count_ones() <= 2 {
							let t246 = core::mem::transmute::<R<2>, [u32; 16]>(t243);
							let mut t247 = [0u32; 16];
							let mut t248 = t245;
							while t248 != 0 {
								let j = t248.trailing_zeros() as usize;
								t248 &= t248 - 1;
								let t249 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t246[8 + j] as u64) << 32 | t246[j] as u64) as usize as *const u8);
								let t250: u64 = t249 as usize as u64;
								t247[j] = t250 as u32;
								t247[8 + j] = (t250 >> 32) as u32;
							}
							t244 = core::mem::transmute::<[u32; 16], R<2>>(t247);
						} else {
							t244 = i69fd804c4ed87f4a(l, lid0, t239, t243);
						}
						i452c62fb3619d241(l, lid0, t239, t244, 1u32);
						let t251 = i7109f73676fd89c2(l, lid0, t239, x0b, x0i, x1, x19, x20);
						let t252: R<1> = R([vmvnq_u32(t251[0])]);
						let t253: R<1> = R([vandq_u32(t239[0], t252[0])]);
						if any(&t253) {
							t241 = R([vorrq_u32(t241[0], t253[0])]);
						}
						let t254: R<1> = R([vbicq_u32(vandq_u32(t239[0], live[0]), t241[0])]);
						if any(&t254) {
							let t255: R<1>;
							let t256 = bits(&t254);
							if t256.count_ones() <= 2 {
								let t257 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
								let t258 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t259 = [0u32; 8];
								let mut t260 = t256;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8, t258[j]);
									t259[j] = t261 as u32;
								}
								t255 = core::mem::transmute::<[u32; 8], R<1>>(t259);
							} else {
								t255 = i1c16358baa90b734(l, lid0, t254, x19, x20);
							}
							let t262: R<1>;
							let t263 = bits(&t254);
							if t263.count_ones() <= 2 {
								let t264 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t265 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let t266 = core::mem::transmute::<R<1>, [u32; 8]>(t255);
								let t267 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
								let t268 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t269 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t270 = [0u32; 8];
								let mut t271 = t263;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t264[j], t265[j], t266[j] as i32, ((t267[8 + j] as u64) << 32 | t267[j] as u64) as usize as *const u8, t268[j], t269[j]);
									t270[j] = t272;
								}
								t262 = core::mem::transmute::<[u32; 8], R<1>>(t270);
							} else {
								t262 = i1db6f251ab9851b5(l, lid0, t254, x0b, x0i, x1, x20, t255, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t254[0], t262[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t254[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t254[0])]);
							}
						}
						let t273: R<1> = R([vandq_u32(t239[0], live[0])]);
						let t274 = x20;
						x20 = R([vsubq_u32(x20[0], t273[0])]);
						t239 = R([vandq_u32(t239[0], live[0])]);
					}
					let t275: R<1> = R([vandq_u32(t226[0], live[0])]);
					if any(&t275) {
						res = R([vbslq_u32(t275[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t275[0])]);
					}
				}
			}
			if any(&live) {
				let t276: R<1>;
				let t277 = bits(&live);
				if t277.count_ones() <= 2 {
					let mut t278 = [0u32; 8];
					let mut t279 = t277;
					while t279 != 0 {
						let j = t279.trailing_zeros() as usize;
						t279 &= t279 - 1;
						let t280: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t281 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t280);
						t278[j] = if t281 { u32::MAX } else { 0 };
					}
					t276 = core::mem::transmute::<[u32; 8], R<1>>(t278);
				} else {
					t276 = i8e38b58981893d2e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t282: R<1> = R([vmvnq_u32(t276[0])]);
				let t283: R<1> = R([vandq_u32(live[0], t282[0])]);
				{
					res = R([vbslq_u32(t283[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t283[0])]);
				}
				if any(&live) {
					let t284 = ix_on(live, t0);
					let t285 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t284, 88);
					let t286: R<1>;
					let t287 = bits(&live);
					if t287.count_ones() <= 2 {
						let t288 = core::mem::transmute::<R<2>, [u32; 16]>(t285);
						let t289 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t290 = [0u32; 8];
						let mut t291 = t287;
						while t291 != 0 {
							let j = t291.trailing_zeros() as usize;
							t291 &= t291 - 1;
							let t292 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t288[8 + j] as u64) << 32 | t288[j] as u64) as usize as *const u8, t289[j], 2u32);
							t290[j] = t292;
						}
						t286 = core::mem::transmute::<[u32; 8], R<1>>(t290);
					} else {
						t286 = i5fc9e3d704c246fd(l, lid0, live, t285, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t286[0], x21[0])]);
					let t293 = ix_on(live, t0);
					let t294 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t293, 88);
					let t295: R<1>;
					let t296 = bits(&live);
					if t296.count_ones() <= 2 {
						let t297 = core::mem::transmute::<R<2>, [u32; 16]>(t294);
						let t298 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t299 = [0u32; 8];
						let mut t300 = t296;
						while t300 != 0 {
							let j = t300.trailing_zeros() as usize;
							t300 &= t300 - 1;
							let t301 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t297[8 + j] as u64) << 32 | t297[j] as u64) as usize as *const u8, t298[j], 3u32);
							t299[j] = t301;
						}
						t295 = core::mem::transmute::<[u32; 8], R<1>>(t299);
					} else {
						t295 = i5fc9e3d704c246fd(l, lid0, live, t294, x5, 3u32);
					}
					x22 = t295;
					let t302 = ix_on(live, t0);
					let t303 = ld_u64(x0b as *const u8, t302, 88);
					let t304: R<1>;
					let t305 = bits(&live);
					if t305.count_ones() <= 2 {
						let t306 = core::mem::transmute::<R<2>, [u32; 16]>(t303);
						let t307 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t308 = [0u32; 8];
						let mut t309 = t305;
						while t309 != 0 {
							let j = t309.trailing_zeros() as usize;
							t309 &= t309 - 1;
							let t310 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t306[8 + j] as u64) << 32 | t306[j] as u64) as usize as *const u8, t307[j]);
							t308[j] = vgetq_lane_u32::<0>(t310[0]);
						}
						t304 = core::mem::transmute::<[u32; 8], R<1>>(t308);
					} else {
						t304 = ia931b8b27c609d86(l, lid0, live, t303, x21);
					}
					x23 = t304;
					let t311 = ix_on(live, t0);
					let t312 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t311, 88);
					let t313: R<1>;
					let t314 = bits(&live);
					if t314.count_ones() <= 2 {
						let t315 = core::mem::transmute::<R<2>, [u32; 16]>(t312);
						let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t317 = [0u32; 8];
						let mut t318 = t314;
						while t318 != 0 {
							let j = t318.trailing_zeros() as usize;
							t318 &= t318 - 1;
							let t319 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t315[8 + j] as u64) << 32 | t315[j] as u64) as usize as *const u8, t316[j]);
							t317[j] = if t319 { u32::MAX } else { 0 };
						}
						t313 = core::mem::transmute::<[u32; 8], R<1>>(t317);
					} else {
						t313 = i9b718872bf565273(l, lid0, live, t312, x1);
					}
					let mut t320 = Z1;
					let t321: R<1> = R([vandq_u32(live[0], t313[0])]);
					let t322: R<1> = R([vbicq_u32(live[0], t313[0])]);
					{
						let t323 = splat((-1i32) as u32);
						t320 = R([vbslq_u32(t321[0], t323[0], t320[0])]);
					}
					{
						let t324 = splat(1i32 as u32);
						t320 = R([vbslq_u32(t322[0], t324[0], t320[0])]);
					}
					x24 = t320;
					let t325: R<1>;
					let t326 = bits(&live);
					if t326.count_ones() <= 2 {
						let mut t327 = [0u32; 8];
						let mut t328 = t326;
						while t328 != 0 {
							let j = t328.trailing_zeros() as usize;
							t328 &= t328 - 1;
							let t329 = i2f3ce20c262c4bff(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t327[j] = vgetq_lane_u32::<0>(t329[0]);
						}
						t325 = core::mem::transmute::<[u32; 8], R<1>>(t327);
					} else {
						t325 = i86dfb1cfb598a9c2(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t325[0], x25[0])]);
					let t330: R<1>;
					let t331 = bits(&live);
					if t331.count_ones() <= 2 {
						let t332 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let t333 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t334 = [0u32; 8];
						let mut t335 = t331;
						while t335 != 0 {
							let j = t335.trailing_zeros() as usize;
							t335 &= t335 - 1;
							let t336: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t337 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t336, t332[j] as i32, t333[j] != 0);
							t334[j] = if t337 { u32::MAX } else { 0 };
						}
						t330 = core::mem::transmute::<[u32; 8], R<1>>(t334);
					} else {
						t330 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t330;
					let t338: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t339: R<1>;
					let t340 = bits(&live);
					if t340.count_ones() <= 2 {
						let t341 = core::mem::transmute::<R<1>, [u32; 8]>(t338);
						let t342 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t343 = [0u32; 8];
						let mut t344 = t340;
						while t344 != 0 {
							let j = t344.trailing_zeros() as usize;
							t344 &= t344 - 1;
							let t345: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t346 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t345, t341[j] as i32, t342[j] != 0);
							t343[j] = if t346 { u32::MAX } else { 0 };
						}
						t339 = core::mem::transmute::<[u32; 8], R<1>>(t343);
					} else {
						t339 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t338, x25);
					}
					x27 = t339;
					let t347: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t348: R<1> = R([vandq_u32(live[0], t347[0])]);
					if any(&t348) {
						let t349: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t350: R<1> = R([vmvnq_u32(x27[0])]);
						let t351: R<1> = R([vorrq_u32(t349[0], t350[0])]);
						let t352: R<1> = R([vandq_u32(t348[0], t351[0])]);
						{
							res = R([vbslq_u32(t352[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t352[0])]);
						}
						let t353: R<1> = R([vandq_u32(t348[0], live[0])]);
						if any(&t353) {
							let t354 = ix_on(t353, t0);
							let t355 = ld_u64(x0b as *const u8, t354, 88);
							let t356 = ib2b2d3ebf762a722(l, lid0, t353, t355, x21);
							x29 = ie975d13486512e61(l, lid0, t353, t356.as_ptr() as *const u8, 0u32);
							let mut t357 = t353;
							loop {
								let t358: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t357 = R([vandq_u32(t357[0], t358[0])]);
								if !any(&t357) { break; }
								let mut t359 = Z1;
								let t360 = i33a0162e60b0e6cc(l, lid0, t357, x0b, x0i, x1, x5, x21, x29);
								let t361: R<1> = R([vmvnq_u32(t360[0])]);
								let t362: R<1> = R([vbicq_u32(t357[0], t361[0])]);
								let mut t363: R<1> = t361;
								if any(&t362) {
									let t364 = ia079da286e93ebba(l, lid0, t362, x0b, x0i, x1, x5, x29, -1i32);
									let t365: R<1> = R([vmvnq_u32(t364[0])]);
									t363 = R([vbslq_u32(t362[0], t365[0], t363[0])]);
								}
								let t366: R<1> = R([vandq_u32(t357[0], t363[0])]);
								if any(&t366) {
									t359 = R([vorrq_u32(t359[0], t366[0])]);
								}
								let t367: R<1> = R([vbicq_u32(vandq_u32(t357[0], live[0]), t359[0])]);
								if any(&t367) {
									let t368: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t369: R<1>;
									let t370 = bits(&t367);
									if t370.count_ones() <= 2 {
										let t371 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t372 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
										let t373 = core::mem::transmute::<R<1>, [u32; 8]>(t368);
										let t374 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t375 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t376 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t377 = [0u32; 8];
										let mut t378 = t370;
										while t378 != 0 {
											let j = t378.trailing_zeros() as usize;
											t378 &= t378 - 1;
											let t379 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t371[j], t372[j], t373[j] as i32, ((t374[8 + j] as u64) << 32 | t374[j] as u64) as usize as *const u8, t375[j], t376[j]);
											t377[j] = t379;
										}
										t369 = core::mem::transmute::<[u32; 8], R<1>>(t377);
									} else {
										t369 = i1db6f251ab9851b5(l, lid0, t367, x0b, x0i, x1, x29, t368, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t367[0], t369[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t367[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t367[0])]);
									}
								}
								let t380: R<1> = R([vandq_u32(t357[0], live[0])]);
								let t381 = ie975d13486512e61(l, lid0, t380, t356.as_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t380[0], t381[0], x29[0])]);
								t357 = R([vandq_u32(t357[0], live[0])]);
							}
							let t382: R<1> = R([vandq_u32(t353[0], live[0])]);
							if any(&t382) {
								res = R([vbslq_u32(t382[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t382[0])]);
							}
						}
					}
					if any(&live) {
						let t383 = ix_on(live, t0);
						let t384 = ld_u64(x0b as *const u8, t383, 88);
						let t385: R<2>;
						let t386 = bits(&live);
						if t386.count_ones() <= 2 {
							let t387 = core::mem::transmute::<R<2>, [u32; 16]>(t384);
							let mut t388 = [0u32; 16];
							let mut t389 = t386;
							while t389 != 0 {
								let j = t389.trailing_zeros() as usize;
								t389 &= t389 - 1;
								let t390 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t387[8 + j] as u64) << 32 | t387[j] as u64) as usize as *const u8);
								let t391: u64 = t390 as usize as u64;
								t388[j] = t391 as u32;
								t388[8 + j] = (t391 >> 32) as u32;
							}
							t385 = core::mem::transmute::<[u32; 16], R<2>>(t388);
						} else {
							t385 = i69fd804c4ed87f4a(l, lid0, live, t384);
						}
						x30 = t385;
						let t392 = addrs_w(x30, live);
						x31 = R([vbslq_u32(live[0], x23[0], x31[0])]);
						let mut t393 = Z1;
						let t394: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t395: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t394) {
							let t396 = ix_on(t394, t0);
							let t397 = ld_u64(x0b as *const u8, t396, 88);
							let t398: R<1>;
							let t399 = bits(&t394);
							if t399.count_ones() <= 2 {
								let t400 = core::mem::transmute::<R<2>, [u32; 16]>(t397);
								let t401 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
								let mut t402 = [0u32; 8];
								let mut t403 = t399;
								while t403 != 0 {
									let j = t403.trailing_zeros() as usize;
									t403 &= t403 - 1;
									let t404 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t400[8 + j] as u64) << 32 | t400[j] as u64) as usize as *const u8, t401[j]);
									t402[j] = vgetq_lane_u32::<0>(t404[0]);
								}
								t398 = core::mem::transmute::<[u32; 8], R<1>>(t402);
							} else {
								t398 = ia931b8b27c609d86(l, lid0, t394, t397, x22);
							}
							t393 = R([vbslq_u32(t394[0], t398[0], t393[0])]);
						}
						{
							t393 = R([vbslq_u32(t395[0], x23[0], t393[0])]);
						}
						x32 = R([vbslq_u32(live[0], t393[0], x32[0])]);
						let mut t405 = live;
						loop {
							let t406: R<1> = R([vcltq_u32(x31[0], x32[0])]);
							t405 = R([vandq_u32(t405[0], t406[0])]);
							if !any(&t405) { break; }
							let mut t407 = Z1;
							i452c62fb3619d241(l, lid0, t405, x30, 1u32);
							let t408 = ix_on(t405, t0);
							let t409 = ld_u64(x0b as *const u8, t408, 88);
							let t410 = i528d0ba5eb22eeb9(l, lid0, t405, t409, x22, x31);
							let t411: R<1> = R([vmvnq_u32(t410[0])]);
							let t412: R<1> = R([vbicq_u32(t405[0], t411[0])]);
							let mut t413: R<1> = t411;
							if any(&t412) {
								let t414 = i33a0162e60b0e6cc(l, lid0, t412, x0b, x0i, x1, x5, x22, x31);
								let t415: R<1> = R([vmvnq_u32(t414[0])]);
								t413 = R([vbslq_u32(t412[0], t415[0], t413[0])]);
							}
							let t416: R<1> = R([vbicq_u32(t405[0], t413[0])]);
							let mut t417: R<1> = t413;
							if any(&t416) {
								let t418 = ia079da286e93ebba(l, lid0, t416, x0b, x0i, x1, x5, x31, 1i32);
								let t419: R<1> = R([vmvnq_u32(t418[0])]);
								t417 = R([vbslq_u32(t416[0], t419[0], t417[0])]);
							}
							let t420: R<1> = R([vandq_u32(t405[0], t417[0])]);
							if any(&t420) {
								t407 = R([vorrq_u32(t407[0], t420[0])]);
							}
							let t421: R<1> = R([vbicq_u32(vandq_u32(t405[0], live[0]), t407[0])]);
							if any(&t421) {
								let t422: R<1>;
								let t423 = bits(&t421);
								if t423.count_ones() <= 2 {
									let t424 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
									let t425 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
									let t426 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t427 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
									let t428 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t429 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
									let mut t430 = [0u32; 8];
									let mut t431 = t423;
									while t431 != 0 {
										let j = t431.trailing_zeros() as usize;
										t431 &= t431 - 1;
										let t432 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t424[j], t425[j], t426[j] as i32, ((t427[8 + j] as u64) << 32 | t427[j] as u64) as usize as *const u8, t428[j], t429[j]);
										t430[j] = t432;
									}
									t422 = core::mem::transmute::<[u32; 8], R<1>>(t430);
								} else {
									t422 = i1db6f251ab9851b5(l, lid0, t421, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t421[0], t422[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t421[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t421[0])]);
								}
							}
							let t433: R<1> = R([vandq_u32(t405[0], live[0])]);
							let t434 = x31;
							x31 = R([vsubq_u32(x31[0], t433[0])]);
							t405 = R([vandq_u32(t405[0], live[0])]);
						}
						if any(&live) {
							let t435: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t436: R<1> = R([vmvnq_u32(x27[0])]);
							let t437: R<1> = R([vorrq_u32(t435[0], t436[0])]);
							let t438: R<1> = R([vandq_u32(live[0], t437[0])]);
							{
								res = R([vbslq_u32(t438[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t438[0])]);
							}
							if any(&live) {
								x33 = R([vbslq_u32(live[0], x22[0], x33[0])]);
								let mut t439 = live;
								loop {
									let t440: R<1> = R([vcneq_u32(x33[0], t7[0])]);
									let t441: R<1> = R([vcneq_u32(x33[0], x21[0])]);
									let t442: R<1> = R([vandq_u32(t440[0], t441[0])]);
									t439 = R([vandq_u32(t439[0], t442[0])]);
									if !any(&t439) { break; }
									let t443 = ix_on(t439, t0);
									let t444 = ld_u64(x0b as *const u8, t443, 88);
									let t445 = i8606449c724b172b(l, lid0, t439, t444, x33);
									let t446 = iota(0u32);
									let t447 = ix_on(t439, t446);
									let t448 = ld_u32((t445.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t447, 80);
									x33 = R([vbslq_u32(t439[0], t448[0], x33[0])]);
								}
								let t449: R<1> = R([vceqq_u32(x33[0], x21[0])]);
								let t450: R<1> = R([vandq_u32(live[0], t449[0])]);
								if any(&t450) {
									x33 = x22;
									let mut t451 = t450;
									loop {
										let t452: R<1> = R([vcneq_u32(x33[0], x21[0])]);
										t451 = R([vandq_u32(t451[0], t452[0])]);
										if !any(&t451) { break; }
										let mut t453 = Z1;
										let t454 = ix_on(t451, t0);
										let t455 = ld_u64(x0b as *const u8, t454, 88);
										let t456 = i8606449c724b172b(l, lid0, t451, t455, x33);
										x35 = 0u32;
										let t457: R<1>;
										let t458 = bits(&t451);
										if t458.count_ones() <= 2 {
											let mut t459 = [0u32; 8];
											let mut t460 = t458;
											while t460 != 0 {
												let j = t460.trailing_zeros() as usize;
												t460 &= t460 - 1;
												let t461: *const u8 = ((t456.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t462 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t461);
												t459[j] = t462;
											}
											t457 = core::mem::transmute::<[u32; 8], R<1>>(t459);
										} else {
											t457 = i54e2521cc0e44927(l, lid0, t451, t456.as_ptr() as *const u8, 0u32);
										}
										x36 = t457;
										let mut t463 = t451;
										loop {
											let t464 = splat(x35);
											let t465: R<1> = R([vcltq_u32(t464[0], x36[0])]);
											t463 = R([vandq_u32(t463[0], t465[0])]);
											if !any(&t463) { break; }
											let mut t466 = Z1;
											i452c62fb3619d241(l, lid0, t463, x30, 1u32);
											let t467 = ix_on(t463, t0);
											let t468 = ld_u64(x0b as *const u8, t467, 88);
											let t469 = splat(x35);
											x37 = i53a3f723f8e87f04(l, lid0, t463, t468, t456.as_ptr() as *const u8, 0u32, t469);
											let t470: R<1> = R([vceqq_u32(x37[0], t7[0])]);
											let t471: R<1> = R([vcgeq_u32(x37[0], x23[0])]);
											let t472: R<1> = R([vorrq_u32(t470[0], t471[0])]);
											let t473: R<1> = R([vbicq_u32(t463[0], t472[0])]);
											let mut t474: R<1> = t472;
											if any(&t473) {
												let t475 = ix_on(t473, t0);
												let t476 = ld_u64(x0b as *const u8, t475, 88);
												let t477 = iota(0u32);
												let t478 = ix_on(t473, t477);
												let t479 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t478, 80);
												let t480 = i528d0ba5eb22eeb9(l, lid0, t473, t476, t479, x37);
												let t481: R<1> = R([vmvnq_u32(t480[0])]);
												t474 = R([vbslq_u32(t473[0], t481[0], t474[0])]);
											}
											let t482: R<1> = R([vbicq_u32(t463[0], t474[0])]);
											let mut t483: R<1> = t474;
											if any(&t482) {
												let t484 = i33a0162e60b0e6cc(l, lid0, t482, x0b, x0i, x1, x5, x21, x37);
												let t485: R<1> = R([vmvnq_u32(t484[0])]);
												t483 = R([vbslq_u32(t482[0], t485[0], t483[0])]);
											}
											let t486: R<1> = R([vbicq_u32(t463[0], t483[0])]);
											let mut t487: R<1> = t483;
											if any(&t486) {
												let t488 = ia079da286e93ebba(l, lid0, t486, x0b, x0i, x1, x5, x37, -1i32);
												let t489: R<1> = R([vmvnq_u32(t488[0])]);
												t487 = R([vbslq_u32(t486[0], t489[0], t487[0])]);
											}
											let t490: R<1> = R([vandq_u32(t463[0], t487[0])]);
											if any(&t490) {
												t466 = R([vorrq_u32(t466[0], t490[0])]);
											}
											let t491: R<1> = R([vbicq_u32(vandq_u32(t463[0], live[0]), t466[0])]);
											if any(&t491) {
												let t492: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t493: R<1>;
												let t494 = bits(&t491);
												if t494.count_ones() <= 2 {
													let t495 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
													let t496 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
													let t497 = core::mem::transmute::<R<1>, [u32; 8]>(t492);
													let t498 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
													let t499 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
													let t500 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
													let mut t501 = [0u32; 8];
													let mut t502 = t494;
													while t502 != 0 {
														let j = t502.trailing_zeros() as usize;
														t502 &= t502 - 1;
														let t503 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t495[j], t496[j], t497[j] as i32, ((t498[8 + j] as u64) << 32 | t498[j] as u64) as usize as *const u8, t499[j], t500[j]);
														t501[j] = t503;
													}
													t493 = core::mem::transmute::<[u32; 8], R<1>>(t501);
												} else {
													t493 = i1db6f251ab9851b5(l, lid0, t491, x0b, x0i, x1, x37, t492, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t491[0], t493[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t491[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t491[0])]);
												}
											}
											let t504: R<1> = R([vandq_u32(t463[0], live[0])]);
											let t505 = x35;
											x35 = x35.wrapping_add(1u32);
											t463 = R([vandq_u32(t463[0], live[0])]);
										}
										let t506: R<1> = R([vbicq_u32(vandq_u32(t451[0], live[0]), t453[0])]);
										if any(&t506) {
											let t507 = iota(0u32);
											let t508 = ix_on(t506, t507);
											let t509 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t508, 80);
											x33 = R([vbslq_u32(t506[0], t509[0], x33[0])]);
										}
										let t510: R<1> = R([vandq_u32(t451[0], live[0])]);
										t451 = R([vandq_u32(t451[0], live[0])]);
									}
									let t511: R<1> = R([vandq_u32(t450[0], live[0])]);
									if any(&t511) {
										res = R([vbslq_u32(t511[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t511[0])]);
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t512 = live;
									loop {
										let t513 = splat(x38);
										let t514: R<1> = R([vcltq_u32(t513[0], x23[0])]);
										t512 = R([vandq_u32(t512[0], t514[0])]);
										if !any(&t512) { break; }
										let mut t515 = Z1;
										i452c62fb3619d241(l, lid0, t512, x30, 1u32);
										let t516 = ix_on(t512, t0);
										let t517 = ld_u64(x0b as *const u8, t516, 88);
										let t518 = splat(x38);
										let t519 = i528d0ba5eb22eeb9(l, lid0, t512, t517, x21, t518);
										let t520: R<1> = R([vmvnq_u32(t519[0])]);
										let t521: R<1> = R([vbicq_u32(t512[0], t520[0])]);
										let mut t522: R<1> = t520;
										if any(&t521) {
											let t523 = ix_on(t521, t0);
											let t524 = ld_u64(x0b as *const u8, t523, 88);
											let t525 = splat(x38);
											let t526 = i528d0ba5eb22eeb9(l, lid0, t521, t524, x22, t525);
											t522 = R([vbslq_u32(t521[0], t526[0], t522[0])]);
										}
										let t527: R<1> = R([vbicq_u32(t512[0], t522[0])]);
										let mut t528: R<1> = t522;
										if any(&t527) {
											let t529 = splat(x38);
											let t530 = i33a0162e60b0e6cc(l, lid0, t527, x0b, x0i, x1, x5, x21, t529);
											let t531: R<1> = R([vmvnq_u32(t530[0])]);
											t528 = R([vbslq_u32(t527[0], t531[0], t528[0])]);
										}
										let t532: R<1> = R([vbicq_u32(t512[0], t528[0])]);
										let mut t533: R<1> = t528;
										if any(&t532) {
											let t534 = splat(x38);
											let t535 = ia079da286e93ebba(l, lid0, t532, x0b, x0i, x1, x5, t534, -1i32);
											let t536: R<1> = R([vmvnq_u32(t535[0])]);
											t533 = R([vbslq_u32(t532[0], t536[0], t533[0])]);
										}
										let t537: R<1> = R([vandq_u32(t512[0], t533[0])]);
										if any(&t537) {
											t515 = R([vorrq_u32(t515[0], t537[0])]);
										}
										let t538: R<1> = R([vbicq_u32(vandq_u32(t512[0], live[0]), t515[0])]);
										if any(&t538) {
											let t539: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t540: R<1>;
											let t541 = bits(&t538);
											if t541.count_ones() <= 2 {
												let t542 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
												let t543 = core::mem::transmute::<R<1>, [u32; 8]>(t539);
												let t544 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
												let t545 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
												let t546 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
												let mut t547 = [0u32; 8];
												let mut t548 = t541;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t542[j], x38, t543[j] as i32, ((t544[8 + j] as u64) << 32 | t544[j] as u64) as usize as *const u8, t545[j], t546[j]);
													t547[j] = t549;
												}
												t540 = core::mem::transmute::<[u32; 8], R<1>>(t547);
											} else {
												let t550 = splat(x38);
												t540 = i1db6f251ab9851b5(l, lid0, t538, x0b, x0i, x1, t550, t539, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t538[0], t540[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t538[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t538[0])]);
											}
										}
										let t551: R<1> = R([vandq_u32(t512[0], live[0])]);
										let t552 = x38;
										x38 = x38.wrapping_add(1u32);
										t512 = R([vandq_u32(t512[0], live[0])]);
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

/// `consolidate_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56788c3e8b5ece8f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i187f4dff89ab891d(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i6564c6be76bafd7d(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i6564c6be76bafd7d(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `wv_compare`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i567d57b89b0971a2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = eq64(x1, x2);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		let t5: R<1> = R([vceqq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			let t7 = ne64(x1, x2);
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t8 = splat(2u32);
			let t9: R<1> = R([vceqq_u32(x0[0], t8[0])]);
			let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
			{
				let t11 = lt64s(x1, x2);
				res = R([vbslq_u32(t10[0], t11[0], res[0])]);
				live = R([vbicq_u32(live[0], t10[0])]);
			}
			if any(&live) {
				let t12 = splat(3u32);
				let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
				let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
				{
					let t15 = ge64s(x2, x1);
					res = R([vbslq_u32(t14[0], t15[0], res[0])]);
					live = R([vbicq_u32(live[0], t14[0])]);
				}
				if any(&live) {
					let t16 = splat(4u32);
					let t17: R<1> = R([vceqq_u32(x0[0], t16[0])]);
					let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
					{
						let t19 = lt64s(x2, x1);
						res = R([vbslq_u32(t18[0], t19[0], res[0])]);
						live = R([vbicq_u32(live[0], t18[0])]);
					}
					if any(&live) {
						let t20 = ge64s(x1, x2);
						res = R([vbslq_u32(live[0], t20[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wave_gate_lowest_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56b16d9cf7ce73b4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11: R<1>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(8 * r))));
		} else {
			let mut t13 = Z1;
			if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x11 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		let t18 = splat(1u32);
		let t19: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		if any(&t20) {
			let t21: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
				let t22 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t21 = R(core::array::from_fn(|r| vld1q_u32((t22 as *const u32).add(8 * r))));
			} else {
				let mut t23 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
					let t24 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t25 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t23 = ldj_u32(|j| t24.add(j * t25) as *const u8);
				} else {
					let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t27 = ix_on(t20, t26);
					t23 = ld_u32(x11 as *const u8, t27, 1);
				}
				t21 = t23;
			}
			let t28 = splat(4294967295u32);
			let t29: R<1> = R([vsubq_u32(t28[0], t21[0])]);
			let t30 = splat64(x11.wrapping_add(372usize) as usize as u64);
			let t31 = i44b6f6fa60418a4c(l, lid0, t20, t30, t29);
		}
	}
}

/// `stats_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56dd51b4131eaad8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 112] {
	let mut x2 = [0u8; 112];
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 112] = [0u8; 112];
	if !any(&live) { return res; }
	x3 = icc6aaa53443cdadb(l, lid0, live, x0);
	let t0 = i51ca57f8c0a59267(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 72); }
	let t1 = i5d1e6755a9f85b05(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = i5f24ed675e925d7d(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = i089732c819d78a5d(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40usize));
		} else {
			let t5: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			t4 = iae1f517d99912b43(l, lid0, live, x1, t5);
		}
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t6 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 112]).read_unaligned();
	return res;
}

/// `runs_keys`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57147dbb4485bbdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(616u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5718bfe1b5c8a0ec(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if08c45f306bdab5c(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `sk_rank_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5762d2261d77eb42(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i39a4a961c3a90a2e(l, lid0, live, x1);
	let t0 = i3baf8410a39a5cfd(l, lid0, live, x3);
	let t1 = i1b82f67f19904546(l, lid0, live, x3);
	let t2 = i02c133942fbd0384(l, lid0, live, t0, t1);
	(x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
}

/// `wave_gate_pick_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57a602b249050177(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = i2f8c22e78badfcdb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2f8c22e78badfcdb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_docs`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57debe07090db760(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = i23fa898e87babca6(l, lid0, live, arg0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `consolidate_xpasses_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5895cd07f1db5f4e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = ia8dc7c4b583ee7d8(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ib3c0f76c4a5458d5(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ib3c0f76c4a5458d5(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `consolidate_enc_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58e5065d16f42b98(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = ib1ac329e94b9e363(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib1ac329e94b9e363(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_seed_seed_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58e7d38ee604ca1d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib26a861309f577cd(l, lid0, live, t0, t1, t2, t3, (x2.wrapping_add(8usize) as *const u32).read_unaligned());
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i590e6daa4d10d7b8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = id5fca817e27ac488(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x2[0], t2[0])]);
	let t4 = id54357cdfcf8d192(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = R([t4[0]]);
	x4 = ibec2856a1e328437(l, lid0, live, x0, x1, 76u32);
	let t5: R<1> = R([vcltq_u32(x3[0], x4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7: R<2>;
		let t8 = bits(&live);
		let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
		let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
		let mut t12 = [0u32; 16];
		let mut t13 = t8;
		while t13 != 0 {
			let j = t13.trailing_zeros() as usize;
			t13 &= t13 - 1;
			let t14 = ibda2be0d5585d43e(l, lid0, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, 0u32, t11[j]);
			let t15: u64 = t14;
			t12[j] = t15 as u32;
			t12[8 + j] = (t15 >> 32) as u32;
		}
		t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		x5 = R([t7[0]]);
		let t16: R<1> = R([vsubq_u32(x3[0], x4[0])]);
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, 80u32);
				t21[j] = t23;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t17 = ibec2856a1e328437(l, lid0, live, x0, x1, 80u32);
		}
		let t24: R<1> = R([vmulq_u32(t16[0], t17[0])]);
		let t25: R<1> = R([vaddq_u32(x4[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], x5[0])]);
		res = R([vbslq_u32(live[0], t26[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_clz64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5923df5ac12442c6(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).leading_zeros() as u64) as u32;
	return res;
}

/// `ch_negates_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5964bd03f8a12d12(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x6 = x5.wrapping_add(48u32);
	x7 = 0u32;
	x8 = (x0.wrapping_add((x5.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x7 < x8) { break; }
		x9 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t1: bool = (x10.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
		if t1 {
			t1 = (x10 & 255u32) == 255u32;
		}
		let mut t2: bool = t1;
		if t2 {
			let mut t3: bool = x9 == x4;
			if !t3 {
				t3 = i64636761eb6ea6c8(l, lid0, live, x0, x1, x2, x9, x4);
			}
			t2 = t3;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		x6 = x6.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x6.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5978cf63fd258542(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t10: R<1> = R([vaddq_u32(t9[0], t5[0])]);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], t10[0])]);
		let t13 = splat(448u32);
		let t14: R<1> = R([vaddq_u32(t13[0], t12[0])]);
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<1>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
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
			t16 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t24: R<1> = R([vaddq_u32(t23[0], t2[0])]);
		let t25: R<1> = R([vmulq_u32(t11[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t13[0], t25[0])]);
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30: R<1> = R([vcltq_u32(t29[0], x6[0])]);
			t28 = R([vandq_u32(t28[0], t30[0])]);
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = i0958c64b1272b930(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = iota(x5i);
			let t34 = ix_on(t28, t33);
			let t35 = ld_u64(x5b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *const u8, t34, 128);
			let t36 = ne64(t32, t35);
			let t37: R<1> = R([vandq_u32(t28[0], t36[0])]);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t37[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t37[0])]);
			}
			let t39: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		let t41: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t41) {
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t41[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t41[0])]);
		}
	}
	if any(&live) {
		let t43: R<2>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t47 = [0u32; 16];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, x2, t46[j]);
				let t50: u64 = t49 as usize as u64;
				t47[j] = t50 as u32;
				t47[8 + j] = (t50 >> 32) as u32;
			}
			t43 = core::mem::transmute::<[u32; 16], R<2>>(t47);
		} else {
			t43 = i4f1e80375c560e64(l, lid0, live, x0, x2, x3);
		}
		x12 = t43;
		let t51 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x13);
			let t54: R<1> = R([vcltq_u32(t53[0], x6[0])]);
			t52 = R([vandq_u32(t52[0], t54[0])]);
			if !any(&t52) { break; }
			let t55: R<2>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let t58 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], x13);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = core::mem::transmute::<[u32; 16], R<2>>(t59);
			} else {
				let t63 = splat(x13);
				t55 = ida10d64194e4ab8c(l, lid0, t52, x12, x7, t63);
			}
			let t64 = iota(x5i);
			let t65 = ix_on(t52, t64);
			let t66 = ld_u64(x5b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t65, 128);
			let t67 = ne64(t55, t66);
			let t68: R<1> = R([vandq_u32(t52[0], t67[0])]);
			{
				let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t68[0], t69[0], res[0])]);
				live = R([vbicq_u32(live[0], t68[0])]);
			}
			let t70: R<1> = R([vandq_u32(t52[0], live[0])]);
			let t71 = x13;
			x13 = x13.wrapping_add(1u32);
			t52 = R([vandq_u32(t52[0], live[0])]);
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t72[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}


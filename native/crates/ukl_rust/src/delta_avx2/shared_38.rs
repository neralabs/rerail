//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_label_grow`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia24cedc4624d8b5a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = 2u32.wrapping_mul(((x0.wrapping_add(56usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) <= x1;
	if !t0 {
		t0 = x1 >= 2048u32;
	}
	if t0 {
		return;
	}
	x2 = 0u32;
	loop {
		if !(x2 < x1) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			x4 = (x0.wrapping_add(18768usize).wrapping_add((x2 as u64).wrapping_mul(16u64) as usize).wrapping_add((x3 as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4 as u32);
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4.wrapping_shr(32u64 as u32) as u32);
			let t1 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(2u32.wrapping_mul(x1) as u64);
	x5 = 0u32;
	loop {
		if !(x5 < 2u32.wrapping_mul(x1)) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	x6 = 0u32;
	't4: loop {
		if !(x6 < x1) { break; }
		't5: {
			x7 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			x8 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			if ((x7) == (-1i64)) {
				break 't5;
			}
			x9 = if83b8e17a12650f2(l, lid0, live, x0, x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x8);
			let t6 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
			(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
		}
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `po_joins`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia25ace247d6cfb46(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = i8685deecc548af0a(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = i3101405974d17494(l, lid0, live, t2, 26u32);
	let t4 = ne64(x3, t3);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x1b as *const u8, t7, 128);
		let t9: R<2>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 25u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t9 = i3101405974d17494(l, lid0, t5, t8, 25u32);
		}
		let t16 = ne64(x3, t9);
		t6 = R([vbslq_u32(t5[0], t16[0], t6[0])]);
	}
	let t17: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t18: R<1> = t6;
	if any(&t17) {
		let t19 = ix_on(t17, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 128);
		let t21: R<2>;
		let t22 = bits(&t17);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, 27u32);
				let t27: u64 = t26 as u64;
				t24[j] = t27 as u32;
				t24[8 + j] = (t27 >> 32) as u32;
			}
			t21 = core::mem::transmute::<[u32; 16], R<2>>(t24);
		} else {
			t21 = i3101405974d17494(l, lid0, t17, t20, 27u32);
		}
		let t28 = ne64(x3, t21);
		t18 = R([vbslq_u32(t17[0], t28[0], t18[0])]);
	}
	res = t18;
	return res;
}

/// `ukl_atomic_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia285a6ebcf65d0a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<1> = R([vld1q_u32(t1.as_ptr().add(0))]);
	res = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	return res;
}

/// `wn_free`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia29734733255414f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) {
	let mut live = k;
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vsubq_u32(t2[0], t1[0])]);
	let t4 = splat64(x0.wrapping_add(384usize).wrapping_add(48usize) as usize as u64);
	let t5 = i71bb1b75f391f696(l, lid0, live, t4, t3);
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia319c2286e0c75c9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t23 = i99a9b593118a673c(l, lid0, arg0, t19, t20, x3, t21, t22);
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
								let t41 = iff28c07ef302c81e(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = iff28c07ef302c81e(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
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

/// `order_open_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3382ef874eedf65(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i468c0b5d5328f12c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i468c0b5d5328f12c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_key_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia346d8ac53f5ba74(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = R([veorq_u32(t0[0], x0[0])]);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut x3_j: u32 = t5[j];
				let mut x4_j: u32 = x4;
				let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let mut x5_j: u64 = (t6[8 + j] as u64) << 32 | t6[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x3);
				t8[j] = x3_j as u32;
				x3 = regs1(t8);
				let mut t9 = words2(x5);
				t9[j] = x5_j as u32;
				t9[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs2(t9);
			}
			break;
		}
		let t10 = splat(x4);
		let t11: R<1> = R([vcltq_u32(t10[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t11[0])]);
		if !any(&t1) { break; }
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<1> = R([x5[0]]);
		let t15: R<1> = R([veorq_u32(x3[0], t14[0])]);
		let t16 = splat(2246822519u32);
		let t17: R<1> = R([vmulq_u32(t15[0], t16[0])]);
		x3 = R([vbslq_u32(t1[0], t17[0], x3[0])]);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<1> = R([t18[0]]);
		let t20: R<1> = R([veorq_u32(x3[0], t19[0])]);
		let t21 = splat(3266489917u32);
		let t22: R<1> = R([vmulq_u32(t20[0], t21[0])]);
		x3 = R([vbslq_u32(t1[0], t22[0], x3[0])]);
		let t23: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x3[0], t25[0])]);
	return res;
}

/// `fx_removing`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia35c1c522885adbd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 2u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = a2 != 0u32;
	}
	res = t1;
	return res;
}

/// `phase_ixoffs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36d6e0ceda626d0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t1, 312);
	let t3 = splat(1u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = iota(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), t5[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t4[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t7, 312);
	let t9: R<1> = R([vaddq_u32(t8[0], t3[0])]);
	let mut t10x = [0u32; 8];
	let mut t10y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t10x.as_mut_ptr().add(8 * r), t5[r]); vst1q_u32(t10y.as_mut_ptr().add(8 * r), t9[r]); }
	for j in 0..8 { t10x[j] = (t10x[j] as u32).checked_rem(t10y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t10x.as_ptr().add(0))]);
	x7 = i8f44aee08e46e8f5(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = i72ab192a562ec65d(l, lid0, live, x0, x2b, x2i, x5);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		x8 = Z1;
		let t13 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t13, 312);
		let mut t14 = live;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut x3_j: u32 = t17[j];
					let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut x5_j: u32 = t18[j];
					let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut x6_j: u32 = t19[j];
					let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut x8_j: u32 = t20[j];
					let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut x9_j: u32 = t21[j];
					let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
					let mut x10_j: u32 = t22[j];
					let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut x11_j: u32 = t23[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)) as usize as u64) as u64).wrapping_add(220u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(312))) as usize as u64)) as u64)).wrapping_add(228u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t24 = words1(x8);
					t24[j] = x8_j as u32;
					x8 = regs1(t24);
					let mut t25 = words1(x9);
					t25[j] = x9_j as u32;
					x9 = regs1(t25);
					let mut t26 = words1(x10);
					t26[j] = x10_j as u32;
					x10 = regs1(t26);
					let mut t27 = words1(x11);
					t27[j] = x11_j as u32;
					x11 = regs1(t27);
				}
				break;
			}
			let t28: R<1> = R([vcltq_u32(x8[0], x9[0])]);
			t14 = R([vandq_u32(t14[0], t28[0])]);
			if !any(&t14) { break; }
			let t29: R<1> = R([vaddq_u32(x8[0], x9[0])]);
			x10 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			let t30 = iota(x1i);
			let t31 = ix_on(t14, t30);
			let t32 = ld_u64(x1b as *const u8, t31, 104);
			let t33 = ix_on(t14, t0);
			let t34 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t33, 312);
			let t35: R<1> = R([vmulq_u32(x5[0], t34[0])]);
			let t36: R<1> = R([vaddq_u32(t35[0], x10[0])]);
			let t37 = splat(4u32);
			let t38: R<1> = R([vmulq_u32(t37[0], t36[0])]);
			let t39: R<1> = R([vaddq_u32(x3[0], t38[0])]);
			let t40: R<1> = R([t39[0]]);
			let t41 = t32 + cat_w(t40, Z1);
			x11 = lda_u32(t41, t14);
			let t42 = ix_on(t14, t30);
			let t43 = ld_u64(x1b as *const u8, t42, 104);
			let t44 = ix_on(t14, t30);
			let t45 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t44, 104);
			let t46 = splat(8u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x11[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u64(t50, t14);
			let t52: R<1> = R([t51[0]]);
			let t53 = ix_on(t14, t0);
			let t54 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t53, 312);
			let t55: R<1> = R([vsubq_u32(t54[0], t3[0])]);
			let t56: R<1> = R([vandq_u32(t52[0], t55[0])]);
			let t57: R<1> = R([vcltq_u32(t56[0], x6[0])]);
			let t58: R<1> = R([vandq_u32(t14[0], t57[0])]);
			{
				let t59: R<1> = R([vaddq_u32(x10[0], t3[0])]);
				x8 = R([vbslq_u32(t58[0], t59[0], x8[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t14[0], t57[0])]);
			{
				x9 = R([vbslq_u32(t60[0], x10[0], x9[0])]);
			}
		}
		let t61 = splat(32u32);
		let t62: R<1> = R([vaddq_u32(x7[0], t61[0])]);
		let t63 = splat64(x0 as usize as u64);
		let t64 = i9b1c3f4b861184ea(l, lid0, live, t63, t62, 4u32);
		let t65 = splat(4u32);
		let t66: R<1> = R([vmulq_u32(t65[0], x6[0])]);
		let t67: R<1> = R([vaddq_u32(t64[0], t66[0])]);
		let t68 = words1(t67);
		stj_u32(live, x8, |j| (x0 as *mut u8).add(t68[j] as usize * 1));
	}
}

/// `merge_rowsout_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36f786101a11836(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iad60479da8891f27(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iad60479da8891f27(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_px_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia39657748b056f1a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = ie6fb055942485464(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
		} else {
			let t7 = ie6fb055942485464(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<1>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i3efa102eeb2d1d20(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(t8[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20: R<1> = R([vcltq_u32(t19[0], x7[0])]);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			t18 = R([vandq_u32(t18[0], t23[0])]);
			if !any(&t18) { break; }
			let t24: R<1>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i92bbc6577fd444bc(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				t24 = i92bbc6577fd444bc(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30: R<1> = R([vceqq_u32(t24[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t18[0], t30[0])]);
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t31[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t35: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_xhash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia412f52e7ad279e4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x11 = Z1;
	let mut x13 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x11 = R([veorq_u32(t0[0], x10[0])]);
	x12 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x12);
		let t3: R<1> = R([vcltq_u32(t2[0], x9[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat(x12);
		x13 = i2f2e4282c89d0505(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t4);
		let t5: R<1> = R([x13[0]]);
		let t6: R<1> = R([veorq_u32(x11[0], t5[0])]);
		let t7 = splat(2246822519u32);
		let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
		x11 = R([vbslq_u32(t1[0], t8[0], x11[0])]);
		let t9 = shr64(x13, 32u64 as u32);
		let t10: R<1> = R([t9[0]]);
		let t11: R<1> = R([veorq_u32(x11[0], t10[0])]);
		let t12 = splat(3266489917u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		x11 = R([vbslq_u32(t1[0], t13[0], x11[0])]);
		let t14: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t16: R<1> = R([vshlq_u32(x11[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x11[0], t16[0])]);
	return res;
}

/// `wv_refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4197ab82e416702(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(324u64);
	let t1 = Z1;
	let t2 = splat(x2);
	let t3 = i86bd19840e42dfa3(l, lid0, live, t0, t1, t2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `wave_head_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4360e3f4d00b0d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_sg_shuffle_up`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia43c7531c8b189b5(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let t2 = splat(x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
	let mut t4 = [0u32; 8];
	for j in 0..8 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7: R<1> = R([vcgeq_u32(t5[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		t8 = R([vbslq_u32(t9[0], x2[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], x0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `clif_rows_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia453644f7f2680f4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	x2 = x1;
	let t0 = x0 + splat64(x2 as u64);
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `probe_within`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia45b7671c8a4e10f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(184u64 as usize) as *mut u8).add(t1[j] as usize * 208));
	let t2 = words1(t0);
	stj_u64(live, x2, |j| (x0b.wrapping_add(192u64 as usize) as *mut u8).add(t2[j] as usize * 208));
	let t3 = words1(t0);
	stj_u64(live, x3, |j| (x0b.wrapping_add(200u64 as usize) as *mut u8).add(t3[j] as usize * 208));
}

/// `wave_semi_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4602cd1f48fdece(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4a95e9a6969dccb9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a95e9a6969dccb9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a1ab86f8177c7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned()) < (x2)) {
		t0 = x2;
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `wn_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a83651cf6a2e51(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>, x4: bool, x5: R<2>, x6b: *const u8, x6i: u32) -> R<1> {
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = i5f297755dbfa6683(l, lid0, live, x0, 0u32);
	x8 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x8);
		let t2: R<1> = R([vcltq_u32(t1[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x8);
		let t4: R<1> = R([vcltq_u32(t3[0], x3[0])]);
		let mut t5 = Z2;
		let t6: R<1> = R([vandq_u32(t0[0], t4[0])]);
		let t7: R<1> = R([vbicq_u32(t0[0], t4[0])]);
		if any(&t6) {
			let t8 = splat(8u32.wrapping_mul(x8));
			let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
			let t10 = ix_on(t6, t9);
			let t11 = ld_u64(x1 as *const u8, t10, 1);
			t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t11[r], t5[r])));
		}
		{
			let t12 = splat64(0i64 as u64);
			t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t12[r], t5[r])));
		}
		let t13 = iota(x6i);
		let t14 = words1(t13);
		stj_u64(t0, t5, |j| (x6b.wrapping_add((x8 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t14[j] as usize * 136));
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	if x4 {
		let t17 = iota(x6i);
		let t18: R<1> = R([vmulq_u32(t17[0], vdupq_n_u32(136))]);
		let t19: R<1> = R([vmulhiq_u32(t17[0], vdupq_n_u32(136))]);
		let t20 = cat_w(lo(t18), lo(t19));
		let t21 = splat64(x6b as usize as u64) + t20;
		let t22 = cat_w(lo(t21), hi(t21));
		let t23: R<1> = R([vshlq_n_u32::<3>(x7[0])]);
		let t24: R<1> = R([vshrq_n_u32::<29>(x7[0])]);
		let t25 = cat_w(t23, t24);
		let t26 = t22 + t25;
		sta_u64(t26, live, x5);
	}
	let t27: u32;
	if x4 {
		t27 = 1u32;
	} else {
		t27 = 0u32;
	}
	let t28 = splat(t27);
	res = R([vaddq_u32(x7[0], t28[0])]);
	return res;
}

/// `wv_hole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4d682d569154817(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = i50f14941f585e4f8(l, lid0, live, x0);
	x3 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, 0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		let t0: u32;
		if ((x4) == (0u32)) {
			t0 = 4294967295u32;
		} else {
			t0 = 0u32;
		}
		(x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `wave_seed_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4d6e58a1bcf883e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: *const u8 = core::ptr::null();
	let mut x21: *const u8 = core::ptr::null();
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			(x11.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(324usize) as *mut u32).write_unaligned(0u32);
			if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) == (1u32)) {
				(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
				(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
				(x11.wrapping_add(344usize) as *mut u64).write_unaligned(0u64);
				(x11.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			}
			let t11: u32;
			if (((arg2.wrapping_add(12usize) as *const u32).read_unaligned()) != (0u32)) {
				t11 = 1u32;
			} else {
				t11 = 0u32;
			}
			(x11.wrapping_add(352usize) as *mut u32).write_unaligned(t11);
			(x11.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t12: u32;
			if (((arg2.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
				t12 = 0u32;
			} else {
				t12 = 1u32;
			}
			(x11.wrapping_add(364usize) as *mut u32).write_unaligned(t12);
			(x11.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			x12 = 0u32;
			loop {
				if !(x12 < 16u32) { break; }
				(x11.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned(0u32);
				let t13 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			x13 = 0u32;
			loop {
				if !(x13 < 8u32) { break; }
				(x11.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(0u32);
				let t14 = x13;
				x13 = x13.wrapping_add(1u32);
			}
		}
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i8969a1015fadead2(l, lid0, live, x14, t15, x11, t16, t17, x15);
		x17 = i0062eac0917f9572(l, lid0, live, x14);
		let t18 = ia847df80af381a4b(l, lid0, live, arg5, 2u32, 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x16)) as u64);
		if !(t18) {
			return;
		}
		let t19 = ia847df80af381a4b(l, lid0, live, arg5, 4u32, 384u64);
		if !(t19) {
			return;
		}
		let t20 = ia847df80af381a4b(l, lid0, live, arg5, 6u32, 384u64);
		if !(t20) {
			return;
		}
		let t21 = ia847df80af381a4b(l, lid0, live, arg5, 7u32, 328u64);
		if !(t21) {
			return;
		}
		x18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x18.wrapping_add(320usize) as *mut u32).write_unaligned(x16);
		(x18.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x19.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
		(x19.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x20.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
		(x20.wrapping_add(324usize) as *mut u32).write_unaligned(0u32);
		(x21.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `wv_of_run`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia558972197c2c62a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: bool = false;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	x5 = iee1d838fefbc5380(l, lid0, live, x0, x2);
	x6 = i509aef1b9ec13f66(l, lid0, live, x0, x2);
	let mut t0: bool = x4 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x5.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() != x4;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) != ((x1.wrapping_add(332usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = x3 == 6u32;
	if t1 {
		let t2 = icacbdad8549add57(l, lid0, live, x0, x2);
		t1 = !t2;
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	let mut t3: bool = x3 == 1u32;
	if !t3 {
		t3 = x3 == 6u32;
	}
	x7 = t3;
	x8 = (x0.wrapping_add((x5.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	let t4: i32;
	if ((x8) == (7u32)) {
		t4 = (x3 == 5u32) as i32;
	} else {
		let t5 = i57b7276913479113(l, lid0, live, x0, x2);
		let t6: i32;
		if t5 {
			t6 = (x3 == 0u32) as i32;
		} else {
			t6 = ((((x0.wrapping_add((x5.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned() == 4294967295u32) as i32) == (x7 as i32)) as i32;
		}
		t4 = t6;
	}
	x9 = t4 != 0;
	let mut t7: bool = x6 == 0u32;
	if !t7 {
		t7 = x9;
	}
	res = t7;
	return res;
}

/// `phase_freeze`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia571b793ab55fbfc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = ide03f4a4ce2de1df(l, lid0, live, x0, x1);
	let t3 = i089732c819d78a5d(l, lid0, live, t2.as_ptr());
	let t4 = i5d1e6755a9f85b05(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `ch_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia571c110b6cd7139(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 12u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x4.wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
		x6 = 0u32;
		't1: loop {
			if !(x6 < x5) { break; }
			x7 = x4.wrapping_add(8u32).wrapping_add(4u32.wrapping_mul(x6));
			if ((x7) >= (x2)) {
				res = 4294967295u32;
				return res;
			}
			let mut t2: bool = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			if t2 {
				let t3 = i0adfd6447a528047(l, lid0, live, x0, x1, x7.wrapping_add(2u32));
				t2 = t3 == x3;
			}
			if t2 {
				res = x7;
				return res;
			}
			let t4 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		x4 = x4.wrapping_add(8u32.wrapping_add(4u32.wrapping_mul(x5)));
	}
	res = 4294967295u32;
	return res;
}

/// `ukl_atomic_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia580efaaa6ebae1e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<1> = R([vld1q_u32(t1.as_ptr().add(0))]);
	let t4 = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R([vmlaq_u32(vdupq_n_u32(t4), t3[0], vdupq_n_u32(x1))]);
	return res;
}

/// `wave_filter_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59ce21165bf5551(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `probe_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5c16cbc3ac1a6ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(112usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `hp_push`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5d1eefeaaa0c69c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = x2;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 8);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x4[0])]);
	let t5: R<1> = R([vaddq_u32(t2[0], t4[0])]);
	let t6 = words1(t5);
	stj_u64(live, x3, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
	let t7: R<1> = R([vandq_u32(x4[0], vdupq_n_u32(1u32))]);
	let t8 = splat(1u32);
	let t9: R<1> = R([vceqq_u32(t7[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	if any(&t10) {
		let t11 = ix_on(t10, t0);
		let t12 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t11, 8);
		let t13 = ix_on(t10, t0);
		let t14 = ld_u32(x1b as *const u8, t13, 8);
		let t15: R<1> = R([vsubq_u32(x4[0], t8[0])]);
		let t16: R<1> = R([vmulq_u32(t3[0], t15[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18 = ix_on(t10, t17);
		let t19 = ld_u64(x0 as *const u8, t18, 1);
		let t20: R<1>;
		let t21 = bits(&t10);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let mut t25 = [0u32; 8];
			let mut t26 = t21;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t22[j], ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64, ((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64);
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t20 = ibc9696348bf0613f(l, lid0, t10, t12, x3, t19);
		}
		let t28: R<1> = R([vandq_u32(t10[0], t20[0])]);
		if any(&t28) {
			let t29: R<1> = R([vsubq_u32(x4[0], t8[0])]);
			let t30 = bits(&t28);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
				let mut t33 = t30;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i0fddecb4ff05f357(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t31[j], t32[j]);
				}
			} else {
				i8eb97e28c0b86c28(l, lid0, t28, x0, x1b, x1i, x4, t29);
			}
			let t34: R<1> = R([vsubq_u32(x4[0], t8[0])]);
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					i5cfa47ceb118f54b(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t36[j]);
				}
			} else {
				i39af5393015f7600(l, lid0, t28, x0, x1b, x1i, t34);
			}
		}
		let t38: R<1> = R([vbicq_u32(t10[0], t20[0])]);
		if any(&t38) {
			let t39 = bits(&t38);
			if t39.count_ones() <= 2 {
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					i1520fd7f51fd6cce(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t40[j]);
				}
			} else {
				i58b74bd1d643203c(l, lid0, t38, x0, x1b, x1i, x4);
			}
		}
	}
	let t42: R<1> = R([vbicq_u32(live[0], t9[0])]);
	if any(&t42) {
		let t43 = Z1;
		let t44: R<1> = R([vcgtq_u32(x4[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(t42[0], t44[0])]);
		if any(&t45) {
			let t46: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32(-1))]);
			let t47: R<1> = R([vsubq_u32(t46[0], t8[0])]);
			let t48: R<1> = R([vshlq_u32(t47[0], vdupq_n_s32(-1))]);
			let t49 = splat(2u32);
			x5 = R([vmulq_u32(t49[0], t48[0])]);
			let t50 = ix_on(t45, t0);
			let t51 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t50, 8);
			let t52 = ix_on(t45, t0);
			let t53 = ld_u32(x1b as *const u8, t52, 8);
			let t54: R<1> = R([vmulq_u32(t3[0], x5[0])]);
			let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
			let t56 = ix_on(t45, t55);
			let t57 = ld_u64(x0 as *const u8, t56, 1);
			let t58: R<1>;
			let t59 = bits(&t45);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t51);
				let t61 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
				let mut t63 = [0u32; 8];
				let mut t64 = t59;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t60[j], ((t61[8 + j] as u64) << 32 | t61[j] as u64) as i64, ((t62[8 + j] as u64) << 32 | t62[j] as u64) as i64);
					t63[j] = if t65 { u32::MAX } else { 0 };
				}
				t58 = core::mem::transmute::<[u32; 8], R<1>>(t63);
			} else {
				t58 = ibc9696348bf0613f(l, lid0, t45, t51, x3, t57);
			}
			let t66: R<1> = R([vandq_u32(t45[0], t58[0])]);
			if any(&t66) {
				let t67 = bits(&t66);
				if t67.count_ones() <= 2 {
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t69 = t67;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						i5cfa47ceb118f54b(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t68[j]);
					}
				} else {
					i39af5393015f7600(l, lid0, t66, x0, x1b, x1i, x4);
				}
			}
			let t70: R<1> = R([vbicq_u32(t45[0], t58[0])]);
			if any(&t70) {
				let t71 = ix_on(t70, t0);
				let t72 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t71, 8);
				let t73 = ix_on(t70, t0);
				let t74 = ld_u32(x1b as *const u8, t73, 8);
				let t75: R<1> = R([vaddq_u32(x5[0], t8[0])]);
				let t76: R<1> = R([vmulq_u32(t3[0], t75[0])]);
				let t77: R<1> = R([vaddq_u32(t74[0], t76[0])]);
				let t78 = ix_on(t70, t77);
				let t79 = ld_u64(x0 as *const u8, t78, 1);
				let t80: R<1>;
				let t81 = bits(&t70);
				if t81.count_ones() <= 2 {
					let t82 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
					let t83 = core::mem::transmute::<R<2>, [u32; 16]>(t79);
					let t84 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
					let mut t85 = [0u32; 8];
					let mut t86 = t81;
					while t86 != 0 {
						let j = t86.trailing_zeros() as usize;
						t86 &= t86 - 1;
						let t87 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t82[j], ((t83[8 + j] as u64) << 32 | t83[j] as u64) as i64, ((t84[8 + j] as u64) << 32 | t84[j] as u64) as i64);
						t85[j] = if t87 { u32::MAX } else { 0 };
					}
					t80 = core::mem::transmute::<[u32; 8], R<1>>(t85);
				} else {
					t80 = ibc9696348bf0613f(l, lid0, t70, t72, t79, x3);
				}
				let t88: R<1> = R([vandq_u32(t70[0], t80[0])]);
				if any(&t88) {
					let t89 = bits(&t88);
					if t89.count_ones() <= 2 {
						let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t91 = t89;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							i1520fd7f51fd6cce(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t90[j]);
						}
					} else {
						i58b74bd1d643203c(l, lid0, t88, x0, x1b, x1i, x4);
					}
				}
			}
		}
	}
	res = R([vaddq_u32(x2[0], t8[0])]);
	return res;
}

/// `ix_entry`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5efe7b374f5c47b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `rg_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6494cf3d58179a2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut R<1>, x3: &mut R<1>, x4: &mut R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(234881024u32);
	let t6: R<1> = R([vandq_u32(t4[0], t5[0])]);
	x5 = R([vshlq_u32(t6[0], vnegq_s32(vdupq_n_s32((25u32 & 31) as i32)))]);
	let t7 = Z1;
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x6 = x1;
		x7 = 0u32;
		let mut t11 = live;
		loop {
			let t12 = splat(x7);
			let t13: R<1> = R([vcltq_u32(t12[0], x5[0])]);
			t11 = R([vandq_u32(t11[0], t13[0])]);
			if !any(&t11) { break; }
			let t14: R<1>;
			let t15 = bits(&t11);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ib9e2100fcd583f28(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j]);
					t18[j] = t20;
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				t14 = i5c19617aed58d7aa(l, lid0, t11, x0, x6);
			}
			x6 = R([vbslq_u32(t11[0], t14[0], x6[0])]);
			let t21: R<1> = R([vandq_u32(t11[0], live[0])]);
			let t22 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x6[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
		let t23 = ifdc26c7e174239d1(l, lid0, live, x0, x1, x6, &mut (*x3), &mut (*x4));
		res = R([vbslq_u32(live[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_lang_name`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6b5768d1d484c62(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 24]; 8] {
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
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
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
	let mut t21 = [[0u8; 24]; 8];
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x6_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x6_12);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `runs_net`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia71573b6ad53452b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i21437ad219764e5f(l, lid0, live, x0, x1);
	res = i97e47de068cd17ae(l, lid0, live, x0, t0);
	return res;
}

/// `merge_ranks_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia742758e4ca3ae6e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if75c70fdfb518d91(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if75c70fdfb518d91(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_loc`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia74b283322bfa4b0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 | x1.wrapping_shl(8u32 as u32)) | x2.wrapping_shl(16u32 as u32);
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia76361ed1946403f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 312);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i6630dbb93a430624(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 312);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 312);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7a883994139c7412(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t28);
		} else {
			t22 = i5d27fc58b0be2896(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `delta_begin_runs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia76c3198d4ef67f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut x8: bool = false;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = ic48bd467b4119623(l, lid0, live, x0, x1);
	x3 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	(x0.wrapping_add(328usize) as *mut u32).write_unaligned(810440018u32);
	(x0.wrapping_add(332usize) as *mut u32).write_unaligned(x2);
	(x0.wrapping_add(336usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(340usize) as *mut u32).write_unaligned(0u32);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, 1032u64);
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t0: u64;
		if ((x5) < (x3)) {
			t0 = x4;
		} else {
			t0 = 0u64;
		}
		(x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned(t0);
		if ((x5) < (x3)) {
			let t1: u32;
			if (((((x0.wrapping_add((((376u32).wrapping_add(x5)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
				t1 = 8u32;
			} else {
				t1 = 4u32;
			}
			x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add((t1 as u64).wrapping_mul(x2 as u64)));
		}
		let t2 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	(x0.wrapping_add(600usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x2 as u64)));
	(x0.wrapping_add(608usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x2 as u64)));
	x6 = i146fdf561b41165f(l, lid0, live, x2 as u64);
	(x0.wrapping_add(616usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
	(x0.wrapping_add(624usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		let mut t3: bool = x7 < x3;
		if t3 {
			t3 = i67207689baed5b99(l, lid0, live, x0, x7);
		}
		x8 = t3;
		let t4: u64;
		if x8 {
			t4 = x4;
		} else {
			t4 = 0u64;
		}
		(x0.wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *mut u64).write_unaligned(t4);
		if x8 {
			let t5 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
			x4 = i6d83eb77cf3ec40b(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2 as u64)));
		}
		let t6 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	(x0.wrapping_add(632usize) as *mut u32).write_unaligned(x6.wrapping_sub(1u64) as u32);
	x9 = 0u32;
	loop {
		if !(x9 < 16u32) { break; }
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(4294967295u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(4294967295u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t7 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	(x0.wrapping_add(636usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(640usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(644usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(x4.wrapping_sub(320u64));
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7725bb0e3ff11f9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = if247f00e12432f3f(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `phase_gone`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia778d6da5b31b726(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = i869658fcd4733343(l, lid0, live, t4, 24u32, t6, t8);
	let t10: R<1> = R([vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t11: R<1> = R([vaddq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([t11[0]]);
	let t13 = t2 + cat_w(t12, Z1);
	x4 = lda_u32(t13, live);
	let t14 = ix_on(live, t0);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19: R<1> = R([vmulq_u32(t18[0], x4[0])]);
	let t20: R<1> = R([vaddq_u32(t17[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = t15 + cat_w(t21, Z1);
	let t23 = lda_u32(t22, live);
	let t24 = idb197bc63cf29f8d(l, lid0, live, x1b, x1i, t23);
	let t25 = iota(0u32);
	let t26 = ix_on(live, t25);
	x5_0 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t26, 24);
	let t27 = ix_on(live, t25);
	x5_16 = ld_u32((t24.as_ptr() as *const u8).wrapping_add(16) as *const u8, t27, 24);
	let t28 = ix_on(live, t25);
	x5_20 = ld_u32((t24.as_ptr() as *const u8).wrapping_add(20) as *const u8, t28, 24);
	let t29 = iota(x3);
	x6 = R([vsubq_u32(t29[0], x5_0[0])]);
	let t30: R<1> = R([vcgeq_u32(x6[0], x5_16[0])]);
	let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
	{
		live = R([vbicq_u32(live[0], t31[0])]);
	}
	if any(&live) {
		let t32 = i5f24ed675e925d7d(l, lid0, live, x2);
		let t33: R<1> = R([vaddq_u32(x5_20[0], x6[0])]);
		let t34 = if887fe876c04e6f6(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		let t35 = splat(t32);
		i1e669210fcfff2be(l, lid0, live, x2, t35, t33, 0u32, t34);
		let t36 = i5f24ed675e925d7d(l, lid0, live, x2);
		let t37: R<1> = R([vaddq_u32(x5_20[0], x6[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x1b as *const u8, t38, 64);
		let t40 = ix_on(live, t0);
		let t41 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t40, 64);
		let t42: R<1> = R([vmulq_u32(t18[0], x4[0])]);
		let t43: R<1> = R([vaddq_u32(t41[0], t42[0])]);
		let t44: R<1> = R([t43[0]]);
		let t45 = t39 + cat_w(t44, Z1);
		let t46 = lda_u32(t45, live);
		let t47 = splat(t36);
		let t48 = cat_w(lo(t46), Z1);
		i1e669210fcfff2be(l, lid0, live, x2, t47, t37, 1u32, t48);
	}
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia78093b078aa8657(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
		let t7 = iff9882b37294cfe0(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i295c6991b10672d2(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `span_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia794f45399d118eb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `ic_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia79ce7418f96440c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z1; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = x5;
		return res;
	}
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(t8[0], live[0])]);
	if any(&t9) {
		let t10 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t11: R<1> = R([x1[0]]);
		let t12: R<1> = R([x3[0]]);
		let t13 = cat_w(t11, Z1) * cat_w(t12, Z1);
		let t14 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t15 = i800022d4b7c7e079(l, lid0, live, t10, t13, t14);
		res = x5 + t15;
		return res;
	}
	let t16 = splat(2u32);
	let t17: R<1> = R([vceqq_u32(x2[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		x6 = t4;
		let t19 = x0 + splat64(16u64);
		x7 = lda_u32(t19, live);
		let mut t20 = live;
		loop {
			let t21: R<1> = R([vsubq_u32(x7[0], x6[0])]);
			let t22: R<1> = R([vcgtq_u32(t21[0], t7[0])]);
			t20 = R([vandq_u32(t20[0], t22[0])]);
			if !any(&t20) { break; }
			let t23: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t23[0], vdupq_n_s32(-1))]);
			let t24: R<1>;
			let t25 = bits(&t20);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i17b04bd68410dd2f(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t24 = i8975444dc3212fe9(l, lid0, t20, x0, x8);
			}
			let t31: R<1> = R([vcleq_u32(t24[0], x1[0])]);
			let t32: R<1> = R([vandq_u32(t20[0], t31[0])]);
			{
				x6 = R([vbslq_u32(t32[0], x8[0], x6[0])]);
			}
			let t33: R<1> = R([vbicq_u32(t20[0], t31[0])]);
			{
				x7 = R([vbslq_u32(t33[0], x8[0], x7[0])]);
			}
		}
		let t34 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t35: R<1> = R([x6[0]]);
		let t36: R<1> = R([x3[0]]);
		let t37 = cat_w(t35, Z1) * cat_w(t36, Z1);
		let t38 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t39 = i800022d4b7c7e079(l, lid0, live, t34, t37, t38);
		res = x5 + t39;
		return res;
	}
	let t40 = splat(3u32);
	let t41: R<1> = R([vceqq_u32(x2[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(t41[0], live[0])]);
	if any(&t42) {
		let t43: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let mut t44 = Z2;
		let t45: R<1> = R([vandq_u32(live[0], t43[0])]);
		let t46: R<1> = R([vbicq_u32(live[0], t43[0])]);
		{
			let t47 = splat64(0u64);
			t44 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t47[r], t44[r])));
		}
		if any(&t46) {
			let t48: R<2>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8);
					let t54: u64 = t53 as usize as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
			} else {
				t48 = iebac7ddb61a85bb8(l, lid0, t46, x0);
			}
			let t55: R<1> = R([x1[0]]);
			let t56: R<1> = R([x3[0]]);
			let t57 = cat_w(t55, Z1) * cat_w(t56, Z1);
			let t58: R<2>;
			let t59 = bits(&t46);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t61 = [0u32; 16];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t60[j]);
					let t64: u64 = t63;
					t61[j] = t64 as u32;
					t61[8 + j] = (t64 >> 32) as u32;
				}
				t58 = core::mem::transmute::<[u32; 16], R<2>>(t61);
			} else {
				t58 = i5ea57dfc800e1234(l, lid0, t46, x3);
			}
			let t65: R<2>;
			let t66 = bits(&t46);
			if t66.count_ones() <= 2 {
				let t67 = core::mem::transmute::<R<2>, [u32; 16]>(t48);
				let t68 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
				let t69 = core::mem::transmute::<R<2>, [u32; 16]>(t58);
				let mut t70 = [0u32; 16];
				let mut t71 = t66;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, (t68[8 + j] as u64) << 32 | t68[j] as u64, (t69[8 + j] as u64) << 32 | t69[j] as u64);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t65 = core::mem::transmute::<[u32; 16], R<2>>(t70);
			} else {
				t65 = i800022d4b7c7e079(l, lid0, t46, t48, t57, t58);
			}
			t44 = R(core::array::from_fn(|r| vbslq_u32(t46[0], t65[r], t44[r])));
		}
		x9 = t44;
		let t74 = x0 + splat64(32u64);
		let t75 = lda_u64(t74, live);
		let t76 = ic6522407b9f492f1(l, lid0, live, x1, t75);
		let t77 = x5 + t76;
		let t78 = x0 + splat64(40u64);
		let t79 = lda_u64(t78, live);
		let t80 = t77 + t79;
		res = t80 + x9;
		return res;
	}
	let t81 = splat(4u32);
	let t82: R<1> = R([vceqq_u32(x2[0], t81[0])]);
	let t83: R<1> = R([vandq_u32(t82[0], live[0])]);
	if any(&t83) {
		x10 = ibb3056cac68f2731(l, lid0, live, x0);
		let t84 = addrs_w(x10, live);
		x11 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
		let t85 = x0 + splat64(16u64);
		let t86 = lda_u32(t85, live);
		let t87 = cat_w(lo(t86), Z1);
		let t88 = if6dd6dcdac8c3b8a(l, lid0, live, t87, x3);
		x12 = t88 * splat64(64u64);
		let t89: R<1> = R([x11[0]]);
		let t90: R<1> = R([x3[0]]);
		let t91 = cat_w(t89, Z1) * cat_w(t90, Z1);
		let t92 = i5ea57dfc800e1234(l, lid0, live, x3);
		x13 = i800022d4b7c7e079(l, lid0, live, x10, t91, t92);
		let t93: R<1> = R([x11[0]]);
		let t94: R<1> = R([x4[0]]);
		let t95 = cat_w(t93, Z1) * cat_w(t94, Z1);
		let t96 = x12 + t95;
		let t97 = i5ea57dfc800e1234(l, lid0, live, x4);
		x14 = i800022d4b7c7e079(l, lid0, live, x10, t96, t97);
		let t98 = splat(127u32);
		x15 = R([vandq_u32(x14[0], t98[0])]);
		let t99 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t100 = shr64(x14, 7u64 as u32);
		let t101: R<1> = R([vandq_u32(x1[0], t98[0])]);
		let t102: R<1> = R([t101[0]]);
		let t103: R<1> = R([x15[0]]);
		let t104 = cat_w(t102, Z1) * cat_w(t103, Z1);
		let t105 = t100 + t104;
		let t106 = i5ea57dfc800e1234(l, lid0, live, x15);
		x16 = i800022d4b7c7e079(l, lid0, live, t99, t105, t106);
		let t107 = x5 + x13;
		res = t107 + x16;
		return res;
	}
	let t108 = iebac7ddb61a85bb8(l, lid0, live, x0);
	let t109: R<1> = R([x1[0]]);
	let t110: R<1> = R([x4[0]]);
	let t111 = cat_w(t109, Z1) * cat_w(t110, Z1);
	let t112 = i5ea57dfc800e1234(l, lid0, live, x4);
	x17 = i800022d4b7c7e079(l, lid0, live, t108, t111, t112);
	let t113 = ibb3056cac68f2731(l, lid0, live, x0);
	let t114: R<1> = R([x3[0]]);
	let t115 = x17 * cat_w(t114, Z1);
	let t116 = i5ea57dfc800e1234(l, lid0, live, x3);
	let t117 = i800022d4b7c7e079(l, lid0, live, t113, t115, t116);
	res = x5 + t117;
	return res;
}

/// `st_neg`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7b8c25dc87fa410(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(16u32 as u32) & 1u32) != 0u32;
	return res;
}

/// `reach`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia847df80af381a4b(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) <= ((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))) {
		res = 1i32 != 0;
		return res;
	}
	let t0: u32;
	if ((x2) > (4294967295u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x2 as u32;
	}
	let t1 = ifd5f964c25f260ff(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t0);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `ch_shared`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia86517c652823539(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x5 = [[0u8; 208]; 8];
	let mut x6 = Z1;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = i6b67aabcebb81da9(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x6 = idbb6018b887d2e5d(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x6[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(2u32);
		let t8 = ie66e47c31f67939d(l, lid0, t2, t5, t6, x6, t7);
		let t9 = ne64(t8, x3);
		let t10: R<1> = R([vandq_u32(t2[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12 = splat(5u32);
			let t13 = ie66e47c31f67939d(l, lid0, t10, t5, t6, x6, t12);
			let t14 = i3fa33d6c9ecdfd8b(l, lid0, t10, x0, x1, t13, &mut x7);
			let t15 = splat(1u32);
			let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
			t11 = R([vbslq_u32(t10[0], t16[0], t11[0])]);
		}
		let t17 = eq64(x7, x4);
		let t18: R<1> = R([vandq_u32(t11[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t2[0], t18[0])]);
		{
			let t20 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t21: R<1> = R([vandq_u32(t2[0], live[0])]);
		x6 = idbb6018b887d2e5d(l, lid0, t21, x5.as_mut_ptr() as *const u8, 0u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia86ca38497f779f5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 312);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i440ae5bbf197d76d(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 312);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 312);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7a883994139c7412(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t28);
		} else {
			t22 = i5d27fc58b0be2896(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `ukl_tg_agree`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia87517d7e8824567(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, arg8: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = bits(&t3);
		if t4 != 0 {
		    let j = 31 - t4.leading_zeros() as usize;
		    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x0)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x3 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i20df2760bcb5ce2d(l, lid0, live);
	res = x3;
	return res;
}

/// `work_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia88c326129157283(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60] = [Z1; 15];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	let t1 = splat(64u32);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = splat(1u32);
	let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
	x2_12 = R([vshlq_u32(t4[0], vdupq_n_s32(-6))]);
	x3 = t1;
	x2_16 = x3;
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(x3[0], t6[0])]);
	x3 = icf62698554079511(l, lid0, live, t7);
	x2_20 = x3;
	let t8: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t9: R<1> = R([vaddq_u32(x3[0], t8[0])]);
	x3 = icf62698554079511(l, lid0, live, t9);
	x2_24 = x3;
	let t10: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x3 = icf62698554079511(l, lid0, live, t11);
	x2_28 = x3;
	let t12: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t13: R<1> = R([vmulq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vaddq_u32(x3[0], t13[0])]);
	x3 = icf62698554079511(l, lid0, live, t14);
	x2_32 = x3;
	let t15: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t16: R<1> = R([vmulq_u32(t5[0], t15[0])]);
	let t17: R<1> = R([vaddq_u32(x3[0], t16[0])]);
	x3 = icf62698554079511(l, lid0, live, t17);
	x2_36 = x3;
	let t18: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t19: R<1> = R([vaddq_u32(x3[0], t18[0])]);
	x3 = icf62698554079511(l, lid0, live, t19);
	x2_40 = x3;
	let t20: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t21: R<1> = R([vaddq_u32(x3[0], t20[0])]);
	x3 = icf62698554079511(l, lid0, live, t21);
	x2_44 = x3;
	let t22: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t23: R<1> = R([vaddq_u32(x3[0], t22[0])]);
	x3 = icf62698554079511(l, lid0, live, t23);
	x2_48 = x3;
	let t24: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t25: R<1> = R([vmulq_u32(t5[0], t24[0])]);
	let t26: R<1> = R([vaddq_u32(x3[0], t25[0])]);
	x3 = icf62698554079511(l, lid0, live, t26);
	x2_52 = x3;
	let t27: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t28: R<1> = R([vaddq_u32(x3[0], t27[0])]);
	x3 = icf62698554079511(l, lid0, live, t28);
	x2_56 = x3;
	let t29: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t30: R<1> = R([vmulq_u32(t5[0], t29[0])]);
	let t31: R<1> = R([vaddq_u32(x3[0], t30[0])]);
	x3 = icf62698554079511(l, lid0, live, t31);
	x2_60 = x3;
	let mut t32 = [[0u8; 64]; 8];
	let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x2_16);
	let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x2_20);
	let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x2_24);
	let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x2_28);
	let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x2_32);
	let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x2_36);
	let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x2_40);
	let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x2_44);
	let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x2_48);
	let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x2_52);
	let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x2_56);
	let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x2_60);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t46[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `ch_sj`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia88efc4e3f2d8073(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(3u32);
	res = ie66e47c31f67939d(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `order_passes_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8b2df14cf17a28e(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_128: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = ic2162f4df4cdfd21(l, lid0, splat(u32::MAX), arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_128 = (t0.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7, x6_128, x6_108);
	return res;
}

/// `seq_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8b5d9e5dc2c89e7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i2767ce6c0ca29164(l, lid0, live, x0, x1, x2);
	let t0: i64;
	if ((a0) == (0u32)) {
		let t1 = i4bda06a182ca5440(l, lid0, live, x0, x1, x2, a1 >= 3u32);
		t0 = iefb0112ff9c6b25b(l, lid0, live, a1, x3, t1);
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `wave_retract_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8ef6781bc592b63(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iab1a8b86649e58bf(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iab1a8b86649e58bf(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia91e1e4487bafdc3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = iabd999a9a86e77a5(l, lid0, live, x9);
	let t1 = i6fb247a44eee1e74(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(36u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i9ff15f087d4f79ec(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(288)) as *mut u8, 176); } }
	let t14 = splat64(x7 as usize as u64);
	let t15 = i075147a08bfd61a8(l, lid0, live, t14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t16 = iota(x4i);
	let t17 = words1(t16);
	stj_u64(live, t15, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t17[j] as usize * 288));
	let t18 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t19 = words1(t16);
	stj_u64(live, t18, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t19[j] as usize * 288));
	let t20 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t21 = words1(t16);
	stj_u64(live, t20, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t21[j] as usize * 288));
	let t22 = splat64(((x6.wrapping_add(396usize) as *const u32).read_unaligned() as i64) as u64);
	let t23 = words1(t16);
	stj_u64(live, t22, |j| (x4b.wrapping_add(200u64 as usize) as *mut u8).add(t23[j] as usize * 288));
	let t24 = splat64(((x6.wrapping_add(412usize) as *const u32).read_unaligned() as i64) as u64);
	let t25 = words1(t16);
	stj_u64(live, t24, |j| (x4b.wrapping_add(208u64 as usize) as *mut u8).add(t25[j] as usize * 288));
	let t26 = splat64(((x6.wrapping_add(416usize) as *const u32).read_unaligned() as i64) as u64);
	let t27 = words1(t16);
	stj_u64(live, t26, |j| (x4b.wrapping_add(216u64 as usize) as *mut u8).add(t27[j] as usize * 288));
	let t28 = splat64(((x6.wrapping_add(400usize) as *const u32).read_unaligned() as i64) as u64);
	let t29 = words1(t16);
	stj_u64(live, t28, |j| (x4b.wrapping_add(224u64 as usize) as *mut u8).add(t29[j] as usize * 288));
	let t30 = splat64(((x6.wrapping_add(404usize) as *const u32).read_unaligned() as i64) as u64);
	let t31 = words1(t16);
	stj_u64(live, t30, |j| (x4b.wrapping_add(232u64 as usize) as *mut u8).add(t31[j] as usize * 288));
	let t32 = splat64(((x6.wrapping_add(408usize) as *const u32).read_unaligned() as i64) as u64);
	let t33 = words1(t16);
	stj_u64(live, t32, |j| (x4b.wrapping_add(240u64 as usize) as *mut u8).add(t33[j] as usize * 288));
	let t34 = splat64(((x6.wrapping_add(420usize) as *const u32).read_unaligned() as i64) as u64);
	let t35 = words1(t16);
	stj_u64(live, t34, |j| (x4b.wrapping_add(248u64 as usize) as *mut u8).add(t35[j] as usize * 288));
	let t36 = splat64(((x6.wrapping_add(424usize) as *const u32).read_unaligned() as i64) as u64);
	let t37 = words1(t16);
	stj_u64(live, t36, |j| (x4b.wrapping_add(256u64 as usize) as *mut u8).add(t37[j] as usize * 288));
	let t38 = splat64(x6 as usize as u64);
	let t39 = words1(t16);
	stj_u64(live, t38, |j| (x4b.wrapping_add(264u64 as usize) as *mut u8).add(t39[j] as usize * 288));
	let t40 = splat(x9);
	let t41 = words1(t16);
	stj_u32(live, t40, |j| (x4b.wrapping_add(272u64 as usize) as *mut u8).add(t41[j] as usize * 288));
	let t42 = words1(t16);
	stj_u32(live, x3, |j| (x4b.wrapping_add(276u64 as usize) as *mut u8).add(t42[j] as usize * 288));
	let t43 = words1(t16);
	stj_u32(live, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0], |j| (x4b.wrapping_add(280u64 as usize) as *mut u8).add(t43[j] as usize * 288));
	let t44 = iabd999a9a86e77a5(l, lid0, live, x9);
	let t45 = i6fb247a44eee1e74(l, lid0, live, x6, x9);
	let t46: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t47 = splat(1u32);
	let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
	let t49: R<1> = R([vmulq_u32(t6[0], t48[0])]);
	let t50 = splat(t44.wrapping_add(36u32.wrapping_mul(t45)));
	let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
	let t52 = ix_on(live, t51);
	res = ld_u32(x6 as *const u8, t52, 1);
	return res;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i632362d34929747d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = if99aacb7f3facd95(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = R([vandq_u32(t0[0], t1[0])]);
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x14[0])]);
		let t6 = Z1;
		let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vmulq_u32(t4[0], t7[0])]);
		let t9 = splat(384u32);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12: R<1> = R([vceqq_u32(x16[0], t6[0])]);
		let t13: R<1> = R([vandq_u32(t2[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			let t17: R<1> = R([vsubq_u32(x16[0], t16[0])]);
			let t18 = i7a17bda62edc985b(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x14[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t20) {
				let t21: R<1> = R([vaddq_u32(x14[0], t16[0])]);
				let t22 = splat(x13);
				x14 = R([vandq_u32(t21[0], t22[0])]);
			}
		}
		let t23: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6399917cc34b4fba(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63b93dfffa026b6e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i60e4fcb998168fd8(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vmvnq_u32(t20[0])]);
	let mut t22: R<1> = t20;
	if any(&t21) {
		let t23: R<1>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			let t28 = if9cb0dc09e4ef856(l, lid0, t21, t17.as_ptr());
			t23 = splat(if t28 { u32::MAX } else { 0 });
		}
		t22 = R([vbslq_u32(t21[0], t23[0], t22[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i86f4558e6ca85366(l, lid0, live, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t29, (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), x17.wrapping_add(432usize));
		if !(t30) {
			i8d932a5564efb227(l, lid0, live, t17.as_ptr(), 6u32);
			return;
		}
		let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t33 = ice8caa1ae42aa2e5(l, lid0, live, t31, t15.as_ptr(), t32);
		ib7f17c693b772c4b(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t33.as_ptr(), 3u32, arg5);
		let t34 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t34) {
			let t35 = i224b40db9777a11f(l, lid0, live, t15.as_ptr(), x17);
			ib37bb9af0327c48c(l, lid0, live, x17, t35.as_ptr(), arg5);
		}
		let t36 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t36) {
			let t37 = i224b40db9777a11f(l, lid0, live, t15.as_ptr(), x17);
			i8112210e92a1cc94(l, lid0, live, t15.as_ptr(), x17, t37.as_ptr(), arg5);
		}
	}
}

/// `rl_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63bb7d88164dfb91(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i7c5854f00846a4b7(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x6[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = i726eb9c947aab882(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = i726eb9c947aab882(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t5[r], x7[t6][r])));
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t8 = i5fc9e3d704c246fd(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = i920ba0624b8dcef2(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x9[0]);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t19 = i46ba30499d95dd4a(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28: R<1> = R([vaddq_u32(x9[1][0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t19 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t32[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `cache_commit_commit_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6400819d8bc78fac(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i94de0586fcc07480(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i94de0586fcc07480(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `i128_line`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i641311186bea05e9(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> [[u8; 16]; 8] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0: R<1> = R([x0[0]]);
	x2 = cat_w(t0, Z1) * x1;
	let t1 = cat_w(lo(x0), Z1);
	let t2 = i71132898cbc0984b(l, lid0, live, t1, x1);
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = cat_w(lo(x0), Z1);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	{
		let t8 = splat64(0u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t4[r])));
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 8];
	let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
	let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x4_8);
	for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ch_reaches`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64636761eb6ea6c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = i25f768ffde258994(l, lid0, live, x0, x5);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i7bf2f0baf37b246f(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = i25f768ffde258994(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i7bf2f0baf37b246f(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = i25f768ffde258994(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15: bool = t11;
						if !t15 {
							let t16 = ibe35eb0c1eeabde3(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						if t15 {
							break 't9;
						}
						let t17 = i25f768ffde258994(l, lid0, live, x0, x7);
						(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t17 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t18 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t20 = i25f768ffde258994(l, lid0, live, x0, x11);
		let mut t21: bool = (t20 & 4u32) != 0u32;
		if t21 {
			let t22 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x11);
			t21 = t22 == x4;
		}
		if t21 {
			x10 = 1i32 != 0;
		}
		let t23 = i25f768ffde258994(l, lid0, live, x0, x11);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t23 & (!4u32));
		let t24 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `src_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6465de852a5e2b3a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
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
	let t7 = i753d7201a2e7c3de(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `order_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i648440efc5569bad(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibb116806632ad0f2(l, lid0, live, t11.as_ptr());
		let t13 = i5251d5b53e91f8ab(l, lid0, live, t11.as_ptr());
		ifcff0feaf7c64376(l, lid0, live, t11.as_ptr(), x12, (t11.as_ptr().wrapping_add(128usize) as *const u32).read_unaligned(), x12, t12, t13, (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
	}
}

/// `enc_min`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64966da535ac2d9c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `wv_run_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e5bf95a8940397(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z1; 4];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iadb7f030fcd238ef(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = Z1;
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = Z1;
		x3 = t3;
		x4 = if88dc1b009b9fcc4(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 88);
			let t10: R<2>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
				let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t14 = [0u32; 16];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t17 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[8 + j] = (t18 >> 32) as u32;
				}
				t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
			} else {
				t10 = i102499986f683236(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 88);
			let t22: R<1> = R([x4[0]]);
			let t23 = t21 + cat_w(t22, Z1);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25: R<1> = R([vcneq_u32(x7[0], t3[0])]);
				t24 = R([vandq_u32(t24[0], t25[0])]);
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27: R<1> = R([vsubq_u32(x7[0], t26[0])]);
				let t28 = i499977b79ee883d4(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29: R<1> = R([vandq_u32(t24[0], t28[0])]);
				{
					let t30 = x5;
					x5 = R([vsubq_u32(x5[0], t29[0])]);
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 88);
					let t34: R<1> = R([vsubq_u32(x7[0], t26[0])]);
					let t35 = splat(4u32);
					let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
					let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
					let t38: R<1> = R([t37[0]]);
					let t39 = t33 + cat_w(t38, Z1);
					x7 = lda_u32(t39, t31);
				}
			}
			res = R([vbslq_u32(live[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ic_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e9bf741cfb7e87(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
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
		loop {
			let t20: R<1> = R([vsubq_u32(x7[0], x6[0])]);
			let t21: R<1> = R([vcgtq_u32(t20[0], t7[0])]);
			let t22: R<1> = R([vandq_u32(t21[0], live[0])]);
			if !any(&t22) { break; }
			let t23: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t23[0], vdupq_n_s32(-1))]);
			let t24 = i8975444dc3212fe9(l, lid0, live, x0, x8);
			let t25: R<1> = R([vcleq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], live[0])]);
			if any(&t26) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t27 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t28: R<1> = R([x6[0]]);
		let t29: R<1> = R([x3[0]]);
		let t30 = cat_w(t28, Z1) * cat_w(t29, Z1);
		let t31 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t32 = i800022d4b7c7e079(l, lid0, live, t27, t30, t31);
		res = x5 + t32;
		return res;
	}
	let t33 = splat(3u32);
	let t34: R<1> = R([vceqq_u32(x2[0], t33[0])]);
	let t35: R<1> = R([vandq_u32(t34[0], live[0])]);
	if any(&t35) {
		let t36: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let mut t37 = Z2;
		let t38: R<1> = R([vandq_u32(live[0], t36[0])]);
		let t39: R<1> = R([vbicq_u32(live[0], t36[0])]);
		{
			let t40 = splat64(0u64);
			t37 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], t37[r])));
		}
		if any(&t39) {
			let t41: R<2>;
			let t42 = bits(&t39);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t44 = [0u32; 16];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8);
					let t47: u64 = t46 as usize as u64;
					t44[j] = t47 as u32;
					t44[8 + j] = (t47 >> 32) as u32;
				}
				t41 = core::mem::transmute::<[u32; 16], R<2>>(t44);
			} else {
				t41 = iebac7ddb61a85bb8(l, lid0, t39, x0);
			}
			let t48: R<1> = R([x1[0]]);
			let t49: R<1> = R([x3[0]]);
			let t50 = cat_w(t48, Z1) * cat_w(t49, Z1);
			let t51: R<2>;
			let t52 = bits(&t39);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t54 = [0u32; 16];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t53[j]);
					let t57: u64 = t56;
					t54[j] = t57 as u32;
					t54[8 + j] = (t57 >> 32) as u32;
				}
				t51 = core::mem::transmute::<[u32; 16], R<2>>(t54);
			} else {
				t51 = i5ea57dfc800e1234(l, lid0, t39, x3);
			}
			let t58: R<2>;
			let t59 = bits(&t39);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t41);
				let t61 = core::mem::transmute::<R<2>, [u32; 16]>(t50);
				let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
				let mut t63 = [0u32; 16];
				let mut t64 = t59;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, (t61[8 + j] as u64) << 32 | t61[j] as u64, (t62[8 + j] as u64) << 32 | t62[j] as u64);
					let t66: u64 = t65;
					t63[j] = t66 as u32;
					t63[8 + j] = (t66 >> 32) as u32;
				}
				t58 = core::mem::transmute::<[u32; 16], R<2>>(t63);
			} else {
				t58 = i800022d4b7c7e079(l, lid0, t39, t41, t50, t51);
			}
			t37 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t58[r], t37[r])));
		}
		x9 = t37;
		let t67 = x0 + splat64(32u64);
		let t68 = lda_u64(t67, live);
		let t69 = ic6522407b9f492f1(l, lid0, live, x1, t68);
		let t70 = x5 + t69;
		let t71 = x0 + splat64(40u64);
		let t72 = lda_u64(t71, live);
		let t73 = t70 + t72;
		res = t73 + x9;
		return res;
	}
	let t74 = splat(4u32);
	let t75: R<1> = R([vceqq_u32(x2[0], t74[0])]);
	let t76: R<1> = R([vandq_u32(t75[0], live[0])]);
	if any(&t76) {
		x10 = ibb3056cac68f2731(l, lid0, live, x0);
		let t77 = addrs_w(x10, live);
		x11 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
		let t78 = x0 + splat64(16u64);
		let t79 = lda_u32(t78, live);
		let t80 = cat_w(lo(t79), Z1);
		let t81 = if6dd6dcdac8c3b8a(l, lid0, live, t80, x3);
		x12 = t81 * splat64(64u64);
		let t82: R<1> = R([x11[0]]);
		let t83: R<1> = R([x3[0]]);
		let t84 = cat_w(t82, Z1) * cat_w(t83, Z1);
		let t85 = i5ea57dfc800e1234(l, lid0, live, x3);
		x13 = i800022d4b7c7e079(l, lid0, live, x10, t84, t85);
		let t86: R<1> = R([x11[0]]);
		let t87: R<1> = R([x4[0]]);
		let t88 = cat_w(t86, Z1) * cat_w(t87, Z1);
		let t89 = x12 + t88;
		let t90 = i5ea57dfc800e1234(l, lid0, live, x4);
		x14 = i800022d4b7c7e079(l, lid0, live, x10, t89, t90);
		let t91 = splat(127u32);
		x15 = R([vandq_u32(x14[0], t91[0])]);
		let t92 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t93 = shr64(x14, 7u64 as u32);
		let t94: R<1> = R([vandq_u32(x1[0], t91[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96: R<1> = R([x15[0]]);
		let t97 = cat_w(t95, Z1) * cat_w(t96, Z1);
		let t98 = t93 + t97;
		let t99 = i5ea57dfc800e1234(l, lid0, live, x15);
		x16 = i800022d4b7c7e079(l, lid0, live, t92, t98, t99);
		let t100 = x5 + x13;
		res = t100 + x16;
		return res;
	}
	let t101 = iebac7ddb61a85bb8(l, lid0, live, x0);
	let t102: R<1> = R([x1[0]]);
	let t103: R<1> = R([x4[0]]);
	let t104 = cat_w(t102, Z1) * cat_w(t103, Z1);
	let t105 = i5ea57dfc800e1234(l, lid0, live, x4);
	x17 = i800022d4b7c7e079(l, lid0, live, t101, t104, t105);
	let t106 = ibb3056cac68f2731(l, lid0, live, x0);
	let t107: R<1> = R([x3[0]]);
	let t108 = x17 * cat_w(t107, Z1);
	let t109 = i5ea57dfc800e1234(l, lid0, live, x3);
	let t110 = i800022d4b7c7e079(l, lid0, live, t106, t108, t109);
	res = x5 + t110;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i651eefa97f099607(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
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
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t7[j];
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let mut x3_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t9[j];
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t10[j];
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t11[j];
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((x6_j) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u32);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t12 = words1(x4);
				t12[j] = x4_j as u32;
				x4 = regs1(t12);
				let mut t13 = words1(x5);
				t13[j] = x5_j as u32;
				x5 = regs1(t13);
				let mut t14 = words1(x6);
				t14[j] = x6_j as u32;
				x6 = regs1(t14);
			}
			break;
		}
		let t15: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		t4 = R([vandq_u32(t4[0], t15[0])]);
		if !any(&t4) { break; }
		let t16: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t16[0], vdupq_n_s32(-1))]);
		let t17: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t18: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t19 = cat_w(t17, t18);
		let t20 = x3 + t19;
		let t21 = lda_u32(t20, t4);
		let t22: R<1> = R([vcltq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([vandq_u32(t4[0], t22[0])]);
		{
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
			x4 = R([vbslq_u32(t23[0], t25[0], x4[0])]);
		}
		let t26: R<1> = R([vbicq_u32(t4[0], t22[0])]);
		{
			x5 = R([vbslq_u32(t26[0], x6[0], x5[0])]);
		}
	}
	let t27: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t28: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
	let t29: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
	let t30 = cat_w(t28, t29);
	let t31 = x3 + t30;
	let t32 = lda_u32(t31, live);
	let t33: R<1> = R([vceqq_u32(t32[0], x1[0])]);
	let t34: R<1> = R([vandq_u32(t27[0], t33[0])]);
	let mut t35 = Z2;
	let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
	let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
	{
		let t38: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = x3 + t40;
		t35 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t41[r], t35[r])));
	}
	{
		let t42 = splat64(0u64);
		t35 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t42[r], t35[r])));
	}
	res = t35;
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65225fd7f82dc69b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i88e5986025fa4661(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], t0[0])]);
	let t3 = splat(336u32);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `fx_lo`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652e6620f433241a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_label_slot`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6530994c99f3902c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t1: R<1> = R([t0[0]]);
	let t2 = splat(x2);
	x3 = R([vandq_u32(t1[0], t2[0])]);
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: i64 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words1(x3);
				t9[j] = x3_j as u32;
				x3 = regs1(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13 = ix_on(t3, x3);
		let t14 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t13, 16);
		let t15 = ne64(t14, x1);
		let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
		t3 = R([vandq_u32(t3[0], t16[0])]);
		if !any(&t3) { break; }
		let t17 = splat(1u32);
		let t18: R<1> = R([vaddq_u32(x3[0], t17[0])]);
		let t19 = splat(x2);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		x3 = R([vbslq_u32(t3[0], t20[0], x3[0])]);
	}
	res = x3;
	return res;
}

/// `delta_sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6531413071c4047c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1 as u64);
	let t1 = lda_u32(t0, live);
	let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x2[0], t3[0])]);
	}
	{
		let t6 = Z1;
		t3 = R([vbslq_u32(t5[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `consolidate_encruns_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i655c724776d1b671(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `wv_run_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6569f6aa544a0cdc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z1; 4];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iadb7f030fcd238ef(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = Z1;
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = Z1;
		x3 = t3;
		x4 = i4788c1015e49cff6(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 88);
			let t10: R<2>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
				let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t14 = [0u32; 16];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t17 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[8 + j] = (t18 >> 32) as u32;
				}
				t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
			} else {
				t10 = i102499986f683236(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 88);
			let t22: R<1> = R([x4[0]]);
			let t23 = t21 + cat_w(t22, Z1);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25: R<1> = R([vcneq_u32(x7[0], t3[0])]);
				t24 = R([vandq_u32(t24[0], t25[0])]);
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27: R<1> = R([vsubq_u32(x7[0], t26[0])]);
				let t28 = ic57bd94cbd32bbe2(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29: R<1> = R([vandq_u32(t24[0], t28[0])]);
				{
					let t30 = x5;
					x5 = R([vsubq_u32(x5[0], t29[0])]);
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 88);
					let t34: R<1> = R([vsubq_u32(x7[0], t26[0])]);
					let t35 = splat(4u32);
					let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
					let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
					let t38: R<1> = R([t37[0]]);
					let t39 = t33 + cat_w(t38, Z1);
					x7 = lda_u32(t39, t31);
				}
			}
			res = R([vbslq_u32(live[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `i128_top`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i657546445d0f8f16(l: &Launch, lid0: u32, k: R<1>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = !0u64;
	x0_8 = 9223372036854775807i64;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `fx_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65c44fa4aefaaf28(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = splat(a0);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t1[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		t6 = R([vbslq_u32(t8[0], t0[0], t6[0])]);
	}
	res = t6;
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65e9edabd4d55458(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0: i64;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		let t2 = id7f62e59ff03d75f(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
		let t3 = (bits(&live).trailing_zeros() as usize).min(7);
		let t4 = core::mem::transmute::<R<2>, [u32; 16]>(t2);
		t0 = { let j = t3; (((t4[8 + j] as u64) << 32 | t4[j] as u64) as i64) };
	} else {
		let t5 = i7a883994139c7412(l, lid0, live, a3, a4, x1, x2);
		let t6 = (bits(&live).trailing_zeros() as usize).min(7);
		let t7 = core::mem::transmute::<R<2>, [u32; 16]>(t5);
		t0 = { let j = t6; (((t7[8 + j] as u64) << 32 | t7[j] as u64) as i64) };
	}
	res = t0;
	return res;
}

/// `xt_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66203369f83ff588(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<1>, x5: *const u8) -> [[u8; 88]; 8] {
	let mut x6 = [[0u8; 88]; 8];
	let mut live = k;
	let mut res: [[u8; 88]; 8] = [[0u8; 88]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 88));
	let t3 = splat64(x1 as usize as u64);
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 88));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words1(t1);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t6[j] as usize * 88));
	let t7 = splat64(x3 as usize as u64);
	let t8 = words1(t1);
	stj_u64(live, t7, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t8[j] as usize * 88));
	let t9 = words1(t1);
	stj_u32(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t9[j] as usize * 88));
	let t10 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t10[j] != 0 { core::ptr::copy(x5, ((x6.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 48); } }
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *const [u8; 88]).read_unaligned(); } }
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6630dbb93a430624(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 312);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 312);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i4de264f04be4aa27(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 312);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 312);
			let t24 = i726eb9c947aab882(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i40203ab05b57a920(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_count`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66552f1da0295475(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>, x4: &mut R<2>) -> R<1> {
	let mut x5 = [[0u8; 24]; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let mut x16: u64 = 0;
	let mut x18: u64 = 0;
	let mut x6 = Z1;
	let [mut x9, mut x10, mut x12, mut x13, mut x14, mut x15, mut x17, mut x19, mut x20] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words1(t0);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words1(t0);
	stj_u8(live, t4, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[8 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t11 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = 0u32;
		loop {
			if !(x7 < 256u32) { break; }
			let t18 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x8 = 0u32;
		loop {
			if !(x8 < 256u32) { break; }
			let t20: R<2>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 16];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t25 = i5ad7abb50c6bcaf2(l, lid0, t24);
					let t26: u64 = t25;
					t22[j] = t26 as u32;
					t22[8 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<2>>(t22);
			} else {
				t20 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			}
			let t27 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 16];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t33 = i5ad7abb50c6bcaf2(l, lid0, t32);
				let t34: u64 = t33;
				t30[j] = t34 as u32;
				t30[8 + j] = (t34 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			t28 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x9 = t28;
		let t35 = splat64(0u64);
		x10 = t35;
		let t36 = ix_on(live, t0);
		let t37 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t36, 24);
		let t38: R<1> = R([vceqzq_u32(t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		{
			let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t39[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
		if any(&live) {
			let t41 = Z1;
			let t42: R<1> = R([vceqq_u32(x6[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			if any(&t43) {
				x11 = 0u64;
				let mut t44 = t43;
				loop {
					let t45 = lt64(splat64(x11), x9);
					let t46 = ix_on(t44, t0);
					let t47 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t46, 24);
					let t48: R<1> = R([vtstq_u32(t47[0], t47[0])]);
					let t49: R<1> = R([vandq_u32(t45[0], t48[0])]);
					t44 = R([vandq_u32(t44[0], t49[0])]);
					if !any(&t44) { break; }
					let t50: R<2>;
					let t51 = bits(&t44);
					if t51.count_ones() <= 2 {
						let mut t52 = [0u32; 16];
						let mut t53 = t51;
						while t53 != 0 {
							let j = t53.trailing_zeros() as usize;
							t53 &= t53 - 1;
							let t54: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t55 = i5ad7abb50c6bcaf2(l, lid0, t54);
							let t56: u64 = t55;
							t52[j] = t56 as u32;
							t52[8 + j] = (t56 >> 32) as u32;
						}
						t50 = core::mem::transmute::<[u32; 16], R<2>>(t52);
					} else {
						t50 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t57: R<2>;
					let t58 = bits(&t44);
					if t58.count_ones() <= 2 {
						let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t50);
						let mut t60 = [0u32; 16];
						let mut t61 = t58;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t59[8 + j] as u64) << 32 | t59[j] as u64);
							let t63: u64 = t62 as u64;
							t60[j] = t63 as u32;
							t60[8 + j] = (t63 >> 32) as u32;
						}
						t57 = core::mem::transmute::<[u32; 16], R<2>>(t60);
					} else {
						t57 = icf9216f333892545(l, lid0, t44, t50);
					}
					x12 = t57;
					let t64: R<2>;
					let t65 = bits(&t44);
					if t65.count_ones() <= 2 {
						let mut t66 = [0u32; 16];
						let mut t67 = t65;
						while t67 != 0 {
							let j = t67.trailing_zeros() as usize;
							t67 &= t67 - 1;
							let t68: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t69 = i5ad7abb50c6bcaf2(l, lid0, t68);
							let t70: u64 = t69;
							t66[j] = t70 as u32;
							t66[8 + j] = (t70 >> 32) as u32;
						}
						t64 = core::mem::transmute::<[u32; 16], R<2>>(t66);
					} else {
						t64 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					x13 = t64;
					let t71 = eq64(x12, x3);
					let t72: R<1> = R([vandq_u32(t44[0], t71[0])]);
					{
						x10 = R(core::array::from_fn(|r| vbslq_u32(t72[0], x13[r], x10[r])));
					}
					let t73: R<1> = R([vandq_u32(t44[0], live[0])]);
					let t74 = x11;
					x11 = x11.wrapping_add(1u64);
				}
			}
			let t75: R<1> = R([vbicq_u32(live[0], t42[0])]);
			if any(&t75) {
				let t76: R<1> = R([vceqq_u32(x6[0], t7[0])]);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				if any(&t77) {
					let t78: R<2>;
					let t79 = bits(&t77);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 16];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t83 = i5ad7abb50c6bcaf2(l, lid0, t82);
							let t84: u64 = t83;
							t80[j] = t84 as u32;
							t80[8 + j] = (t84 >> 32) as u32;
						}
						t78 = core::mem::transmute::<[u32; 16], R<2>>(t80);
					} else {
						t78 = i1420ba1b9add0390(l, lid0, t77, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t85: R<2>;
					let t86 = bits(&t77);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t78);
						let mut t88 = [0u32; 16];
						let mut t89 = t86;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t87[8 + j] as u64) << 32 | t87[j] as u64);
							let t91: u64 = t90 as u64;
							t88[j] = t91 as u32;
							t88[8 + j] = (t91 >> 32) as u32;
						}
						t85 = core::mem::transmute::<[u32; 16], R<2>>(t88);
					} else {
						t85 = icf9216f333892545(l, lid0, t77, t78);
					}
					x14 = t85;
					x15 = t35;
					x16 = 0u64;
					let mut t92 = t77;
					loop {
						let t93 = lt64(splat64(x16), x9);
						let t94 = ix_on(t92, t0);
						let t95 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t94, 24);
						let t96: R<1> = R([vtstq_u32(t95[0], t95[0])]);
						let t97: R<1> = R([vandq_u32(t93[0], t96[0])]);
						t92 = R([vandq_u32(t92[0], t97[0])]);
						if !any(&t92) { break; }
						let t98: R<2>;
						let t99 = bits(&t92);
						if t99.count_ones() <= 2 {
							let mut t100 = [0u32; 16];
							let mut t101 = t99;
							while t101 != 0 {
								let j = t101.trailing_zeros() as usize;
								t101 &= t101 - 1;
								let t102: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t103 = i5ad7abb50c6bcaf2(l, lid0, t102);
								let t104: u64 = t103;
								t100[j] = t104 as u32;
								t100[8 + j] = (t104 >> 32) as u32;
							}
							t98 = core::mem::transmute::<[u32; 16], R<2>>(t100);
						} else {
							t98 = i1420ba1b9add0390(l, lid0, t92, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x15 = x15 + t98;
						let t105: R<2>;
						let t106 = bits(&t92);
						if t106.count_ones() <= 2 {
							let mut t107 = [0u32; 16];
							let mut t108 = t106;
							while t108 != 0 {
								let j = t108.trailing_zeros() as usize;
								t108 &= t108 - 1;
								let t109: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t110 = i5ad7abb50c6bcaf2(l, lid0, t109);
								let t111: u64 = t110;
								t107[j] = t111 as u32;
								t107[8 + j] = (t111 >> 32) as u32;
							}
							t105 = core::mem::transmute::<[u32; 16], R<2>>(t107);
						} else {
							t105 = i1420ba1b9add0390(l, lid0, t92, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x17 = t105;
						let t112 = x14 + x15;
						let t113 = eq64(t112, x3);
						let t114: R<1> = R([vandq_u32(t92[0], t113[0])]);
						{
							x10 = R(core::array::from_fn(|r| vbslq_u32(t114[0], x17[r], x10[r])));
						}
						let t115: R<1> = R([vandq_u32(t92[0], live[0])]);
						let t116 = x16;
						x16 = x16.wrapping_add(1u64);
					}
				}
				let t117: R<1> = R([vbicq_u32(t75[0], t76[0])]);
				if any(&t117) {
					let t118 = splat(2u32);
					let t119: R<1> = R([vceqq_u32(x6[0], t118[0])]);
					let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
					if any(&t120) {
						x18 = 0u64;
						let mut t121 = t120;
						loop {
							let t122 = lt64(splat64(x18), x9);
							let t123 = ix_on(t121, t0);
							let t124 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t123, 24);
							let t125: R<1> = R([vtstq_u32(t124[0], t124[0])]);
							let t126: R<1> = R([vandq_u32(t122[0], t125[0])]);
							t121 = R([vandq_u32(t121[0], t126[0])]);
							if !any(&t121) { break; }
							let t127: R<2>;
							let t128 = bits(&t121);
							if t128.count_ones() <= 2 {
								let mut t129 = [0u32; 16];
								let mut t130 = t128;
								while t130 != 0 {
									let j = t130.trailing_zeros() as usize;
									t130 &= t130 - 1;
									let t131: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t132 = i5ad7abb50c6bcaf2(l, lid0, t131);
									let t133: u64 = t132;
									t129[j] = t133 as u32;
									t129[8 + j] = (t133 >> 32) as u32;
								}
								t127 = core::mem::transmute::<[u32; 16], R<2>>(t129);
							} else {
								t127 = i1420ba1b9add0390(l, lid0, t121, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x19 = t127;
							let t134: R<2>;
							let t135 = bits(&t121);
							if t135.count_ones() <= 2 {
								let mut t136 = [0u32; 16];
								let mut t137 = t135;
								while t137 != 0 {
									let j = t137.trailing_zeros() as usize;
									t137 &= t137 - 1;
									let t138: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t139 = i5ad7abb50c6bcaf2(l, lid0, t138);
									let t140: u64 = t139;
									t136[j] = t140 as u32;
									t136[8 + j] = (t140 >> 32) as u32;
								}
								t134 = core::mem::transmute::<[u32; 16], R<2>>(t136);
							} else {
								t134 = i1420ba1b9add0390(l, lid0, t121, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x20 = t134;
							let t141 = eq64(x19, x3);
							let t142: R<1> = R([vandq_u32(t121[0], t141[0])]);
							{
								x10 = R(core::array::from_fn(|r| vbslq_u32(t142[0], x20[r], x10[r])));
							}
							let t143: R<1> = R([vandq_u32(t121[0], live[0])]);
							let t144 = x18;
							x18 = x18.wrapping_add(1u64);
						}
					}
					let t145: R<1> = R([vbicq_u32(t117[0], t119[0])]);
					{
						let t146 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t145[0], t146[0], res[0])]);
						live = R([vbicq_u32(live[0], t145[0])]);
					}
				}
			}
			if any(&live) {
				let t147 = ix_on(live, t0);
				let t148 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t147, 24);
				let t149: R<1> = R([vceqzq_u32(t148[0])]);
				let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
				{
					let t151 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t150[0], t151[0], res[0])]);
					live = R([vbicq_u32(live[0], t150[0])]);
				}
				if any(&live) {
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x10[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
					let t152 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t152[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `wv_map_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i667885f33e57bc4e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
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
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
		let t11 = splat(8u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t13: R<1> = R([vaddq_u32(t12[0], t5[0])]);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(480u32);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t10 + cat_w(t18, Z1);
		x8 = lda_u32(t19, t7);
		let t20: R<1>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 88);
		let t29: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t30: R<1> = R([vaddq_u32(t29[0], t2[0])]);
		let t31: R<1> = R([vmulq_u32(t14[0], t30[0])]);
		let t32: R<1> = R([vaddq_u32(t16[0], t31[0])]);
		let t33: R<1> = R([t32[0]]);
		let t34 = t28 + cat_w(t33, Z1);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37: R<1> = R([vcltq_u32(t36[0], x6[0])]);
			t35 = R([vandq_u32(t35[0], t37[0])]);
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i7e855806cf55bc18(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42: R<1> = R([vandq_u32(t35[0], t41[0])]);
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t42[0], t43[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t44: R<1> = R([vandq_u32(t35[0], live[0])]);
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = R([vandq_u32(t35[0], live[0])]);
		}
		let t46: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t46[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], t46[0])]);
		}
	}
	if any(&live) {
		let t48: R<2>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t52 = [0u32; 16];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[8 + j] = (t55 >> 32) as u32;
			}
			t48 = core::mem::transmute::<[u32; 16], R<2>>(t52);
		} else {
			t48 = i102499986f683236(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59: R<1> = R([vcltq_u32(t58[0], x6[0])]);
			t57 = R([vandq_u32(t57[0], t59[0])]);
			if !any(&t57) { break; }
			let t60: R<2>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[8 + j] = (t67 >> 32) as u32;
				}
				t60 = core::mem::transmute::<[u32; 16], R<2>>(t64);
			} else {
				let t68 = splat(x13);
				t60 = ida10d64194e4ab8c(l, lid0, t57, x12, x7, t68);
			}
			let t69 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71: R<1> = R([vandq_u32(t57[0], t70[0])]);
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t71[0], t72[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
			let t73: R<1> = R([vandq_u32(t57[0], live[0])]);
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = R([vandq_u32(t57[0], live[0])]);
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t75[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_rules`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66cbcdea38c251b5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> u32 {
    let a0: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6753cef51633a2d(l, lid0, live, a0);
	let t1: u32;
	if ((t0) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		let t2 = if6753cef51633a2d(l, lid0, live, a0);
		t1 = i79a67b89af92e6ed(l, lid0, live, arg0, t2);
	}
	res = t1;
	return res;
}

/// `wv_settled`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6703dce0e501dc3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x5 = i096e30986a79374c(l, lid0, live, x0, t0, 4u32);
	x6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x5 == 4294967295u32;
	if !t1 {
		t1 = x5.checked_div(8u32).unwrap_or(0) != x3;
	}
	if t1 {
		res = 4294967295u32;
		return res;
	}
	let t2: i32;
	if ((x4) == (4u32)) {
		let mut t3: bool = x6 == 5u32;
		if !t3 {
			t3 = x6 == 6u32;
		}
		let mut t4: bool = t3;
		if !t4 {
			t4 = x6 == 7u32;
		}
		t2 = t4 as i32;
	} else {
		let mut t5: bool = x4 == 3u32;
		if t5 {
			t5 = x6 == 0u32;
		}
		let mut t6: bool = t5;
		if t6 {
			t6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
		}
		t2 = t6 as i32;
	}
	x7 = t2 != 0;
	let t7: u32;
	if x7 {
		t7 = x5.checked_rem(8u32).unwrap_or(0);
	} else {
		t7 = 4294967295u32;
	}
	res = t7;
	return res;
}

/// `delta_key_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67207689baed5b99(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6754608daadf64a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `wv_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6777f8b222fb2f43(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4 = [[0u8; 24]; 8];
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
				let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = iafd2418960552b15(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = core::mem::transmute::<[u32; 8], R<1>>(t11);
			} else {
				t7 = idbde928f9b9e775c(l, lid0, t6, x0, x2);
			}
			let t14 = Z1;
			let t15: R<1> = R([vcneq_u32(t7[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t6[0], t15[0])]);
			let mut t17: R<1> = t15;
			if any(&t16) {
				let t18: R<1>;
				let t19 = bits(&t16);
				if t19.count_ones() <= 2 {
					let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t22 = [0u32; 8];
					let mut t23 = t19;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = if1238c6aaf5a8fc7(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j]);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t18 = core::mem::transmute::<[u32; 8], R<1>>(t22);
				} else {
					t18 = ia7ebd02734c07b0b(l, lid0, t16, x0, x2);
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
					let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t34 = [0u32; 8];
					let mut t35 = t31;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i158451c689b16b66(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
						t34[j] = vgetq_lane_u32::<0>(t36[0]);
					}
					t30 = core::mem::transmute::<[u32; 8], R<1>>(t34);
				} else {
					t30 = ib7b113c1d8f6cff5(l, lid0, t29, x0, x2);
				}
				let t37: R<1> = R([vandq_u32(t29[0], t30[0])]);
				let mut t38: R<1> = t30;
				if any(&t37) {
					let t39: R<1>;
					let t40 = bits(&t37);
					if t40.count_ones() <= 2 {
						let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
						let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t43 = [0u32; 8];
						let mut t44 = t40;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = if1238c6aaf5a8fc7(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
							t43[j] = vgetq_lane_u32::<0>(t45[0]);
						}
						t39 = core::mem::transmute::<[u32; 8], R<1>>(t43);
					} else {
						t39 = ia7ebd02734c07b0b(l, lid0, t37, x0, x2);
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
						let t53 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
						let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t55 = [0u32; 8];
						let mut t56 = t52;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i1cba9b614f67d330(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
							t55[j] = t57;
						}
						t51 = core::mem::transmute::<[u32; 8], R<1>>(t55);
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
						let t63 = i8d241f19ec09f2d5(l, lid0, t62, x0, x2, &mut x3);
						let t64: R<1> = R([vbicq_u32(t62[0], t63[0])]);
						let mut t65: R<1> = t63;
						if any(&t64) {
							let t66: R<1>;
							let t67 = bits(&t64);
							if t67.count_ones() <= 2 {
								let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
								let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
								let mut t70 = [0u32; 8];
								let mut t71 = t67;
								while t71 != 0 {
									let j = t71.trailing_zeros() as usize;
									t71 &= t71 - 1;
									let t72: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t73 = i2efb769205b4f50e(l, lid0, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], t72);
									t70[j] = vgetq_lane_u32::<0>(t73[0]);
								}
								t66 = core::mem::transmute::<[u32; 8], R<1>>(t70);
							} else {
								let t74 = iota(0u32);
								let t75: R<1> = R([vmulq_u32(t74[0], vdupq_n_u32(24))]);
								let t76: R<1> = R([vmulhiq_u32(t74[0], vdupq_n_u32(24))]);
								let t77 = cat_w(lo(t75), lo(t76));
								let t78 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t77;
								let t79 = cat_w(lo(t78), hi(t78));
								t66 = ibd40ceb45cf87a75(l, lid0, t64, x0, x2, t79);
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

/// `enc_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i680f40e23bf96747(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, arg5: *const u8) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12, mut x15, mut x16, mut x17] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = icc6aaa53443cdadb(l, lid0, live, x0);
	let t0: u32;
	if ((x4) > (1u32)) {
		t0 = x4;
	} else {
		t0 = 1u32;
	}
	x5 = t0;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (2u32)) {
		x6 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
		let t1: u32;
		if ((x6) > (1u32)) {
			t1 = x6;
		} else {
			t1 = 1u32;
		}
		x7 = t1;
		x8 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 16u32, 4u32);
		x9 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 24u32.wrapping_mul(x5), 4u32);
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vceqq_u32(x8[0], t2[0])]);
		let t4: R<1> = R([vceqq_u32(x9[0], t2[0])]);
		let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], t2[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t7 = bits(&live);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t8[j], 16u32);
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x8, 16u32);
			}
			let t10 = bits(&live);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let mut t12 = t10;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t11[j], 24u32.wrapping_mul(x5));
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x9, 24u32.wrapping_mul(x5));
			}
			let t13 = Z1;
			let t14: R<1> = R([vaddq_u32(x8[0], t13[0])]);
			let t15 = splat(x4);
			let t16 = words1(t14);
			stj_u32(live, t15, |j| (x1 as *mut u8).add(t16[j] as usize * 1));
			let t17 = splat(4u32);
			let t18: R<1> = R([vaddq_u32(x8[0], t17[0])]);
			let t19 = splat(x2);
			let t20 = words1(t18);
			stj_u32(live, t19, |j| (x1 as *mut u8).add(t20[j] as usize * 1));
			x10 = 0u32;
			let mut t21 = live;
			loop {
				let t22 = splat(if x10 < x4 { u32::MAX } else { 0 });
				t21 = R([vandq_u32(t21[0], t22[0])]);
				if !any(&t21) { break; }
				let t23 = splat(x10.wrapping_mul(24u32));
				x11 = R([vaddq_u32(x9[0], t23[0])]);
				x12 = ifbf29e6a87ce9f48(l, lid0, t21, arg5, 1u32, 64u32.wrapping_mul(x7), 8u32);
				let t24: R<1> = R([vceqq_u32(x12[0], t2[0])]);
				let t25: R<1> = R([vandq_u32(t21[0], t24[0])]);
				{
					res = R([vbslq_u32(t25[0], t2[0], res[0])]);
					live = R([vbicq_u32(live[0], t25[0])]);
				}
				let t26: R<1> = R([vandq_u32(t21[0], live[0])]);
				if any(&t26) {
					let t27 = bits(&t26);
					if t27.count_ones() <= 2 {
						let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t29 = t27;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t28[j], 64u32.wrapping_mul(x7));
						}
					} else {
						i8f08f289654886fb(l, lid0, t26, x1, x12, 64u32.wrapping_mul(x7));
					}
					let t30: R<1> = R([vaddq_u32(x11[0], t13[0])]);
					let t31 = splat(x2);
					let t32 = words1(t30);
					stj_u32(t26, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
					let t33 = splat(8u32);
					let t34: R<1> = R([vaddq_u32(x11[0], t33[0])]);
					let t35 = splat(1u32);
					let t36 = words1(t34);
					stj_u32(t26, t35, |j| (x1 as *mut u8).add(t36[j] as usize * 1));
					let t37 = splat(16u32);
					let t38: R<1> = R([vaddq_u32(x11[0], t37[0])]);
					let t39 = bits(&t26);
					if t39.count_ones() <= 2 {
						let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
						let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t42 = t39;
						while t42 != 0 {
							let j = t42.trailing_zeros() as usize;
							t42 &= t42 - 1;
							i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t40[j], t41[j], x6, 8u32);
						}
					} else {
						let t43 = splat(x6);
						i2fda202160dbcb07(l, lid0, t26, x1, t38, x12, t43, 8u32);
					}
				}
				let t44: R<1> = R([vandq_u32(t21[0], live[0])]);
				let t45 = x10;
				x10 = x10.wrapping_add(1u32);
				t21 = R([vandq_u32(t21[0], live[0])]);
			}
			if any(&live) {
				let t46 = splat(8u32);
				let t47: R<1> = R([vaddq_u32(x8[0], t46[0])]);
				let t48 = bits(&live);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t49[j], t50[j], x4, 4u32);
					}
				} else {
					let t52 = splat(x4);
					i2fda202160dbcb07(l, lid0, live, x1, t47, x9, t52, 4u32);
				}
				res = R([vbslq_u32(live[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	if any(&live) {
		let t53 = i7e18a80d14e51ea7(l, lid0, live, x0);
		x13 = (t53.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
		let t54: u32;
		if ((x13) > (1u32)) {
			t54 = x13;
		} else {
			t54 = 1u32;
		}
		x14 = t54;
		x15 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 112u32, 8u32);
		x16 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 136u32.wrapping_mul(x5), 8u32);
		x17 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 200u32.wrapping_mul(x14), 8u32);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x15[0], t55[0])]);
		let t57: R<1> = R([vceqq_u32(x16[0], t55[0])]);
		let t58: R<1> = R([vorrq_u32(t56[0], t57[0])]);
		let t59: R<1> = R([vceqq_u32(x17[0], t55[0])]);
		let t60: R<1> = R([vorrq_u32(t58[0], t59[0])]);
		let t61: R<1> = R([vandq_u32(live[0], t60[0])]);
		{
			res = R([vbslq_u32(t61[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t61[0])]);
		}
		if any(&live) {
			let t62 = bits(&live);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t63[j], 112u32);
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x15, 112u32);
			}
			let t65 = bits(&live);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
				let mut t67 = t65;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t66[j], 136u32.wrapping_mul(x5));
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x16, 136u32.wrapping_mul(x5));
			}
			let t68 = bits(&live);
			if t68.count_ones() <= 2 {
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t69[j], 200u32.wrapping_mul(x14));
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x17, 200u32.wrapping_mul(x14));
			}
			let t71: u32;
			if ((x4) < (8u32)) {
				t71 = x4;
			} else {
				t71 = 8u32;
			}
			x18 = t71;
			let t72 = Z1;
			let t73: R<1> = R([vaddq_u32(x15[0], t72[0])]);
			let t74 = splat(x4);
			let t75 = words1(t73);
			stj_u32(live, t74, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
			let t76 = splat(4u32);
			let t77: R<1> = R([vaddq_u32(x15[0], t76[0])]);
			let t78 = splat(x2);
			let t79 = words1(t77);
			stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
			let t80 = splat(8u32);
			let t81: R<1> = R([vaddq_u32(x15[0], t80[0])]);
			let t82 = splat(x18);
			let t83 = words1(t81);
			stj_u32(live, t82, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
			x19 = 0u32;
			loop {
				if !(x19 < x18) { break; }
				let t84 = splat(((a0.wrapping_add((48u32.wrapping_add(x19) as u64) as usize) as *const u8).read_unaligned() as u16) as u32);
				let t85 = words1(x15);
				stj_u16(live, t84, |j| (x1.wrapping_add(16u64 as usize).wrapping_add((2u32.wrapping_mul(x19) as u64) as usize) as *mut u8).add(t85[j] as usize * 1));
				let t86 = x19;
				x19 = x19.wrapping_add(1u32);
			}
			x20 = 0u32;
			loop {
				if !(x20 < x13) { break; }
				let t87: R<1>;
				let t88 = bits(&live);
				if t88.count_ones() <= 2 {
					let mut t89 = [0u32; 8];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), a0, x20);
						t89[j] = t91;
					}
					t87 = core::mem::transmute::<[u32; 8], R<1>>(t89);
				} else {
					let t92 = i45ced1c6e7bab206(l, lid0, live, a0, x20);
					t87 = splat(t92);
				}
				let t93 = splat(x20.wrapping_mul(200u32));
				let t94: R<1> = R([vaddq_u32(x17[0], t93[0])]);
				let t95: R<1> = R([vaddq_u32(t94[0], t72[0])]);
				let t96 = words1(t95);
				stj_u32(live, t87, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
				let t97 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t98 = splat(12u32);
			let t99: R<1> = R([vaddq_u32(x15[0], t98[0])]);
			let t100 = splat(x13);
			let t101 = words1(t99);
			stj_u32(live, t100, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102 = splat(32u32);
			let t103: R<1> = R([vaddq_u32(x15[0], t102[0])]);
			let t104 = bits(&live);
			if t104.count_ones() <= 2 {
				let t105 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
				let t106 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
				let mut t107 = t104;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t105[j], t106[j], x4, 8u32);
				}
			} else {
				let t108 = splat(x4);
				i2fda202160dbcb07(l, lid0, live, x1, t103, x16, t108, 8u32);
			}
			let t109 = splat(40u32);
			let t110: R<1> = R([vaddq_u32(x15[0], t109[0])]);
			let t111 = bits(&live);
			if t111.count_ones() <= 2 {
				let t112 = core::mem::transmute::<R<1>, [u32; 8]>(t110);
				let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
				let mut t114 = t111;
				while t114 != 0 {
					let j = t114.trailing_zeros() as usize;
					t114 &= t114 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t112[j], t113[j], x13, 8u32);
				}
			} else {
				let t115 = splat(x13);
				i2fda202160dbcb07(l, lid0, live, x1, t110, x17, t115, 8u32);
			}
			res = R([vbslq_u32(live[0], x15[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_ranges_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68291fe86e2fd7c3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iff71cd70d00991e6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iff71cd70d00991e6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i684d0cbb6b58b1b1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x4 = Z1;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = idaf11e0ce7804221(l, lid0, live, x1, x2);
	let t0 = ic011848b981a63cb(l, lid0, live, x1, x2, 0u32);
	x5 = ia76361ed1946403f(l, lid0, live, x0b, x0i, x3, t0);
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
			let t14 = ia76361ed1946403f(l, lid0, t4, x0b, x0i, x3, t7);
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

/// `sk_page_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6872a027d986fbe8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i59dd0bb06de017a5(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `k0_total`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6874341529fc457a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68924594b9faf908(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9d7d5c5c7e3eed44(l, lid0, live, x0, x1, x2);
	let t1 = iccf92246b536d40a(l, lid0, live, x0, t0);
	res = i08122297cd4b3b1b(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `ch_list_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68a0a3359dc84a1c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	if ((x2) == (2u32)) {
		res = 3u32;
		return res;
	}
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(16u32)) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		t0 = 1u32;
	} else {
		t0 = 2u32;
	}
	res = t0;
	return res;
}

/// `wave_head_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68c5bfd9c0ca28a9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6916e5a333186ecc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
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
		let t11 = ie6dfbb56dc12d7be(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `consolidate_pscan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6926a5a0eb9ee8ec(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = ice8caa1ae42aa2e5(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	ic652fa61e81613c7(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	idec5723a36beba07(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i694ec8cf3bf1e1c4(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 200);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 200);
		let t11 = i35defc4da4cbaf50(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}


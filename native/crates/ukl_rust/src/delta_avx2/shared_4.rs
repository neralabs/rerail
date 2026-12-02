//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_digests_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21580a89c8378ba8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i44d0312f3f0ca9ca(l, lid0, live, t1, x6_36);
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

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2170a18efd808966(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
		let t7 = i03eb1163f8b9ee7c(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i80bbb10da8387740(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `consolidate_digests_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2176d599a3de3f8e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t19 = i69fdee24a7623b26(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t22 = i647152ebd7df0d75(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32);
	let t23 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t17, 208);
	let t24 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t25: R<1> = R([vmulq_u32(t23[0], t24[0])]);
	let t26 = if16c463968d46e80(l, lid0, splat(u32::MAX), t20, t21, t25);
	iaaa7b3149d3566a2(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `clif_bloom_may`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2254014b8aca3c04(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let [mut x3, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x25, mut x28, mut x29] = [Z1; 18];
	let [mut x4, mut x5, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	let t1 = splat64(0u64);
	x4 = t1;
	x5 = t1;
	x6 = t0;
	x3 = x1;
	x4 = x2;
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x7 = lda_u32(t5, live);
	x5 = cat_w(lo(x7), Z1);
	let t6 = eq64(x5, splat64(0u64));
	x8 = R([vshrq_n_u32::<31>(t6[0])]);
	let t7 = splat(0i32 as u32);
	let t8: R<1> = R([vcneq_u32(x8[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		x9 = 1u32;
		x10 = x9;
		let t10 = splat(x10);
		x6 = R([vbslq_u32(t9[0], t10[0], x6[0])]);
	}
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = shr64(x4, 32u64 as u32);
		x11 = R([t12[0]]);
		let t13: R<1> = R([x5[0]]);
		let t14 = splat(18446744073709551615u64 as u32);
		x12 = R([vaddq_u32(t13[0], t14[0])]);
		x13 = R([vandq_u32(x11[0], x12[0])]);
		let t15: R<1> = R([x3[0]]);
		let t16 = x0 + cat_w(t15, Z1);
		x14 = lda_u32(t16, t11);
		x15 = x14;
		x16 = R([vaddq_u32(x3[0], t0[0])]);
		let t17 = splat(18446744073709551608u64 as u32);
		x17 = R([vandq_u32(x16[0], t17[0])]);
		let t18 = splat(8u32);
		x18 = R([vmulq_u32(x15[0], t18[0])]);
		x19 = R([vaddq_u32(x17[0], x18[0])]);
		let t19: R<1>;
		if ((3u32) < (32u32)) {
			t19 = R([vshlq_u32(x13[0], vdupq_n_s32((3u32 & 31) as i32))]);
		} else {
			t19 = t0;
		}
		x20 = t19;
		x21 = R([vaddq_u32(x19[0], x20[0])]);
		let t20: R<1> = R([x21[0]]);
		let t21 = x0 + cat_w(t20, Z1);
		x22 = lda_u64(t21, t11);
		let t22: R<2>;
		let t23 = bits(&t11);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t26 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let mut t27 = [0u32; 16];
			let mut t28 = t23;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i1338ada4d665977c(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], (t26[8 + j] as u64) << 32 | t26[j] as u64);
				let t30: u64 = t29;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			t22 = i4a2018214846db0e(l, lid0, t11, x0, x3, x4);
		}
		x23 = t22;
		x24 = x22 & x23;
		let t31 = eq64(x24, x23);
		x25 = R([vshrq_n_u32::<31>(t31[0])]);
		x26 = 1u32;
		x27 = 0u32;
		let t32: R<1> = R([vcneq_u32(x25[0], t7[0])]);
		let mut t33 = Z1;
		let t34: R<1> = R([vandq_u32(t11[0], t32[0])]);
		let t35: R<1> = R([vbicq_u32(t11[0], t32[0])]);
		{
			let t36 = splat(x26);
			t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
		}
		{
			let t37 = splat(x27);
			t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
		}
		x28 = t33;
		x29 = x28;
		x6 = R([vbslq_u32(t11[0], x29[0], x6[0])]);
	}
	res = x6;
	return res;
}

/// `probe_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22b427194bd4a17d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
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
			let t6 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t5, 176);
			let t7 = splat(3u32);
			let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t9, 176);
			let t11 = Z1;
			let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t8[0], t12[0])]);
			t3 = R([vandq_u32(t3[0], t13[0])]);
			if !any(&t3) { break; }
			let mut t14 = Z1;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t15, 176);
			let t17 = splat(1u32);
			x1 = R([vsubq_u32(t16[0], t17[0])]);
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 176);
			x2 = R([vaddq_u32(t19[0], x1[0])]);
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 176);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t22, 176);
			let t24 = splat(4u32);
			let t25: R<1> = R([vmulq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([t25[0]]);
			let t27 = t23 + cat_w(t26, Z1);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words1(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t30[j] as usize * 176));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t31, 176);
			let t33: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(176))]);
			let t34: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(176))]);
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = i3c1383067ead5dc6(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
			let t41: R<1> = R([vandq_u32(t3[0], t40[0])]);
			if any(&t41) {
				t14 = R([vorrq_u32(t14[0], t41[0])]);
			}
			let t42: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t14[0])]);
			if any(&t42) {
				let t43 = ix_on(t42, t4);
				let t44 = ld_u64(x0b as *const u8, t43, 176);
				let t45 = ix_on(t42, t4);
				let t46 = ld_u32(x0b.wrapping_add(128u64 as usize) as *const u8, t45, 176);
				let t47 = ix_on(t42, t4);
				let t48 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t47, 176);
				let t49 = i790e54bafc5f1ea1(l, lid0, t42, t44, t46, t48, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t50: R<1> = R([vandq_u32(t42[0], t49[0])]);
				{
					res = R([vbslq_u32(t50[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t50[0])]);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t51) {
			let mut t52 = t51;
			loop {
				let t53 = iota(x0i);
				let t54 = ix_on(t52, t53);
				let t55 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t54, 176);
				let t56 = ix_on(t52, t53);
				let t57 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t56, 176);
				let t58: R<1> = R([vcltq_u32(t55[0], t57[0])]);
				t52 = R([vandq_u32(t52[0], t58[0])]);
				if !any(&t52) { break; }
				let mut t59 = Z1;
				let t60 = ix_on(t52, t53);
				let t61 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t60, 176);
				let t62 = splat(1u32);
				let t63: R<1> = R([vceqq_u32(t61[0], t62[0])]);
				let mut t64 = Z1;
				let t65: R<1> = R([vandq_u32(t52[0], t63[0])]);
				let t66: R<1> = R([vbicq_u32(t52[0], t63[0])]);
				if any(&t65) {
					let t67 = ix_on(t65, t53);
					let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 176);
					let t69 = ix_on(t65, t53);
					let t70 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t69, 176);
					let t71 = ix_on(t65, t53);
					let t72 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t71, 176);
					let t73: R<1>;
					let t74 = bits(&t65);
					if t74.count_ones() <= 2 {
						let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
						let t76 = core::mem::transmute::<R<1>, [u32; 8]>(t70);
						let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
						let mut t78 = [0u32; 8];
						let mut t79 = t74;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, 0u32, t76[j], t77[j]);
							t78[j] = t80;
						}
						t73 = core::mem::transmute::<[u32; 8], R<1>>(t78);
					} else {
						t73 = ibaa008ab1e0cd56f(l, lid0, t65, t68, 0u32, t70, t72);
					}
					t64 = R([vbslq_u32(t65[0], t73[0], t64[0])]);
				}
				if any(&t66) {
					let t81 = ix_on(t66, t53);
					let t82 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t81, 176);
					let t83 = splat(4u32);
					let t84: R<1> = R([vceqq_u32(t82[0], t83[0])]);
					let mut t85 = Z1;
					let t86: R<1> = R([vandq_u32(t66[0], t84[0])]);
					let t87: R<1> = R([vbicq_u32(t66[0], t84[0])]);
					if any(&t86) {
						let t88 = ix_on(t86, t53);
						let t89 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t88, 176);
						let t90: R<1>;
						let t91 = bits(&t86);
						if t91.count_ones() <= 2 {
							let t92 = core::mem::transmute::<R<1>, [u32; 8]>(t89);
							let mut t93 = [0u32; 8];
							let mut t94 = t91;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = idec0e5f6f4c83c20(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), t92[j]);
								t93[j] = t95;
							}
							t90 = core::mem::transmute::<[u32; 8], R<1>>(t93);
						} else {
							let t96: R<1> = R([vmulq_u32(t53[0], vdupq_n_u32(176))]);
							let t97: R<1> = R([vmulhiq_u32(t53[0], vdupq_n_u32(176))]);
							let t98 = cat_w(lo(t96), lo(t97));
							let t99 = splat64(x0b as usize as u64) + t98;
							let t100 = cat_w(lo(t99), hi(t99));
							t90 = i282a0d1ef8119bcb(l, lid0, t86, t100, t89);
						}
						t85 = R([vbslq_u32(t86[0], t90[0], t85[0])]);
					}
					if any(&t87) {
						let t101 = ix_on(t87, t53);
						let t102 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t101, 176);
						let t103 = splat(5u32);
						let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
						let mut t105 = Z1;
						let t106: R<1> = R([vandq_u32(t87[0], t104[0])]);
						let t107: R<1> = R([vbicq_u32(t87[0], t104[0])]);
						if any(&t106) {
							let t108 = ix_on(t106, t53);
							let t109 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t108, 176);
							let t110 = ix_on(t106, t53);
							let t111 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t110, 176);
							let t112 = ix_on(t106, t53);
							let t113 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t112, 176);
							let t114: R<1> = R([t113[0]]);
							let t115 = t111 + cat_w(t114, Z1);
							let t116 = ix_on(t106, t53);
							let t117 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t116, 176);
							let t118: R<2>;
							let t119 = bits(&t106);
							if t119.count_ones() <= 2 {
								let t120 = core::mem::transmute::<R<2>, [u32; 16]>(t115);
								let t121 = core::mem::transmute::<R<1>, [u32; 8]>(t117);
								let mut t122 = [0u32; 16];
								let mut t123 = t119;
								while t123 != 0 {
									let j = t123.trailing_zeros() as usize;
									t123 &= t123 - 1;
									let t124 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t120[8 + j] as u64) << 32 | t120[j] as u64) as u64 as usize as *const u8, t121[j]);
									let t125: u64 = t124 as u64;
									t122[j] = t125 as u32;
									t122[8 + j] = (t125 >> 32) as u32;
								}
								t118 = core::mem::transmute::<[u32; 16], R<2>>(t122);
							} else {
								t118 = ic403eb7148a3addd(l, lid0, t106, t115, t117);
							}
							let t126: R<1> = R([t118[0]]);
							let t127: R<1> = R([vaddq_u32(t109[0], t126[0])]);
							t105 = R([vbslq_u32(t106[0], t127[0], t105[0])]);
						}
						if any(&t107) {
							let t128 = ix_on(t107, t53);
							let t129 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t128, 176);
							t105 = R([vbslq_u32(t107[0], t129[0], t105[0])]);
						}
						t85 = R([vbslq_u32(t87[0], t105[0], t85[0])]);
					}
					t64 = R([vbslq_u32(t66[0], t85[0], t64[0])]);
				}
				x3 = t64;
				let t130 = ix_on(t52, t53);
				let t131 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t130, 176);
				let t132 = t131;
				let t133: R<1> = R([vaddq_u32(t131[0], t62[0])]);
				let t134 = words1(t53);
				stj_u32(t52, t133, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t134[j] as usize * 176));
				let t135 = ix_on(t52, t53);
				let t136 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t135, 176);
				let t137: R<1> = R([vcltq_u32(x3[0], t136[0])]);
				let t138 = ix_on(t52, t53);
				let t139 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t138, 176);
				let t140: R<1> = R([vcgeq_u32(x3[0], t139[0])]);
				let t141: R<1> = R([vorrq_u32(t137[0], t140[0])]);
				let t142: R<1> = R([vandq_u32(t52[0], t141[0])]);
				if any(&t142) {
					t59 = R([vorrq_u32(t59[0], t142[0])]);
				}
				let t143: R<1> = R([vbicq_u32(vandq_u32(t52[0], live[0]), t59[0])]);
				if any(&t143) {
					let t144 = ix_on(t143, t53);
					let t145 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t144, 176);
					let t146 = Z1;
					let t147: R<1> = R([vceqq_u32(t145[0], t146[0])]);
					let t148: R<1> = R([vandq_u32(t143[0], t147[0])]);
					let mut t149: R<1> = t147;
					if any(&t148) {
						let t150 = ix_on(t148, t53);
						let t151 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t150, 176);
						let t152: R<1> = R([vmulq_u32(t53[0], vdupq_n_u32(176))]);
						let t153: R<1> = R([vmulhiq_u32(t53[0], vdupq_n_u32(176))]);
						let t154 = cat_w(lo(t152), lo(t153));
						let t155 = splat64(x0b as usize as u64) + t154;
						let t156 = cat_w(lo(t155), hi(t155));
						let t157 = i3c1383067ead5dc6(l, lid0, t148, t156, x0b.wrapping_add(16u64 as usize), x0i, x3, t151);
						let t158 = splat(0i32 as u32);
						let t159: R<1> = R([vcneq_u32(t157[0], t158[0])]);
						t149 = R([vbslq_u32(t148[0], t159[0], t149[0])]);
					}
					let t160: R<1> = R([vandq_u32(t143[0], t149[0])]);
					if any(&t160) {
						let t161 = ix_on(t160, t53);
						let t162 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t161, 176);
						let t163 = words1(t53);
						stj_u32(t160, t162, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t163[j] as usize * 176));
						t59 = R([vorrq_u32(t59[0], t160[0])]);
					}
					let t164: R<1> = R([vbicq_u32(vandq_u32(t143[0], live[0]), t59[0])]);
					if any(&t164) {
						let t165 = ix_on(t164, t53);
						let t166 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t165, 176);
						let t167: R<1> = R([vmulq_u32(t53[0], vdupq_n_u32(176))]);
						let t168: R<1> = R([vmulhiq_u32(t53[0], vdupq_n_u32(176))]);
						let t169 = cat_w(lo(t167), lo(t168));
						let t170 = splat64(x0b as usize as u64) + t169;
						let t171 = cat_w(lo(t170), hi(t170));
						let t172 = i3c1383067ead5dc6(l, lid0, t164, t171, x0b.wrapping_add(16u64 as usize), x0i, x3, t166);
						let t173 = splat(0i32 as u32);
						let t174: R<1> = R([vcneq_u32(t172[0], t173[0])]);
						let t175: R<1> = R([vandq_u32(t164[0], t174[0])]);
						if any(&t175) {
							t59 = R([vorrq_u32(t59[0], t175[0])]);
						}
						let t176: R<1> = R([vbicq_u32(vandq_u32(t164[0], live[0]), t59[0])]);
						if any(&t176) {
							let t177 = ix_on(t176, t53);
							let t178 = ld_u64(x0b as *const u8, t177, 176);
							let t179 = ix_on(t176, t53);
							let t180 = ld_u32(x0b.wrapping_add(128u64 as usize) as *const u8, t179, 176);
							let t181 = ix_on(t176, t53);
							let t182 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t181, 176);
							let t183 = i790e54bafc5f1ea1(l, lid0, t176, t178, t180, t182, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t184: R<1> = R([vandq_u32(t176[0], t183[0])]);
							{
								res = R([vbslq_u32(t184[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t184[0])]);
							}
						}
					}
				}
				t52 = R([vandq_u32(t52[0], live[0])]);
			}
			let t185: R<1> = R([vbicq_u32(vandq_u32(t51[0], live[0]), t2[0])]);
			if any(&t185) {
				let t186 = iota(x0i);
				let t187 = ix_on(t185, t186);
				let t188 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t187, 176);
				let t189 = splat(4294967295u32);
				let t190: R<1> = R([vceqq_u32(t188[0], t189[0])]);
				let t191: R<1> = R([vandq_u32(t185[0], t190[0])]);
				{
					res = R([vbslq_u32(t191[0], t189[0], res[0])]);
					live = R([vbicq_u32(live[0], t191[0])]);
				}
				let t192: R<1> = R([vbicq_u32(vandq_u32(t185[0], live[0]), t2[0])]);
				if any(&t192) {
					let t193 = ix_on(t192, t186);
					let t194 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t193, 176);
					i367fad455f120d71(l, lid0, t192, x0b, x0i, t194);
				}
			}
		}
		let t195: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `phase_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23108b11cbec9798(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, arg5: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x3.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x10: [R<1>; 16] = [Z1; 16];
	let mut x12 = [0u8; 24];
	let mut x13 = [0u8; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x17_48: u32 = 0;
	let [mut x14, mut x15, mut x16] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	x6 = icc6aaa53443cdadb(l, lid0, live, x0);
	x7 = i31094903b6b44f74(l, lid0, live, x1);
	x8 = ibb398414e703c345(l, lid0, live, x1);
	x9 = x7.wrapping_sub(x8);
	x11 = 0u32;
	loop {
		if !(x11 < x6) { break; }
		let t0: u32;
		if (((((a0.wrapping_add((((32u32).wrapping_add(x11)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 65540u32;
		}
		let t1 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x10[t1] = R([vbslq_u32(live[0], t2[0], x10[t1][0])]);
		let t3 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	if any(&live) { core::ptr::write_bytes((x12.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x12.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(8u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(4u32);
	if any(&live) { core::ptr::write_bytes((x13.as_mut_ptr() as *const u8) as *mut u8, 0, 8); }
	((x13.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32);
	let t4 = (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32;
	x14 = i0109f31bcaeaaed1(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t4, x8);
	x15 = i3f2c94b75e068d8d(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 6u32, 0u32, x7);
	x16 = i3f2c94b75e068d8d(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 2u32, 0u32, x9);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vceqq_u32(x14[0], t5[0])]);
	let t7: R<1> = R([vceqq_u32(x15[0], t5[0])]);
	let t8: R<1> = R([vorrq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vceqq_u32(x16[0], t5[0])]);
	let t10: R<1> = R([vorrq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		if ((a1) != (4294967295u32)) {
			let t12 = iccf92246b536d40a(l, lid0, live, a2, a1);
			x17_48 = (t12.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			let t13 = i23fa898e87babca6(l, lid0, live, a2, a1);
			ic7a97ec65ebd02c0(l, lid0, live, x2, x14, a1, (t13.wrapping_add(336usize) as *const u64).read_unaligned() as u32, x17_48);
		}
		let t14 = i261e1876d75e3f4c(l, lid0, live, x0);
		let t15 = i398c60dd4b7562e7(l, lid0, live, x2, arg5, 1u32, x14, (t14.as_ptr() as *const u32).read_unaligned(), 1i32 != 0);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vbicq_u32(live[0], t16[0])]);
		let mut t18: R<1> = t16;
		if any(&t17) {
			let t19 = i398c60dd4b7562e7(l, lid0, t17, x2, arg5, 1u32, x15, 0u32, 0i32 != 0);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
		}
		let t21: R<1> = R([vbicq_u32(live[0], t18[0])]);
		let mut t22: R<1> = t18;
		if any(&t21) {
			let t23 = i398c60dd4b7562e7(l, lid0, t21, x2, arg5, 1u32, x16, 0u32, 0i32 != 0);
			let t24: R<1> = R([vmvnq_u32(t23[0])]);
			t22 = R([vbslq_u32(t21[0], t24[0], t22[0])]);
		}
		let t25: R<1> = R([vandq_u32(live[0], t22[0])]);
		{
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t26 = splat(x8);
			let t27 = ic121fe5739a21196(l, lid0, live, x2, arg5, 1u32, x14, t26);
			let t28: R<1> = R([vmvnq_u32(t27[0])]);
			let t29: R<1> = R([vbicq_u32(live[0], t28[0])]);
			let mut t30: R<1> = t28;
			if any(&t29) {
				let t31 = splat(x9);
				let t32 = ic121fe5739a21196(l, lid0, t29, x2, arg5, 1u32, x16, t31);
				let t33: R<1> = R([vmvnq_u32(t32[0])]);
				t30 = R([vbslq_u32(t29[0], t33[0], t30[0])]);
			}
			let t34: R<1> = R([vandq_u32(live[0], t30[0])]);
			{
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			if any(&live) {
				(x2.wrapping_add(320usize) as *mut u64).write_unaligned(240u64);
				(x2.wrapping_add(328usize) as *mut u32).write_unaligned(811155788u32);
				(x2.wrapping_add(332usize) as *mut u32).write_unaligned(1u32);
				let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
				let t36 = bits(&live);
				if t36 != 0 { let j = 31 - t36.leading_zeros() as usize; (x2.wrapping_add(336usize) as *mut u64).write_unaligned((t35[j] as usize).wrapping_mul(1) as u64); }
				let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let t38 = bits(&live);
				if t38 != 0 { let j = 31 - t38.leading_zeros() as usize; (x2.wrapping_add(344usize) as *mut u64).write_unaligned((t37[j] as usize).wrapping_mul(1) as u64); }
				let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
				let t40 = bits(&live);
				if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; (x2.wrapping_add(352usize) as *mut u64).write_unaligned((t39[j] as usize).wrapping_mul(1) as u64); }
				x18 = 360u32;
				loop {
					if !(x18 < 432u32) { break; }
					(x2.wrapping_add((x18 as u64) as usize) as *mut u32).write_unaligned(0u32);
					x18 = x18.wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					if !(x19 < 128u32) { break; }
					(x2.wrapping_add((432u32.wrapping_add(x19) as u64) as usize) as *mut u32).write_unaligned((a0.wrapping_add((x19 as u64) as usize) as *const u32).read_unaligned());
					x19 = x19.wrapping_add(4u32);
				}
				let t41 = ia847df80af381a4b(l, lid0, live, arg5, x4, a3 as u64);
			}
		}
	}
}

/// `clif_f16_column`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232915115eac4db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 40u32);
	let t1 = icf82ceb38bc2948b(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 4u32);
	x5 = i5a8e63d4f8652547(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = icf82ceb38bc2948b(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2359ab7ea0ed9f54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `clif_t_mask`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d466352d98c3fc(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `own_alive`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23de7ee9987d4a24(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t0, 80);
	let t2: R<1> = R([vceqzq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = ix_on(live, x0i);
		let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 80);
		x2 = R([vsubq_u32(x1[0], t6[0])]);
		let t7 = ix_on(live, x0i);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = i2af5ae17bf97d19d(l, lid0, live, t8, x2);
		}
		let t16: R<1> = R([vandq_u32(live[0], t9[0])]);
		let mut t17: R<1> = t9;
		if any(&t16) {
			let t18 = ix_on(t16, x0i);
			let t19 = ld_u64(x0b as *const u8, t18, 80);
			let t20: R<1>;
			let t21 = bits(&t16);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t24 = [0u32; 8];
				let mut t25 = t21;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
					t24[j] = t26 as u32;
				}
				t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				t20 = i04388703f7e34912(l, lid0, t16, t19, x2);
			}
			let t27 = splat(0i32 as u32);
			let t28: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t20[0]), vreinterpretq_s32_u32(t27[0]))]);
			t17 = R([vbslq_u32(t16[0], t28[0], t17[0])]);
		}
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23fa898e87babca6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i063dfadfd87d1465(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `gone_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i241eeaa54cd01232(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1>;
	if ((x5) != (0u32)) {
		t0 = i50de5d0d7ee74eaa(l, lid0, live, arg0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i95334b6877b7e78e(l, lid0, live, arg0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `consolidate_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25a3d0c1aed86bb5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i44d0312f3f0ca9ca(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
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
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i261e1876d75e3f4c(l, lid0, live, t15.as_ptr());
		let t31 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t32 = if0f919d1e21f7900(l, lid0, live, t29, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t30.as_ptr() as *const u32).read_unaligned().wrapping_mul(t31));
		i23108b11cbec9798(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t32.as_ptr(), 3u32, arg5);
		let t33 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t33) {
			let t34 = i0c7f7446332c4747(l, lid0, live, t15.as_ptr(), x17);
			i3a059b22ddc3505a(l, lid0, live, x17, t34.as_ptr(), arg5);
		}
		let t35 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t35) {
			let t36 = i0c7f7446332c4747(l, lid0, live, t15.as_ptr(), x17);
			i2e18f4159879ae7f(l, lid0, live, t15.as_ptr(), x17, t36.as_ptr(), arg5);
		}
	}
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25bbe468985b679f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
		let t7 = id61f7822ebc3ea94(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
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

/// `state_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26083160d78d8100(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = i16b54f199ba73658(l, lid0, live, arg0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		let t4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
		let t5 = (bits(&live).trailing_zeros() as usize).min(7);
		let t6 = core::mem::transmute::<R<1>, [u32; 8]>(t4);
		t0 = { let j = t5; t6[j] };
	}
	res = t0;
	return res;
}

/// `keys_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i261e1876d75e3f4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 208] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 208];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = icc6aaa53443cdadb(l, lid0, live, x0);
	x3 = (a0.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0i32 != 0;
	x5 = 0u32;
	't0: loop {
		if !(x5 < x3) { break; }
		't1: {
			let t2 = i369924d78e255c9f(l, lid0, live, a0, x5);
			if ((t2) != (8u32)) {
				break 't1;
			}
			let t3: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(48usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			x6 = i3b4fe6801cb6dab9(l, lid0, live, a0, x5, t3);
			x7 = x6 == x2;
			x8 = 0u32;
			loop {
				let mut t4: bool = x8 < x6;
				if t4 {
					t4 = x7;
				}
				if !t4 { break; }
				x7 = ((x1.as_mut_ptr() as *const u8).wrapping_add(48usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x8;
				let t5 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let mut t6: bool = x4;
			if !t6 {
				t6 = x7;
			}
			x4 = t6;
			((x1.as_mut_ptr() as *const u8).wrapping_add(28usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
			let t7 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
			((x1.as_mut_ptr() as *const u8).wrapping_add(8usize).wrapping_add((t7 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
		}
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let mut t9: bool = x2 <= 8u32;
	if t9 {
		t9 = !x4;
	}
	if t9 {
		x9 = 0u32;
		loop {
			if !(x9 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(48usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x9);
			let t10 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(28usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
		let t11 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(8usize).wrapping_add((t11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(4usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned());
	x10 = 0u32;
	't12: loop {
		if !(x10 < x3) { break; }
		't13: {
			x11 = i369924d78e255c9f(l, lid0, live, a0, x10);
			if ((((x11) & (1u32))) == (0u32)) {
				break 't13;
			}
			((x1.as_mut_ptr() as *const u8).wrapping_add(28usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x11);
			let t14: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(48usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			let t15 = i3b4fe6801cb6dab9(l, lid0, live, a0, x10, t14);
			((x1.as_mut_ptr() as *const u8).wrapping_add(8usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		}
		let t17 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a8d1968575724a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26f0af607a8baf17(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = ic99ca5c8e7f9f6c5(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26f619fec3d31f24(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 176);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = iab3529de2cea2456(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 176);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = iab3529de2cea2456(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i278d7c4ee0d6a800(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id22197b571ecb72b(l, lid0, live, x0, x1, x2);
	let t1 = i89cb8ce54b744ad9(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i279add497438af22(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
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
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i832571e07e236597(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t30 = splat(255u32);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
			let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t21[0], t33[0])]);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = R([vsubq_u32(x4[0], t36[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t40: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_sort_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i279fbc74529e0ff9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i44d0312f3f0ca9ca(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i2d7e8ab8eafcc743(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `sk_group_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2828c608832af2ba(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let mut x13 = Z2;
	let mut live = splat(u32::MAX);
	x9 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x3, x4);
	if ((x9) == (0u32)) {
		return;
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) != (3u64)) {
		if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
		} else {
			let t0 = iota(x6);
			let t1 = Z1;
			let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			if any(&t3) {
				i754a96f192ecbb70(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		return;
	}
	x10 = (x0 as *const u64).read_unaligned();
	let t4: u32;
	if ((x10) < (((x9) as u64))) {
		t4 = x10 as u32;
	} else {
		t4 = x9;
	}
	x11 = t4;
	x12 = x6;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7: R<1> = R([vcltq_u32(t5[0], t6[0])]);
		if !all(&t7) { break; }
		let t8 = splat64(x3 as usize as u64);
		let t9 = splat(x4);
		let t10 = splat(1u32);
		let t11 = i5d27fc58b0be2896(l, lid0, splat(u32::MAX), t8, t9, t5, t10);
		let t12: R<1> = R([t11[0]]);
		let t13 = splat64(x1 as usize as u64);
		let t14 = splat(x2);
		let t15 = splat(x5);
		let t16 = i494f77e0be79b5a1(l, lid0, splat(u32::MAX), t13, t14, t12, t15);
		x13 = i2359ab7ea0ed9f54(l, lid0, splat(u32::MAX), t16);
		let t17 = ie2ce9d5c0b08a4d6(l, lid0, splat(u32::MAX), x13);
		let t18 = i8fa391c66739d81b(l, lid0, splat(u32::MAX), x13);
		let t19: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t18[0])))]);
		i53125de833df590d(l, lid0, splat(u32::MAX), x0.wrapping_add(336usize), t17, t19);
		let t20 = i5aa00a19c3fbfef0(l, lid0, splat(u32::MAX), x13);
		let t21 = i29557fe04999b2a7(l, lid0, splat(u32::MAX), x13);
		let t22 = if322c36acae7367f(l, lid0, splat(u32::MAX), t20, t21);
		if95734dc60f87a8b(l, lid0, splat(u32::MAX), x0.wrapping_add(51536usize), t22);
		x12 = x12.wrapping_add(x7);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x12);
		let t25 = splat(x11);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27: R<2>;
		let t28 = bits(&t23);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 16];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i7a883994139c7412(l, lid0, splat(u32::MAX), x3, x4, x12.wrapping_add(j as u32), 1u32);
				t29[j] = vgetq_lane_u32::<0>(t31[0]);
				t29[8 + j] = vgetq_lane_u32::<0>(t31[1]);
			}
			t27 = core::mem::transmute::<[u32; 16], R<2>>(t29);
		} else {
			let t32 = splat64(x3 as usize as u64);
			let t33 = splat(x4);
			let t34 = splat(1u32);
			t27 = i5d27fc58b0be2896(l, lid0, t23, t32, t33, t24, t34);
		}
		let t35: R<1> = R([t27[0]]);
		let t36 = splat64(x1 as usize as u64);
		let t37 = splat(x2);
		let t38 = splat(x5);
		let t39 = i494f77e0be79b5a1(l, lid0, t23, t36, t37, t35, t38);
		let t40: R<2>;
		let t41 = bits(&t23);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let mut t43 = [0u32; 16];
			let mut t44 = t41;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i39a4a961c3a90a2e(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t40 = core::mem::transmute::<[u32; 16], R<2>>(t43);
		} else {
			t40 = i2359ab7ea0ed9f54(l, lid0, t23, t39);
		}
		x13 = t40;
		let t47: R<1>;
		let t48 = bits(&t23);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t50 = [0u32; 8];
			let mut t51 = t48;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i55fab4fe745dd830(l, lid0, splat(u32::MAX), (t49[8 + j] as u64) << 32 | t49[j] as u64);
				t50[j] = t52;
			}
			t47 = core::mem::transmute::<[u32; 8], R<1>>(t50);
		} else {
			t47 = ie2ce9d5c0b08a4d6(l, lid0, t23, x13);
		}
		let t53: R<1>;
		let t54 = bits(&t23);
		if t54.count_ones() <= 2 {
			let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t56 = [0u32; 8];
			let mut t57 = t54;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i9ef947b75eb11bf3(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64);
				t56[j] = t58 as u32;
			}
			t53 = core::mem::transmute::<[u32; 8], R<1>>(t56);
		} else {
			t53 = i8fa391c66739d81b(l, lid0, t23, x13);
		}
		let t59: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t53[0])))]);
		i53125de833df590d(l, lid0, t23, x0.wrapping_add(336usize), t47, t59);
		let t60: R<1>;
		let t61 = bits(&t23);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i3baf8410a39a5cfd(l, lid0, splat(u32::MAX), (t62[8 + j] as u64) << 32 | t62[j] as u64);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i5aa00a19c3fbfef0(l, lid0, t23, x13);
		}
		let t66: R<1>;
		let t67 = bits(&t23);
		if t67.count_ones() <= 2 {
			let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t69 = [0u32; 8];
			let mut t70 = t67;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i1b82f67f19904546(l, lid0, splat(u32::MAX), (t68[8 + j] as u64) << 32 | t68[j] as u64);
				t69[j] = t71;
			}
			t66 = core::mem::transmute::<[u32; 8], R<1>>(t69);
		} else {
			t66 = i29557fe04999b2a7(l, lid0, t23, x13);
		}
		let t72: R<1>;
		let t73 = bits(&t23);
		if t73.count_ones() <= 2 {
			let t74 = core::mem::transmute::<R<1>, [u32; 8]>(t60);
			let t75 = core::mem::transmute::<R<1>, [u32; 8]>(t66);
			let mut t76 = [0u32; 8];
			let mut t77 = t73;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = i02c133942fbd0384(l, lid0, splat(u32::MAX), t74[j], t75[j]);
				t76[j] = t78;
			}
			t72 = core::mem::transmute::<[u32; 8], R<1>>(t76);
		} else {
			t72 = if322c36acae7367f(l, lid0, t23, t60, t66);
		}
		if95734dc60f87a8b(l, lid0, t23, x0.wrapping_add(51536usize), t72);
		let t79: R<1> = R([vandq_u32(t23[0], live[0])]);
		x12 = x12.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t80 = iota(x6);
		let t81 = Z1;
		let t82: R<1> = R([vceqq_u32(t80[0], t81[0])]);
		let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
		{
			if any(&t83) { (x0 as *mut u64).write_unaligned(x10.wrapping_sub(x11 as u64)); }
		}
	}
	if ((x11) != (0u32)) {
		x14 = x6;
		loop {
			let t84 = iota(x14);
			let t85 = splat(256u32);
			let t86: R<1> = R([vcltq_u32(t84[0], t85[0])]);
			if !all(&t86) { break; }
			let t87 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let t88: R<1> = R(core::array::from_fn(|r| vldw_u8((t87 as *const u8).add(8 * r))));
			let t89 = splat(32u32);
			let t90: R<1> = R([vcleq_u32(t88[0], t89[0])]);
			if any(&t90) {
				let t91 = i4fcc8480e509d425(l, lid0, t90, x0, t84);
				let t92 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t90) {
					stjf_u8(t91, |j| (t92 as *mut u8).add(j));
				} else {
					stj_u8(t90, t91, |j| (t92 as *mut u8).add(j) as *mut u8);
				}
			}
			x14 = x14.wrapping_add(x7);
		}
		let mut t93 = live;
		loop {
			let t94 = iota(x14);
			let t95 = splat(256u32);
			let t96: R<1> = R([vcltq_u32(t94[0], t95[0])]);
			t93 = R([vandq_u32(t93[0], t96[0])]);
			if !any(&t93) { break; }
			let t97 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let mut t98: R<1>;
			if all(&t93) {
				t98 = R(core::array::from_fn(|r| vldw_u8((t97 as *const u8).add(8 * r))));
			} else {
				let t99 = ix_on(t93, t94);
				t98 = ld_u8(x0.wrapping_add(80usize) as *const u8, t99, 1);
			}
			let t100 = splat(32u32);
			let t101: R<1> = R([vcleq_u32(t98[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(t93[0], t101[0])]);
			if any(&t102) {
				let t103 = i4fcc8480e509d425(l, lid0, t102, x0, t94);
				let t104 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t102) {
					stjf_u8(t103, |j| (t104 as *mut u8).add(j));
				} else {
					stj_u8(t102, t103, |j| (t104 as *mut u8).add(j) as *mut u8);
				}
			}
			let t105: R<1> = R([vandq_u32(t93[0], live[0])]);
			x14 = x14.wrapping_add(x7);
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
}

/// `probe_id`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i282a0d1ef8119bcb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(160u64);
	let t3 = lda_u32(t2, live);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], x1[0])]);
	let t6: R<1> = R([vaddq_u32(t3[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t1 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `consolidate_rowsout_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28cb63aa24c27002(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib891379f530f6d09(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib891379f530f6d09(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_rho`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29557fe04999b2a7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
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
				let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				t7[8 + j] = (x1_j as u64 >> 32) as u32;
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

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i295c6991b10672d2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8febe6eb7063e3f2(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = i802454d4e888592b(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			let t22 = splat(5u32);
			t15 = i8662c43f4e55a1aa(l, lid0, live, t14, x3, t22);
		}
		let t23: R<1> = R([t15[0]]);
		x4 = R([vaddq_u32(t7[0], t23[0])]);
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[1]);
			}
			t26 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			let t33 = splat(3u32);
			t26 = i8662c43f4e55a1aa(l, lid0, live, t25, x3, t33);
		}
		x5 = R([t26[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t34 = live;
		loop {
			let t35: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t34 = R([vandq_u32(t34[0], t35[0])]);
			if !any(&t34) { break; }
			let t36: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t36[0], vdupq_n_s32(-1))]);
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			i7027bd2a5f43b330(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<2>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[1]);
				}
				t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
			} else {
				let t48 = splat(1u32);
				t41 = i8662c43f4e55a1aa(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<1> = R([t41[0]]);
			let t50: R<1> = R([vcltq_u32(t49[0], x2[0])]);
			let t51: R<1> = R([vandq_u32(t34[0], t50[0])]);
			{
				let t52 = splat(1u32);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				x6 = R([vbslq_u32(t51[0], t53[0], x6[0])]);
			}
			let t54: R<1> = R([vbicq_u32(t34[0], t50[0])]);
			{
				x7 = R([vbslq_u32(t54[0], x8[0], x7[0])]);
			}
		}
		let t55: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t56: R<1> = R([vcltq_u32(x6[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
		let mut t58: R<1> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
			let t61: R<2>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t60);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[1]);
				}
				t61 = core::mem::transmute::<[u32; 16], R<2>>(t65);
			} else {
				let t68 = splat(1u32);
				t61 = i8662c43f4e55a1aa(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<1> = R([t61[0]]);
			let t70: R<1> = R([vceqq_u32(t69[0], x2[0])]);
			t58 = R([vbslq_u32(t57[0], t70[0], t58[0])]);
		}
		res = R([vbslq_u32(live[0], t58[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i295c8e781125cffb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t1 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i778444d5ee18a4be(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t14 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words1(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words1(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let t19 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words1(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words1(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t24 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t25: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t26 = splat(1u32);
	let t27: R<1> = R([vaddq_u32(t25[0], t26[0])]);
	let t28: R<1> = R([vmulq_u32(t6[0], t27[0])]);
	let t29 = splat(t23.wrapping_add(32u32.wrapping_mul(t24)));
	let t30: R<1> = R([vaddq_u32(t29[0], t28[0])]);
	let t31 = ix_on(live, t30);
	res = ld_u32(x6 as *const u8, t31, 1);
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29748e4104ce3d49(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ibe217721c28e2e56(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ibe217721c28e2e56(l, lid0, t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29dfa8ef7b602867(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 8] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z1;
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z1;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a12c2a15bb67c8c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i31f86a95bfca2afe(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `delta_batch_in_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a21cc93444b1078(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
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
			x4 = (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
			if x4 {
				(arg2.wrapping_add((8u32.wrapping_add((x0.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
			} else {
				(arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
			}
			x5 = 0u32;
			loop {
				if !(x5 < (x0 as *const u32).read_unaligned()) { break; }
				x6 = arg1.wrapping_add((x5.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				if x4 {
					(x6.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x7 = 0u32;
				loop {
					if !(x7 < (x0.wrapping_add(4usize) as *const u32).read_unaligned()) { break; }
					x8 = (arg2.wrapping_add(((x0.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(x5.wrapping_mul((x0.wrapping_add(4usize) as *const u32).read_unaligned())).wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x8) != (4294967295u32)) {
						(x6.wrapping_add((60u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add((72u32.wrapping_add(x8) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t4 = x7;
					x7 = x7.wrapping_add(1u32);
				}
				let t5 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
	}
}

/// `consolidate_stats_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a9bfdcecfac48d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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

/// `runs_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2af5ae17bf97d19d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t1 = i115fef5e94801565(l, lid0, live, x0, x1);
	let t2: R<1> = R([vshlq_n_u32::<2>(t1[0])]);
	let t3: R<1> = R([vshrq_n_u32::<30>(t1[0])]);
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = i37864869d0862691(l, lid0, live, t5);
	let t7 = splat(1u32);
	let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
	res = R([vceqq_u32(t6[0], t8[0])]);
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b122b601e8332ed(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i97dca44da4d3ad58(l, lid0, live, x0, x1, x2);
	let t1 = i8606449c724b172b(l, lid0, live, x0, t0);
	res = if34b04c308e6ac62(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b2f8c7926160f8b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i65225fd7f82dc69b(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `rr_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b4047ba06eb7a6b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	ife3eae1a980f51a3(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(32usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `clif_f16_parent_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bd28cdfa0766460(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if ((x2) == (0u32)) {
		res = splat64(4294967295u64);
		return res;
	}
	x3 = x2.wrapping_sub(1u32);
	x4 = ib6bcd47123af6601(l, lid0, live, x0, x1, x3);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = eq64(cat_w(t1, Z1), splat64(0u64));
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat64(x3 as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = shr64(x4, 2u64 as u32);
		x5 = R([t5[0]]);
		let t6: R<1> = R([vsubq_u32(x5[0], t0[0])]);
		let t7 = splat(x2);
		let t8: R<1> = R([vcgeq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		{
			let t10 = splat64(4294967295u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t10[r], res[r])));
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		if any(&live) {
			let t11 = splat(x2);
			x6 = R([vsubq_u32(t11[0], x5[0])]);
			let t12 = splat(2u32);
			let t13: R<1> = R([vandq_u32(x4[0], t12[0])]);
			let t14 = ne64(cat_w(t13, Z1), splat64(0u64));
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16 = cat_w(lo(x6), Z1);
				res = R(core::array::from_fn(|r| vbslq_u32(t15[0], t16[r], res[r])));
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t17 = Z1;
				let t18: R<1> = R([vceqq_u32(x6[0], t17[0])]);
				let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
				{
					let t20 = splat64(4294967295u64);
					res = R(core::array::from_fn(|r| vbslq_u32(t19[0], t20[r], res[r])));
					live = R([vbicq_u32(live[0], t19[0])]);
				}
				if any(&live) {
					let t21: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t22 = splat(t21 as u32);
					let t23 = splat((t21 >> 32) as u32);
					let t24: R<1> = R([vorrq_u32(t22[0], x6[0])]);
					let t25 = cat_w(t24, lo(t23));
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `item_digest`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c00311ed7117c68(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = i019afd1e0e592dbf(l, lid0, t0, x0b, x0i, x1, t3);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(t4);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t7[8 + j] as u64) << 32 | t7[j] as u64, (t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12: u64 = t11;
				t9[j] = t12 as u32;
				t9[8 + j] = (t12 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			let t13 = splat64(0u64);
			t5 = i9746db4fcee249a6(l, lid0, t0, t13, 0u32, x2, t4);
		}
		x2 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t5[r], x2[r])));
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t15 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t16 = splat64(0u64);
	let t17 = splat64(24301u64);
	res = i9746db4fcee249a6(l, lid0, live, t16, 0u32, x2, t17);
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c0d5db9e29a7c28(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x3 = i6254dc6f3fd1a3f8(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x4 = i11147e2cfb25aaf0(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = ic446c714f591ebb4(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = i021962cfc8765814(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `merge_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c215dd97b3c847d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = icdf9c5d0fde291ee(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icdf9c5d0fde291ee(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_entry`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c591d154bbbacce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, a0, 112u32, 8u32);
	res = a0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(120u32) as u64) as usize);
	return res;
}

/// `kill_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c6b2c14cad040fb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(a1);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	x3 = ld_u32(a0 as *const u8, t4, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(t2[0], t5[0])]);
	let t7 = ix_on(live, t6);
	x4 = ld_u32(a0 as *const u8, t7, 1);
	let t8: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t12 = splat(a2);
		let t13: R<1> = R([vaddq_u32(t12[0], t11[0])]);
		let t14 = ix_on(live, t13);
		x5 = ld_u32(a0 as *const u8, t14, 1);
		let t15: R<1> = R([vmulq_u32(t0[0], x2[0])]);
		let t16: R<1> = R([vaddq_u32(t12[0], t15[0])]);
		let t17 = ix_on(live, t16);
		x6 = ld_u32(a0 as *const u8, t17, 1);
		let t18: R<1> = R([vcneq_u32(x5[0], x6[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			let t20: R<1> = R([vcltq_u32(x5[0], x6[0])]);
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t21: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			res = R([vbslq_u32(live[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `delta_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2caa2bd41f18fd1a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		x4 = i23fa898e87babca6(l, lid0, live, x0, x3);
		let t1 = i9d717b69ec7f538a(l, lid0, live, x4);
		if !(t1) {
			let t2 = if298084b9426c423(l, lid0, live, x4);
			res = x2.wrapping_add(t2);
			return res;
		}
		let t3 = idb16c44b2d552bb4(l, lid0, live, x4);
		x2 = x2.wrapping_add(t3);
		x3 = i62d8bbccd25488cd(l, lid0, live, x4);
	}
	res = x2;
	return res;
}

/// `delta_runs_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d39d3493fc836ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = i6d83eb77cf3ec40b(l, lid0, live, 1032u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0: u32;
		if (((((x0.wrapping_add((((376u32).wrapping_add(x4)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 4u32;
		}
		x3 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add((t0 as u64).wrapping_mul(x2)));
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t2 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x2)));
	x3 = i6d83eb77cf3ec40b(l, lid0, live, t2.wrapping_add(4u64.wrapping_mul(x2)));
	x5 = i146fdf561b41165f(l, lid0, live, x2);
	let t3 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
	x3 = i6d83eb77cf3ec40b(l, lid0, live, t3.wrapping_add(4u64.wrapping_mul(x5)));
	x6 = 0u32;
	loop {
		if !(x6 < x1) { break; }
		let t4 = i67207689baed5b99(l, lid0, live, x0, x6);
		if t4 {
			let t5 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
			x3 = i6d83eb77cf3ec40b(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2)));
		}
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d7e8ab8eafcc743(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i304254426bbbac6c(l, lid0, live, x0);
	if !(t0) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = 0u32;
		return res;
	}
	((x1 as *const *const u8).read_unaligned().wrapping_add(8usize) as *mut u32).write_unaligned(0u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 12u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 24u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 32u32);
	res = a0;
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d871b9aa84ff718(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = ix_on(t0, x1i);
		let t2 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 80);
		let t3 = splat(x4);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5 = splat(x4);
		let t6 = i4563f7e343a9eed2(l, lid0, t0, x1b, x1i, x2, t5);
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t9[8 + j] as u64) << 32 | t9[j] as u64, (t10[8 + j] as u64) << 32 | t10[j] as u64);
				let t14: u64 = t13;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			let t15 = splat64(0u64);
			t7 = i9746db4fcee249a6(l, lid0, t0, t15, 0u32, x3, t6);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x3[r])));
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t18 = splat64(0u64);
	let t19 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t18, 0u32, x3, t19);
	x5 = i7c3f3de696de4968(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t20: R<1> = R([x3[0]]);
	let t21 = splat(x6);
	x7 = R([vandq_u32(t20[0], t21[0])]);
	let mut t22 = live;
	loop {
		let t23 = splat(if true { u32::MAX } else { 0 });
		t22 = R([vandq_u32(t22[0], t23[0])]);
		if !any(&t22) { break; }
		let t24: R<1>;
		let t25 = bits(&t22);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t26[j] as usize).wrapping_mul(4)));
				t27[j] = t29;
			}
			t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
		} else {
			let t30: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
			let t31: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
			let t32 = cat_w(t30, t31);
			let t33 = splat64(x5 as usize as u64) + t32;
			let t34 = cat_w(lo(t33), hi(t33));
			t24 = i37864869d0862691(l, lid0, t22, t34);
		}
		x8 = t24;
		let t35 = Z1;
		let t36: R<1> = R([vceqq_u32(x8[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(t22[0], t36[0])]);
		{
			let t38 = splat(0i32 as u32);
			res = R([vbslq_u32(t37[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t37[0])]);
		}
		let t39: R<1> = R([vandq_u32(t22[0], live[0])]);
		if any(&t39) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t40 = t39;
			loop {
				let t41 = ix_on(t40, x1i);
				let t42 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t41, 80);
				let t43 = splat(x10);
				let t44: R<1> = R([vcltq_u32(t43[0], t42[0])]);
				let t45: R<1> = R([vandq_u32(t44[0], x9[0])]);
				t40 = R([vandq_u32(t40[0], t45[0])]);
				if !any(&t40) { break; }
				let t46 = splat(1u32);
				let t47: R<1> = R([vsubq_u32(x8[0], t46[0])]);
				let t48: R<2>;
				let t49 = bits(&t40);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
					let mut t51 = [0u32; 16];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a0, t50[j], x10);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					let t55 = splat64(a0 as usize as u64);
					let t56 = splat(x10);
					t48 = ida10d64194e4ab8c(l, lid0, t40, t55, t47, t56);
				}
				let t57 = splat(x10);
				let t58 = i4563f7e343a9eed2(l, lid0, t40, x1b, x1i, x2, t57);
				let t59 = eq64(t48, t58);
				x9 = R([vbslq_u32(t40[0], t59[0], x9[0])]);
				let t60: R<1> = R([vandq_u32(t40[0], live[0])]);
				let t61 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t62: R<1> = R([vandq_u32(t39[0], x9[0])]);
			if any(&t62) {
				let t63: R<1>;
				let t64 = bits(&t62);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t66 = [0u32; 8];
					let mut t67 = t64;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), a0, t65[j]);
						t66[j] = t68 as u32;
					}
					t63 = core::mem::transmute::<[u32; 8], R<1>>(t66);
				} else {
					let t69 = splat64(a0 as usize as u64);
					t63 = icf1759c879d72208(l, lid0, t62, t69, x7);
				}
				res = R([vbslq_u32(t62[0], t63[0], res[0])]);
				live = R([vbicq_u32(live[0], t62[0])]);
			}
		}
		let t70: R<1> = R([vandq_u32(t22[0], live[0])]);
		let t71 = splat(1u32);
		let t72: R<1> = R([vaddq_u32(x7[0], t71[0])]);
		let t73 = splat(x6);
		x7 = R([vandq_u32(t72[0], t73[0])]);
		t22 = R([vandq_u32(t22[0], live[0])]);
	}
	res
}


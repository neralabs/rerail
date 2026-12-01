//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_docs_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fe9b4b1f4ddca39(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	let t15 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
	let t16 = i13d2d51d43a9d28e(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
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
		let mut t23 = [0u32; 32];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[16 + j] = (t26 >> 32) as u32;
		}
		t21 = core::mem::transmute::<[u32; 32], R<2>>(t23);
		let t27 = i53284a6378676c6b(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t28: R<1>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 16];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i45693f05a5128d5e(l, lid0, x17);
				t30[j] = t32;
			}
			t28 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			let t33 = splat(3u32);
			let t34: R<1> = R([vsubq_u32(t28[0], t33[0])]);
			let t35 = splat(x20);
			let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
			let t37 = ie607bbebe758a2a0(l, lid0, t20, x17, t36);
			let t38: R<2>;
			let t39 = bits(&t20);
			let mut t40 = [0u32; 32];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t43 = i1378fcde29c86fc6(l, lid0, splat(u32::MAX), t42);
				t40[j] = vgetq_lane_u32::<0>(t43[0]);
				t40[16 + j] = vgetq_lane_u32::<0>(t43[1]);
			}
			t38 = core::mem::transmute::<[u32; 32], R<2>>(t40);
			let t44: R<1>;
			let t45 = bits(&t20);
			let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t38);
			let mut t47 = [0u32; 16];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t50: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = ia9179030867096ce(l, lid0, splat(u32::MAX), t49, t50, (t46[16 + j] as u64) << 32 | t46[j] as u64);
				t47[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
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
			    (x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t54)[j]);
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
		let t63 = i32c61d6882d806bd(l, lid0, splat(u32::MAX), t59.as_ptr(), x26);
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
			let mut t73 = [0u32; 16];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i98c9588ea69161fb(l, lid0, t59.as_ptr(), x26.wrapping_add(j as u32));
				t73[j] = vgetq_lane_u32::<0>(t75[0]);
			}
			t71 = core::mem::transmute::<[u32; 16], R<1>>(t73);
		} else {
			t71 = i32c61d6882d806bd(l, lid0, t67, t59.as_ptr(), x26);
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
	let t82 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t82);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t83: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
		{
			let t85 = bits(&t84);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x24)[j]);
			}
		}
	}
}

/// `src_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ff05db69668b24a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = idf35a639aa998bbc(l, lid0, live, x0, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x3[0]), vreinterpretq_s32_u32(t0[0]))]);
	let t2: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t3: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	res = R([vorrq_u32(t1[0], t4[0])]);
	return res;
}

/// `sk_remove_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i605ae546be2ca756(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut live = k;
	x8 = x6;
	loop {
		if !(x8 < x7) { break; }
		let t0 = i7e5ffe48d8d65498(l, lid0, live, x3, x4, x8, 1u32);
		let t1: R<1> = R([t0[0]]);
		let t2 = splat(x2);
		let t3 = splat(x5);
		let t4 = iea07281bbdc2c071(l, lid0, live, x1, t2, t1, t3);
		i9363c03d1e9f576e(l, lid0, live, x0, t4, 1u64);
		let t5 = x8;
		x8 = x8.wrapping_add(1u32);
	}
}

/// `ukl_sg_sum`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i608adf9e99f7af9a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i194c34ea0abe1df0(l, lid0, live, x0);
	return res;
}

/// `merge_ranges_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i609b13877eb2169a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6e88d94267f0bcec(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6e88d94267f0bcec(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `atom_mix`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i611fd4470fc4c518(l: &Launch, lid0: u32, k: R<1>, mut x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 ^ x1;
	x0 = t0 * splat64(11400714819323198485u64);
	let t1 = shr64(x0, 29u64 as u32);
	res = x0 ^ t1;
	return res;
}

/// `ukl_clz64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61797481f6227663(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = R([vbslq_u32(vceqzq_u32(x0[1]), vaddq_u32(vclzq_u32(x0[0]), vdupq_n_u32(32)), vclzq_u32(x0[1]))]);
	return res;
}

/// `ukl_stc_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61a0e71d612ff442(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, mut x2: u64, x3: u32) {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x5 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x6 = iff8cac079a8055fb(l, lid0, live, x3);
	x2 = x2 & x6;
	(x4 as *mut u64).write_unaligned(((x4 as *const u64).read_unaligned() & (!x6.wrapping_shl((x5 as u64) as u32))) | x2.wrapping_shl((x5 as u64) as u32));
	let mut t0: bool = x5 != 0u32;
	if t0 {
		t0 = x5.wrapping_add(x3) > 64u32;
	}
	if t0 {
		x7 = 64u32.wrapping_sub(x5);
		(x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u64).write_unaligned(((x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned() & (!x6.wrapping_shr((x7 as u64) as u32))) | x2.wrapping_shr((x7 as u64) as u32));
	}
}

/// `phase_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61c5e7f214b1c2e9(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z1; 11];
	let mut live = splat(u32::MAX);
	x7 = splat(((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
	x8 = splat(((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(32usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t0 = iota(x4.wrapping_add(x9));
		let t1 = splat(64u32);
		let t2: R<1> = R([vcltq_u32(t0[0], t1[0])]);
		let t3 = iota(x10);
		let t4 = splat(a0);
		let t5: R<1> = R([vcltq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t2[0], t5[0])]);
		let mut t7 = Z1;
		let t8: R<1> = R([vmvnq_u32(t6[0])]);
		if any(&t6) {
			let t9: R<1>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t6) {
				let t10 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned()) as usize) * 1);
				t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(16 * r))));
			} else {
				let mut t11 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t6) {
					let t12 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned()) as usize) * 1);
					let t13 = (4u32 as usize) * 1;
					t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
				} else {
					let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t15 = ix_on(t6, t14);
					t11 = ld_u32((x1 as *const *const u8).read_unaligned() as *const u8, t15, 1);
				}
				t9 = t11;
			}
			t7 = R([vbslq_u32(t6[0], t9[0], t7[0])]);
		}
		{
			let t16 = splat(0i32 as u32);
			t7 = R([vbslq_u32(t8[0], t16[0], t7[0])]);
		}
		x11 = t7;
		let t17 = splat(0i32 as u32);
		let t18: R<1> = R([vcneq_u32(x11[0], t17[0])]);
		let mut t19 = Z1;
		let t20: R<1> = R([vmvnq_u32(t18[0])]);
		{
			let t21 = splat(1u32);
			t19 = R([vbslq_u32(t18[0], t21[0], t19[0])]);
		}
		{
			let t22 = Z1;
			t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
		}
		let t23 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t19, x4, x5, arg8);
		let t24 = iota(0u32);
		x12_0 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 8);
		x12_4 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(4) as *const u8, t24, 8);
		let t25: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t17[0]))]);
		let mut t26 = Z1;
		let t27: R<1> = R([vmvnq_u32(t25[0])]);
		{
			let t28 = splat(1u32);
			t26 = R([vbslq_u32(t25[0], t28[0], t26[0])]);
		}
		{
			let t29 = Z1;
			t26 = R([vbslq_u32(t27[0], t29[0], t26[0])]);
		}
		let t30 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t26, x4, x5, arg8);
		x13_0 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t24, 8);
		x13_4 = ld_u32((t30.as_ptr() as *const u8).wrapping_add(4) as *const u8, t24, 8);
		let t31: R<1> = R([vcneq_u32(x11[0], t17[0])]);
		if any(&t31) {
			x14 = R([vaddq_u32(x7[0], x12_0[0])]);
			x15 = R([vaddq_u32(x8[0], x13_0[0])]);
			let t32: R<1>;
			let t33 = bits(&t31);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 16];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), (x1 as *const *const u8).read_unaligned(), 12u32, (x1.wrapping_add(16usize) as *const u32).read_unaligned(), (x1.wrapping_add(20usize) as *const u32).read_unaligned());
					t34[j] = t36;
				}
				t32 = core::mem::transmute::<[u32; 16], R<1>>(t34);
			} else {
				let t37 = ied48224a11c59d7f(l, lid0, t31, (x1 as *const *const u8).read_unaligned(), 12u32, (x1.wrapping_add(16usize) as *const u32).read_unaligned(), (x1.wrapping_add(20usize) as *const u32).read_unaligned());
				t32 = splat(t37);
			}
			let t38: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t39: R<1> = R([vaddq_u32(t32[0], t38[0])]);
			let t40 = ix_on(t31, t39);
			x16 = ld_u32((x1 as *const *const u8).read_unaligned() as *const u8, t40, 1);
			let t41 = splat(4u32);
			let t42: R<1> = R([vmulq_u32(t41[0], x14[0])]);
			let t43 = splat((x1.wrapping_add(36usize) as *const u32).read_unaligned());
			let t44: R<1> = R([vaddq_u32(t43[0], t42[0])]);
			let t45 = words1(t44);
			stj_u32(t31, x16, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t45[j] as usize * 1));
			let t46: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t17[0]))]);
			let mut t47 = Z1;
			let t48: R<1> = R([vandq_u32(t31[0], t46[0])]);
			let t49: R<1> = R([vbicq_u32(t31[0], t46[0])]);
			{
				let t50 = splat(1u32);
				t47 = R([vbslq_u32(t48[0], t50[0], t47[0])]);
			}
			{
				let t51 = splat(4294967295u32);
				t47 = R([vbslq_u32(t49[0], t51[0], t47[0])]);
			}
			let t52: R<1> = R([vmulq_u32(t41[0], x14[0])]);
			let t53 = splat((x1.wrapping_add(40usize) as *const u32).read_unaligned());
			let t54: R<1> = R([vaddq_u32(t53[0], t52[0])]);
			let t55 = words1(t54);
			stj_u32(t31, t47, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t55[j] as usize * 1));
			let t56: R<1> = R([vmulq_u32(t41[0], x14[0])]);
			let t57 = splat((x1.wrapping_add(48usize) as *const u32).read_unaligned());
			let t58: R<1> = R([vaddq_u32(t57[0], t56[0])]);
			let t59 = words1(t58);
			stj_u32(t31, x15, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t59[j] as usize * 1));
			let t60: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t17[0]))]);
			let t61: R<1> = R([vandq_u32(t31[0], t60[0])]);
			if any(&t61) {
				x17 = 0u32;
				let t62: R<1>;
				let t63 = bits(&t61);
				if t63.count_ones() <= 2 {
					let mut t64 = [0u32; 16];
					let mut t65 = t63;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), x0);
						t64[j] = t66;
					}
					t62 = core::mem::transmute::<[u32; 16], R<1>>(t64);
				} else {
					let t67 = icc6aaa53443cdadb(l, lid0, t61, x0);
					t62 = splat(t67);
				}
				x18 = t62;
				let mut t68 = t61;
				loop {
					let t69 = splat(x17);
					let t70: R<1> = R([vcltq_u32(t69[0], x18[0])]);
					t68 = R([vandq_u32(t68[0], t70[0])]);
					if !any(&t68) { break; }
					let t71: R<1>;
					let t72 = bits(&t68);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x2);
							t73[j] = t75;
						}
						t71 = core::mem::transmute::<[u32; 16], R<1>>(t73);
					} else {
						let t76 = i5d1e6755a9f85b05(l, lid0, t68, x2);
						t71 = splat(t76);
					}
					let t77 = splat(x17);
					let t78 = i25d7165b24116ec0(l, lid0, t68, x0, x16, t77);
					i86775277cdb3258d(l, lid0, t68, x2, t71, x15, x17, t78);
					let t79: R<1> = R([vandq_u32(t68[0], live[0])]);
					let t80 = x17;
					x17 = x17.wrapping_add(1u32);
				}
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x8 = R([vaddq_u32(x8[0], x13_4[0])]);
		x9 = x9.wrapping_add(x5);
	}
}

/// `row_blob`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61e65e2647b7b924(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<1>, x4: u32, x5: &mut [R<1>; 3]) -> R<1> {
	let mut x6: [R<2>; 4] = [Z2; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = ida10d64194e4ab8c(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t2[r], x6[t3][r])));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = i21e593c87cec7cb6(l, lid0, live, arg0, x1, &mut x6, &mut (*x5));
	return res;
}

/// `cache_order`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62312bc9f1c3a77f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
    let a0: u32 = (x2.wrapping_add(80usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = i5616f881f1d09f69(l, lid0, live, x0, x1, a0, x2.wrapping_add(64usize));
	return res;
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6254dc6f3fd1a3f8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `kill_place_pass`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i629872b4d62a17a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: R<1>, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ied48224a11c59d7f(l, lid0, live, x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(16 * r))));
	} else {
		let mut t2 = Z1;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = ibc93ff3dbf6029b7(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10 = splat(x9);
	let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
	let t12 = words1(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `k0_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62bb23e3987d8d8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<1>, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = ifaeaa7447b81b56f(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t12[0], x3[0])]);
		let t14 = splat(x4);
		let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t6[0], t17[0])]);
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = R([vbslq_u32(t4[0], t20[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `phase_ixoffs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63053bb417b59ad9(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0.wrapping_add(1u32)).unwrap_or(0);
	x6 = x4.checked_rem(a0.wrapping_add(1u32)).unwrap_or(0);
	x7 = ib3d2cb72f158fd81(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = icee69bb5ece9cecd(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = 0u32;
	x9 = a1;
	loop {
		if !(x8 < x9) { break; }
		x10 = x8.wrapping_add(x9).checked_div(2u32).unwrap_or(0);
		x11 = (a2.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a1).wrapping_add(x10))) as u64) as usize) as *const u32).read_unaligned();
		if (((((((a2.wrapping_add((((a3).wrapping_add((8u32).wrapping_mul(x11))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & ((a0).wrapping_sub(1u32)))) < (x6)) {
			x8 = x10.wrapping_add(1u32);
		} else {
			x9 = x10;
		}
	}
	let t1 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(x8);
}

/// `consolidate_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6349ae63f763a7fc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4ef947367058606b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4ef947367058606b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6399917cc34b4fba(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `delta_set_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64171258a33c2bed(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(16u32).wrapping_sub(1u32).checked_div(16u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `shape_ix_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64282fb6100fe95e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	x4 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = 0u32;
	loop {
		if !(x5 < x4) { break; }
		let t0 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t1 = splat((x0.wrapping_add((x3.wrapping_add(8u32).wrapping_add(x5) as u64) as usize) as *const u8).read_unaligned() as u32);
		sta_u32(t0, live, t1);
		let t2 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64b748e93d5fad5a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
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
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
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
		let t16 = i44ecaa5fe41c6be1(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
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

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64bf1fe93f800c77(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = splat64(a0 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t0, x1, x2);
		return res;
	}
	let t1 = ib98df97df27cd231(l, lid0, live, x0, x1, &mut x3, &mut x4);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t3) {
		let t5 = splat(a2);
		let t6 = id5c88962223f47aa(l, lid0, t3, a1, t5, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t6[r], t2[r])));
	}
	if any(&t4) {
		let t7 = ifd24ea2eb0664e13(l, lid0, t4, t1.as_ptr() as *const u8, 0u32, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64c15a4f7fd4d551(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i89862a7674892ff4(l, lid0, live, x0, x1, 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e0c9f3bfe358cb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t6[0], live[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		x3 = R([vaddq_u32(x2[0], t8[0])]);
		x4 = x3;
		loop {
			let t9: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t10 = ix_on(live, x4);
			let t11 = ld_u8(a1 as *const u8, t10, 1);
			let t12 = splat(125i32 as u32);
			let t13: R<1> = R([vcneq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
			if !any(&t15) { break; }
			let t16: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			let t17 = x4;
			x4 = t16;
		}
		let t18: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t19 = Z1;
		let t20: R<1> = R([vandq_u32(live[0], t18[0])]);
		let t21: R<1> = R([vbicq_u32(live[0], t18[0])]);
		{
			let t22: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
		}
		{
			t19 = R([vbslq_u32(t21[0], x4[0], t19[0])]);
		}
		x5 = t19;
	} else {
		x3 = x2;
		let t23 = splat64(a1 as usize as u64);
		let t24 = ia20f4848a2810d42(l, lid0, live, t23, x2, t0, 4u32);
		x5 = t24;
		x4 = t24;
		let t25 = splat(4294967295u32);
		let t26: R<1> = R([vceqq_u32(x4[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t26[0], live[0])]);
		if any(&t27) {
			res = t25;
			return res;
		}
	}
	let t28 = splat64(a1 as usize as u64);
	x6 = if26bc68000b767d6(l, lid0, live, t28, x3, x4);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t29 = splat(4294967295u32);
	let t30: R<1> = R([vceqq_u32(x6[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(t30[0], live[0])]);
	if any(&t31) {
		res = t29;
		return res;
	}
	let t32 = splat(55296u32);
	let t33: R<1> = R([vcgeq_u32(x6[0], t32[0])]);
	let t34 = splat(56320u32);
	let t35: R<1> = R([vcltq_u32(x6[0], t34[0])]);
	let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
	let t37 = splat(1u32);
	let t38: R<1> = R([vaddq_u32(x5[0], t37[0])]);
	let t39: R<1> = R([vcltq_u32(t38[0], t0[0])]);
	let t40: R<1> = R([vandq_u32(t36[0], t39[0])]);
	let t41 = ix_on(live, x5);
	let t42 = ld_u8(a1 as *const u8, t41, 1);
	let t43 = splat(92i32 as u32);
	let t44: R<1> = R([vceqq_u32(t42[0], t43[0])]);
	let t45: R<1> = R([vandq_u32(t40[0], t44[0])]);
	let t46: R<1> = R([vaddq_u32(x5[0], t37[0])]);
	let t47 = ix_on(live, t46);
	let t48 = ld_u8(a1 as *const u8, t47, 1);
	let t49 = splat(117i32 as u32);
	let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([vandq_u32(t45[0], t50[0])]);
	let t52: R<1> = R([vandq_u32(t51[0], live[0])]);
	if any(&t52) {
		let t53 = splat(2u32);
		let t54: R<1> = R([vaddq_u32(x5[0], t53[0])]);
		x7 = ia20f4848a2810d42(l, lid0, live, t28, t54, t0, 4u32);
		let t55: R<1> = R([vceqq_u32(x7[0], t29[0])]);
		let mut t56 = Z1;
		let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
		let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
		{
			t56 = R([vbslq_u32(t57[0], t29[0], t56[0])]);
		}
		if any(&t58) {
			let t59: R<1> = R([vaddq_u32(x5[0], t53[0])]);
			let t60: R<1>;
			let t61 = bits(&t58);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t62[j], t63[j]);
					t64[j] = t66;
				}
				t60 = core::mem::transmute::<[u32; 16], R<1>>(t64);
			} else {
				t60 = if26bc68000b767d6(l, lid0, t58, t28, t59, x7);
			}
			t56 = R([vbslq_u32(t58[0], t60[0], t56[0])]);
		}
		x8 = t56;
		let t67: R<1> = R([vcgeq_u32(x8[0], t34[0])]);
		let t68 = splat(57344u32);
		let t69: R<1> = R([vcltq_u32(x8[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
		let t71: R<1> = R([vandq_u32(t70[0], live[0])]);
		if any(&t71) {
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t72: R<1> = R([vsubq_u32(x6[0], t32[0])]);
			let t73: R<1> = R([vshlq_u32(t72[0], vdupq_n_s32((10u32 & 31) as i32))]);
			let t74 = splat(65536u32);
			let t75: R<1> = R([vaddq_u32(t74[0], t73[0])]);
			let t76: R<1> = R([vsubq_u32(x8[0], t34[0])]);
			res = R([vaddq_u32(t75[0], t76[0])]);
			return res;
		}
	}
	let t77 = i917c19a67cad7346(l, lid0, live, x6);
	let mut t78 = Z1;
	let t79: R<1> = R([vandq_u32(live[0], t77[0])]);
	let t80: R<1> = R([vbicq_u32(live[0], t77[0])]);
	{
		t78 = R([vbslq_u32(t79[0], x6[0], t78[0])]);
	}
	{
		t78 = R([vbslq_u32(t80[0], t29[0], t78[0])]);
	}
	res = t78;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64eda2be7e4e2e2d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia2a383a3478511a8(l, lid0, live, x0, x1);
	}
}

/// `square_map_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652e121468f0c021(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z2;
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
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<2>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			t12 = R([t13.0, t13.1]);
		} else {
			let t14 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t14, 8);
		}
		x14 = t12;
		let t15 = x14 * x14;
		let t16 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t16 as *mut u32).add(0), Reg2(t15[0], t15[1]));
		} else {
			stj_u64(live, t15, |j| (t16 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `house_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65ff3ed455fbe9ae(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(16usize), 16u32);
		if ((((((arg2.wrapping_add(144usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(344usize) as *mut u32).write_unaligned(7u32);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(348usize) as *mut u32).write_unaligned(4294967295u32);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(376usize) as *mut u32).write_unaligned(16843009u32);
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(380usize) as *mut u32).write_unaligned(65792u32);
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(396usize) as *mut u32).write_unaligned(394500u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t34 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t40 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t44 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t45 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i166f9d11f642cd44(l, lid0, live, t44, (t45.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ukl_sg_shuffle_xor_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i662b0223043f9759(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ic75f83983a7ac625(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ic75f83983a7ac625(l, lid0, t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `kill_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66afb36adf221d6a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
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
				let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t17 = [0u32; 16];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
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

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i671f9ca8df3fef4b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = Z1;
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6 = splat64(arg0 as usize as u64);
		let t7 = i9ac2535081f3d6b0(l, lid0, t4, t6, x1);
		let t8 = iota(0u32);
		let t9 = ix_on(t4, t8);
		let t10 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t9, 64);
		t2 = R([vbslq_u32(t4[0], t10[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6754608daadf64a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `keys_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i675fd771e3c8012d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [[u8; 184]; 16] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [[0u8; 184]; 16];
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x3, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 184]; 16] = [[0u8; 184]; 16];
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = icc6aaa53443cdadb(l, lid0, live, x0);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		if !(x4 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t3 = ix_on(live, t1);
		let t4 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t3, 184);
		let t5: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(184))]);
		let t6: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(184))]);
		let t7 = cat_w(lo(t5), lo(t6));
		let t8 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t7;
		let t9 = cat_w(lo(t8), hi(t8));
		let t10: R<1> = R([vshlq_n_u32::<5>(t4[0])]);
		let t11: R<1> = R([vshrq_n_u32::<27>(t4[0])]);
		let t12 = cat_w(t10, t11);
		let t13 = t9 + t12;
		x5 = i64282fb6100fe95e(l, lid0, live, a0, x4, t13);
		x6 = splat(if x5 == x2 { u32::MAX } else { 0 });
		x7 = 0u32;
		let mut t14 = live;
		loop {
			let t15: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < x5 { u32::MAX } else { 0 }), x6[0])]);
			t14 = R([vandq_u32(t14[0], t15[0])]);
			if !any(&t14) { break; }
			let t16 = ix_on(t14, t1);
			let t17 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t16, 184);
			let t18: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(184))]);
			let t19: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(184))]);
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t20;
			let t22 = cat_w(lo(t21), hi(t21));
			let t23: R<1> = R([vshlq_n_u32::<5>(t17[0])]);
			let t24: R<1> = R([vshrq_n_u32::<27>(t17[0])]);
			let t25 = cat_w(t23, t24);
			let t26 = t22 + t25;
			let t27 = t26 + splat64((x7 as u64).wrapping_mul(4u64));
			let t28 = lda_u32(t27, t14);
			let t29 = splat(x7);
			let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
			x6 = R([vbslq_u32(t14[0], t30[0], x6[0])]);
			let t31: R<1> = R([vandq_u32(t14[0], live[0])]);
			let t32 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x3 = R([vorrq_u32(x3[0], x6[0])]);
		let t33 = ix_on(live, t1);
		let t34 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t33, 184);
		let t35 = t34;
		let t36 = splat(1u32);
		let t37: R<1> = R([vaddq_u32(t34[0], t36[0])]);
		let t38 = words1(t1);
		stj_u32(live, t37, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t38[j] as usize * 184));
		let t39: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(184))]);
		let t40: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(184))]);
		let t41 = cat_w(lo(t39), lo(t40));
		let t42 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t41;
		let t43 = cat_w(lo(t42), hi(t42));
		let t44: R<1> = R([vshlq_n_u32::<2>(t35[0])]);
		let t45: R<1> = R([vshrq_n_u32::<30>(t35[0])]);
		let t46 = cat_w(t44, t45);
		let t47 = t43 + t46;
		let t48 = splat(x5);
		sta_u32(t47, live, t48);
		let t49 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t50: R<1> = R([vmvnq_u32(x3[0])]);
	let t51: R<1> = R([vandq_u32(vdupq_n_u32(if x2 <= 8u32 { u32::MAX } else { 0 }), t50[0])]);
	let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
	if any(&t52) {
		x8 = 0u32;
		loop {
			if !(x8 < x2) { break; }
			let t53 = ix_on(t52, t1);
			let t54 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t53, 184);
			let t55: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(184))]);
			let t56: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(184))]);
			let t57 = cat_w(lo(t55), lo(t56));
			let t58 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t57;
			let t59 = cat_w(lo(t58), hi(t58));
			let t60: R<1> = R([vshlq_n_u32::<5>(t54[0])]);
			let t61: R<1> = R([vshrq_n_u32::<27>(t54[0])]);
			let t62 = cat_w(t60, t61);
			let t63 = t59 + t62;
			let t64 = t63 + splat64((x8 as u64).wrapping_mul(4u64));
			let t65 = splat(x8);
			sta_u32(t64, t52, t65);
			let t66 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t67 = ix_on(t52, t1);
		let t68 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t67, 184);
		let t69 = t68;
		let t70 = splat(1u32);
		let t71: R<1> = R([vaddq_u32(t68[0], t70[0])]);
		let t72 = words1(t1);
		stj_u32(t52, t71, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t72[j] as usize * 184));
		let t73: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(184))]);
		let t74: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(184))]);
		let t75 = cat_w(lo(t73), lo(t74));
		let t76 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t75;
		let t77 = cat_w(lo(t76), hi(t76));
		let t78: R<1> = R([vshlq_n_u32::<2>(t69[0])]);
		let t79: R<1> = R([vshrq_n_u32::<30>(t69[0])]);
		let t80 = cat_w(t78, t79);
		let t81 = t77 + t80;
		let t82 = splat(x2);
		sta_u32(t81, t52, t82);
	}
	for j in 0..16 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `sk_add_shared`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67a33d1755c73771(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x2, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x3 = i5aa00a19c3fbfef0(l, lid0, live, x2);
	x4 = ie4bbd2ef4cb219d2(l, lid0, live, x2);
	ie3d0a506c9f3ffaf(l, lid0, live, x0, x3, x4);
	let t0 = ie2ce9d5c0b08a4d6(l, lid0, live, x2);
	let t1 = i8fa391c66739d81b(l, lid0, live, x2);
	i78d3567123ae05ac(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = if322c36acae7367f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		i4cd57f57ba400b85(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t5: R<1> = R([vshlq_n_u32::<2>(t4[0])]);
	let t6: R<1> = R([vshrq_n_u32::<30>(t4[0])]);
	let t7 = cat_w(t5, t6);
	let t8 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t7;
	let t9 = cat_w(lo(t8), hi(t8));
	let t10 = splat(1u32);
	let t11 = i0ea53484ad1218db(l, lid0, live, t9, t10);
	x5 = cat_w(lo(t11), Z1);
	let t12 = splat64(2u64) * x5;
	res = t12 + splat64(1u64);
	return res;
}

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67bce5e573d2ba74(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x20: u32 = 0;
	let mut x21: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x35, mut x36, mut x39, mut x40, mut x41, mut x42, mut x45, mut x48, mut x49, mut x50, mut x43_0, mut x44_0, mut x43_4, mut x44_4] = [Z1; 17];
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x15.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x20 = 0u32;
		't15: loop {
			if !(x20 < 8u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t16 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x21);
		x23 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 64u32;
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t17 = iota(x27);
			let t18 = splat(x22);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20: R<1> = t19;
			if any(&t19) {
				let t21: R<2>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 32];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t26: u64 = t25 as u64;
						t23[j] = t26 as u32;
						t23[16 + j] = (t26 >> 32) as u32;
					}
					t21 = core::mem::transmute::<[u32; 32], R<2>>(t23);
				} else {
					t21 = iad27f547e8f12d89(l, lid0, t19, x21, t17);
				}
				let t27: R<1> = R([t21[0]]);
				let t28: R<1>;
				let t29 = bits(&t19);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
					let mut t31 = [0u32; 16];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t30[j]);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
				} else {
					t28 = ie753be31fd6aa15a(l, lid0, t19, x16, t27);
				}
				let t34 = splat(4294967295u32);
				let t35: R<1> = R([vceqq_u32(t28[0], t34[0])]);
				t20 = R([vbslq_u32(t19[0], t35[0], t20[0])]);
			}
			x28 = t20;
			let mut t36 = Z1;
			let t37: R<1> = R([vmvnq_u32(x28[0])]);
			{
				let t38 = splat(1u32);
				t36 = R([vbslq_u32(x28[0], t38[0], t36[0])]);
			}
			{
				let t39 = Z1;
				t36 = R([vbslq_u32(t37[0], t39[0], t36[0])]);
			}
			let t40 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t36, x9, x10, arg8);
			x25 = x25.wrapping_add(t40);
			x26 = x26.wrapping_add(x10);
		}
		let t41 = splat(x25);
		x25 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), t41, x9, arg8);
		let t42 = Z1;
		x29 = t42;
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		} else {
			let t43 = iota(x9);
			let t44: R<1> = R([vceqq_u32(t43[0], t42[0])]);
			let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
			{
				let t46: R<1>;
				let t47 = bits(&t45);
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = if4a789fdf7d52a3e(l, lid0, x16, x25);
					t48[j] = t50;
				}
				t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				x29 = R([vbslq_u32(t45[0], t46[0], x29[0])]);
			}
		}
		x30 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, splat(u32::MAX), x16, x25);
		let t51 = icdebbcf750390b4c(l, lid0, splat(u32::MAX), x16);
		let t52: u32;
		if ((x31) != (t51)) {
			t52 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t52 = 0u32;
		}
		x32 = t52;
		let t53: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i13d2d51d43a9d28e(l, lid0, splat(u32::MAX), arg5, 12u32, t53);
		let t54: u32;
		if x33 {
			t54 = 1u32;
		} else {
			t54 = 0u32;
		}
		let t55 = splat(t54);
		let t56 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t55, x9, x10, arg8);
		let t57 = splat(t56);
		let t58 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), t57, x9, arg8);
		if ((t58) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			iaeacf93e43525826(l, lid0, splat(u32::MAX), x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t42;
		x36 = t42;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t42;
			let t59 = splat(4294967295u32);
			x40 = t59;
			x41 = t42;
			if (((x38) as u64 + 15) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 15) < ((x22) as u64) {
				let t60 = iota(x38);
				let t61 = iad27f547e8f12d89(l, lid0, splat(u32::MAX), x21, t60);
				x39 = R([t61[0]]);
				x40 = ie753be31fd6aa15a(l, lid0, splat(u32::MAX), x16, x39);
				let t62: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
					let t63 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t62 = R(core::array::from_fn(|r| vld1q_u32((t63 as *const u32).add(16 * r))));
				} else {
					let mut t64 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
						let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t66 = (4u32 as usize) * 1;
						t64 = ldj_u32(|j| t65.add(j * t66) as *const u8);
					} else {
						let t67: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						t64 = ld_u32(x15 as *const u8, t67, 1);
					}
					t62 = t64;
				}
				x41 = t62;
			} else {
				let t68 = iota(x38);
				let t69 = splat(x22);
				let t70: R<1> = R([vcltq_u32(t68[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				if any(&t71) {
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 32];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
							let t77: u64 = t76 as u64;
							t74[j] = t77 as u32;
							t74[16 + j] = (t77 >> 32) as u32;
						}
						t72 = core::mem::transmute::<[u32; 32], R<2>>(t74);
					} else {
						t72 = iad27f547e8f12d89(l, lid0, t71, x21, t68);
					}
					let t78: R<1> = R([t72[0]]);
					x39 = R([vbslq_u32(t71[0], t78[0], x39[0])]);
					let t79: R<1>;
					let t80 = bits(&t71);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t81[j]);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						t79 = ie753be31fd6aa15a(l, lid0, t71, x16, x39);
					}
					x40 = R([vbslq_u32(t71[0], t79[0], x40[0])]);
					let t85: R<1>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
						let t86 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						t85 = R(core::array::from_fn(|r| vld1q_u32((t86 as *const u32).add(16 * r))));
					} else {
						let mut t87 = Z1;
						if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
							let t88 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
							let t89 = (4u32 as usize) * 1;
							t87 = ldj_u32(|j| t88.add(j * t89) as *const u8);
						} else {
							let t90: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
							let t91 = ix_on(t71, t90);
							t87 = ld_u32(x15 as *const u8, t91, 1);
						}
						t85 = t87;
					}
					x41 = R([vbslq_u32(t71[0], t85[0], x41[0])]);
				}
			}
			let t92: R<1> = R([vceqq_u32(x40[0], t59[0])]);
			let t93 = iota(x38);
			let t94 = splat(x22);
			let t95: R<1> = R([vcltq_u32(t93[0], t94[0])]);
			x42 = R([vandq_u32(t95[0], t92[0])]);
			let mut t96 = Z1;
			let t97: R<1> = R([vmvnq_u32(x42[0])]);
			{
				let t98 = splat(1u32);
				t96 = R([vbslq_u32(x42[0], t98[0], t96[0])]);
			}
			{
				t96 = R([vbslq_u32(t97[0], t42[0], t96[0])]);
			}
			let t99 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t96, x9, x10, arg8);
			let t100 = iota(0u32);
			x43_0 = ld_u32((t99.as_ptr() as *const u8) as *const u8, t100, 8);
			x43_4 = ld_u32((t99.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t101 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x41, x9, x10, arg8);
			x44_0 = ld_u32((t101.as_ptr() as *const u8) as *const u8, t100, 8);
			x44_4 = ld_u32((t101.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t102 = splat(x30);
			let t103: R<1> = R([vcltq_u32(x36[0], t102[0])]);
			let mut t104 = Z1;
			let t105: R<1> = R([vmvnq_u32(t103[0])]);
			{
				let t106 = splat(x30);
				let t107: R<1> = R([vsubq_u32(t106[0], x36[0])]);
				let t108: R<1> = R([vcltq_u32(t107[0], x43_4[0])]);
				let mut t109 = Z1;
				let t110: R<1> = R([vandq_u32(t103[0], t108[0])]);
				let t111: R<1> = R([vbicq_u32(t103[0], t108[0])]);
				{
					let t112 = splat(x30);
					let t113: R<1> = R([vsubq_u32(t112[0], x36[0])]);
					t109 = R([vbslq_u32(t110[0], t113[0], t109[0])]);
				}
				{
					t109 = R([vbslq_u32(t111[0], x43_4[0], t109[0])]);
				}
				t104 = R([vbslq_u32(t103[0], t109[0], t104[0])]);
			}
			{
				t104 = R([vbslq_u32(t105[0], t42[0], t104[0])]);
			}
			x45 = t104;
			if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
			} else {
				let t114 = iota(x9);
				let t115: R<1> = R([vceqq_u32(t114[0], t42[0])]);
				let t116: R<1> = R([vandq_u32(live[0], t115[0])]);
				{
					x46 = 0u32;
					let mut t117 = t116;
					loop {
						let t118 = splat(x46);
						let t119: R<1> = R([vcltq_u32(t118[0], x45[0])]);
						t117 = R([vandq_u32(t117[0], t119[0])]);
						if !any(&t117) { break; }
						x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t117) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
						if any(&t117) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t120: R<1> = R([vandq_u32(t117[0], live[0])]);
						let t121 = x46;
						x46 = x46.wrapping_add(1u32);
					}
				}
			}
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			if (((x38) as u64 + 15) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 15) < ((x22) as u64) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t122: R<1> = R([vcneq_u32(x40[0], t59[0])]);
				let mut t123 = Z1;
				let t124: R<1> = R([vmvnq_u32(t122[0])]);
				{
					t123 = R([vbslq_u32(t122[0], x40[0], t123[0])]);
				}
				if any(&t124) {
					let t125 = splat(x30);
					let t126: R<1> = R([vcltq_u32(x48[0], t125[0])]);
					let mut t127 = Z1;
					let t128: R<1> = R([vandq_u32(t124[0], t126[0])]);
					let t129: R<1> = R([vbicq_u32(t124[0], t126[0])]);
					if any(&t128) {
						let t130 = splat(1u32);
						let t131: R<1> = R([vaddq_u32(t130[0], x43_0[0])]);
						let t132 = ix_on(t128, t131);
						let t133 = arg8_x7 as *const u32;
						let mut t134 = Z1;
						let t135 = words1(t132);
						t134 = ldj_u32(|j| t133.add(t135[j] as usize) as *const u8);
						t127 = R([vbslq_u32(t128[0], t134[0], t127[0])]);
					}
					{
						let t136 = splat(x30);
						let t137: R<1> = R([vsubq_u32(x48[0], t136[0])]);
						let t138 = splat(x24);
						let t139: R<1> = R([vmulq_u32(t137[0], t138[0])]);
						let t140 = splat(x34);
						let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
						t127 = R([vbslq_u32(t129[0], t141[0], t127[0])]);
					}
					t123 = R([vbslq_u32(t124[0], t127[0], t123[0])]);
				}
				x49 = t123;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t142 = splat(4u32);
				let t143: R<1> = R([vaddq_u32(x49[0], t142[0])]);
				let t144 = words1(t143);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t144[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t145 = splat(0u16 as u32);
					let t146 = words1(x49);
					stjf_u16(t145, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t146[j] as usize * 1));
					let t147 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t148 = splat(24u32);
				let t149: R<1> = R([vaddq_u32(x49[0], t148[0])]);
				let t150 = splat(8u32);
				let t151 = words1(t149);
				stjf_u32(t150, |j| (x16 as *mut u8).add(t151[j] as usize * 1));
				let t152 = splat(28u32);
				let t153: R<1> = R([vaddq_u32(x49[0], t152[0])]);
				let t154 = words1(t153);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 8u32) { break; }
					let t155: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t156 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x15, x22, x23, t155, x52);
					let t157 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
					let t158: R<1> = R([vsubq_u32(t156[0], t157[0])]);
					let t159 = splat(32u32);
					let t160: R<1> = R([vaddq_u32(x49[0], t159[0])]);
					let t161 = splat(4u32.wrapping_mul(x52));
					let t162: R<1> = R([vaddq_u32(t160[0], t161[0])]);
					let t163 = words1(t162);
					stjf_u32(t158, |j| (x16 as *mut u8).add(t163[j] as usize * 1));
					let t164 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t165 = words1(x49);
				stjf_u32(x39, |j| (x16 as *mut u8).add(t165[j] as usize * 1));
				if any(&x42) {
					i05da7e2a2e2a47e3(l, lid0, x42, x16, x49);
				}
			} else {
				let t166 = splat(x22);
				let t167: R<1> = R([vcltq_u32(t93[0], t166[0])]);
				let t168: R<1> = R([vandq_u32(live[0], t167[0])]);
				if any(&t168) {
					x48 = R([vaddq_u32(x36[0], x43_0[0])]);
					let t169: R<1> = R([vcneq_u32(x40[0], t59[0])]);
					let mut t170 = Z1;
					let t171: R<1> = R([vandq_u32(t168[0], t169[0])]);
					let t172: R<1> = R([vbicq_u32(t168[0], t169[0])]);
					{
						t170 = R([vbslq_u32(t171[0], x40[0], t170[0])]);
					}
					if any(&t172) {
						let t173 = splat(x30);
						let t174: R<1> = R([vcltq_u32(x48[0], t173[0])]);
						let mut t175 = Z1;
						let t176: R<1> = R([vandq_u32(t172[0], t174[0])]);
						let t177: R<1> = R([vbicq_u32(t172[0], t174[0])]);
						if any(&t176) {
							let t178 = splat(1u32);
							let t179: R<1> = R([vaddq_u32(t178[0], x43_0[0])]);
							let t180 = ix_on(t176, t179);
							let t181 = arg8_x7 as *const u32;
							let mut t182 = Z1;
							let t183 = words1(t180);
							t182 = ldj_u32(|j| t181.add(t183[j] as usize) as *const u8);
							t175 = R([vbslq_u32(t176[0], t182[0], t175[0])]);
						}
						{
							let t184 = splat(x30);
							let t185: R<1> = R([vsubq_u32(x48[0], t184[0])]);
							let t186 = splat(x24);
							let t187: R<1> = R([vmulq_u32(t185[0], t186[0])]);
							let t188 = splat(x34);
							let t189: R<1> = R([vaddq_u32(t188[0], t187[0])]);
							t175 = R([vbslq_u32(t177[0], t189[0], t175[0])]);
						}
						t170 = R([vbslq_u32(t172[0], t175[0], t170[0])]);
					}
					x49 = t170;
					x50 = R([vaddq_u32(x35[0], x44_0[0])]);
					let t190 = splat(4u32);
					let t191: R<1> = R([vaddq_u32(x49[0], t190[0])]);
					let t192 = words1(t191);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t192[j] as usize * 1));
					x51 = 0u32;
					loop {
						if !(x51 < 4u32) { break; }
						let t193 = splat(0u16 as u32);
						let t194 = words1(x49);
						stj_u16(t168, t193, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t194[j] as usize * 1));
						let t195 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t196 = splat(24u32);
					let t197: R<1> = R([vaddq_u32(x49[0], t196[0])]);
					let t198 = splat(8u32);
					let t199 = words1(t197);
					stj_u32(t168, t198, |j| (x16 as *mut u8).add(t199[j] as usize * 1));
					let t200 = splat(28u32);
					let t201: R<1> = R([vaddq_u32(x49[0], t200[0])]);
					let t202 = words1(t201);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 8u32) { break; }
						let t203: R<1> = R([vaddq_u32(x50[0], x41[0])]);
						let t204: R<1>;
						let t205 = bits(&t168);
						if t205.count_ones() <= 2 {
							let t206 = core::mem::transmute::<R<1>, [u32; 16]>(t203);
							let mut t207 = [0u32; 16];
							let mut t208 = t205;
							while t208 != 0 {
								let j = t208.trailing_zeros() as usize;
								t208 &= t208 - 1;
								let t209 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t206[j], x52);
								t207[j] = t209;
							}
							t204 = core::mem::transmute::<[u32; 16], R<1>>(t207);
						} else {
							t204 = i62bb23e3987d8d8f(l, lid0, t168, x15, x22, x23, t203, x52);
						}
						let t210: R<1>;
						let t211 = bits(&t168);
						if t211.count_ones() <= 2 {
							let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
							let mut t213 = [0u32; 16];
							let mut t214 = t211;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t212[j], x52);
								t213[j] = t215;
							}
							t210 = core::mem::transmute::<[u32; 16], R<1>>(t213);
						} else {
							t210 = i62bb23e3987d8d8f(l, lid0, t168, x15, x22, x23, x50, x52);
						}
						let t216: R<1> = R([vsubq_u32(t204[0], t210[0])]);
						let t217 = splat(32u32);
						let t218: R<1> = R([vaddq_u32(x49[0], t217[0])]);
						let t219 = splat(4u32.wrapping_mul(x52));
						let t220: R<1> = R([vaddq_u32(t218[0], t219[0])]);
						let t221 = words1(t220);
						stj_u32(t168, t216, |j| (x16 as *mut u8).add(t221[j] as usize * 1));
						let t222 = x52;
						x52 = x52.wrapping_add(1u32);
					}
					let t223 = words1(x49);
					stj_u32(t168, x39, |j| (x16 as *mut u8).add(t223[j] as usize * 1));
					let t224: R<1> = R([vandq_u32(t168[0], x42[0])]);
					if any(&t224) {
						i05da7e2a2e2a47e3(l, lid0, t224, x16, x49);
					}
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x37 = x37.wrapping_add(x10);
		}
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		} else {
			let t225 = iota(x9);
			let t226: R<1> = R([vceqq_u32(t225[0], t42[0])]);
			let t227: R<1> = R([vandq_u32(live[0], t226[0])]);
			{
				if any(&t227) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
				if ((x25) > (x30)) {
					if any(&t227) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t228 = iota(x9);
		let t229 = Z1;
		let t230: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t231: R<1> = R([vandq_u32(live[0], t230[0])]);
		if any(&t231) {
			x18 = 0u32;
			let mut t232 = t231;
			loop {
				let t233: R<1>;
				let t234 = bits(&t232);
				let mut t235 = [0u32; 16];
				let mut t236 = t234;
				while t236 != 0 {
					let j = t236.trailing_zeros() as usize;
					t236 &= t236 - 1;
					let t237 = i2f8ba3661375c634(l, lid0, x17);
					t235[j] = t237;
				}
				t233 = core::mem::transmute::<[u32; 16], R<1>>(t235);
				let t238 = splat(x18);
				let t239: R<1> = R([vcltq_u32(t238[0], t233[0])]);
				t232 = R([vandq_u32(t232[0], t239[0])]);
				if !any(&t232) { break; }
				let mut t240 = Z1;
				let t241: R<2>;
				let t242 = bits(&t232);
				let mut t243 = [0u32; 32];
				let mut t244 = t242;
				while t244 != 0 {
					let j = t244.trailing_zeros() as usize;
					t244 &= t244 - 1;
					let t245 = ic7474d6b40a5db1b(l, lid0, x17, x18);
					let t246: u64 = t245 as u64;
					t243[j] = t246 as u32;
					t243[16 + j] = (t246 >> 32) as u32;
				}
				t241 = core::mem::transmute::<[u32; 32], R<2>>(t243);
				let t247: R<1> = R([t241[0]]);
				let t248: R<1>;
				let t249 = bits(&t232);
				let t250 = core::mem::transmute::<R<1>, [u32; 16]>(t247);
				let mut t251 = [0u32; 16];
				let mut t252 = t249;
				while t252 != 0 {
					let j = t252.trailing_zeros() as usize;
					t252 &= t252 - 1;
					let t253 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x16, t250[j]);
					t251[j] = t253;
				}
				t248 = core::mem::transmute::<[u32; 16], R<1>>(t251);
				x19 = t248;
				let t254 = splat(4294967295u32);
				let t255: R<1> = R([vceqq_u32(x19[0], t254[0])]);
				let t256: R<1> = R([vandq_u32(t232[0], t255[0])]);
				if any(&t256) {
					t240 = R([vorrq_u32(t240[0], t256[0])]);
				}
				let t257: R<1> = R([vbicq_u32(vandq_u32(t232[0], live[0]), t240[0])]);
				if any(&t257) {
					let t258 = words1(x19);
					stj_u32(t257, t254, |j| (x16 as *mut u8).add(t258[j] as usize * 1));
					let t259 = splat(8u32);
					let t260: R<1> = R([vaddq_u32(x19[0], t259[0])]);
					let t261 = splat((x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t262 = words1(t260);
					stj_u32(t257, t261, |j| (x16 as *mut u8).add(t262[j] as usize * 1));
					let t263 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let t264 = bits(&t257);
					if t264 != 0 { let j = 31 - t264.leading_zeros() as usize; (x16.wrapping_add(376usize) as *mut u64).write_unaligned((t263[j] as usize).wrapping_mul(1) as u64); }
				}
				let t265: R<1> = R([vandq_u32(t232[0], live[0])]);
				let t266 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		i1524a186ede64168(l, lid0, live);
		x20 = 0u32;
		't267: loop {
			if !(x20 < 8u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t268 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, live, x21);
		x23 = i6874341529fc457a(l, lid0, live, x15, x22);
		x24 = 64u32;
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t269 = iota(x27);
			let t270 = splat(x22);
			let t271: R<1> = R([vcltq_u32(t269[0], t270[0])]);
			let t272: R<1> = R([vandq_u32(live[0], t271[0])]);
			let mut t273: R<1> = t271;
			if any(&t272) {
				let t274: R<2>;
				let t275 = bits(&t272);
				if t275.count_ones() <= 2 {
					let mut t276 = [0u32; 32];
					let mut t277 = t275;
					while t277 != 0 {
						let j = t277.trailing_zeros() as usize;
						t277 &= t277 - 1;
						let t278 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t279: u64 = t278 as u64;
						t276[j] = t279 as u32;
						t276[16 + j] = (t279 >> 32) as u32;
					}
					t274 = core::mem::transmute::<[u32; 32], R<2>>(t276);
				} else {
					t274 = iad27f547e8f12d89(l, lid0, t272, x21, t269);
				}
				let t280: R<1> = R([t274[0]]);
				let t281: R<1>;
				let t282 = bits(&t272);
				if t282.count_ones() <= 2 {
					let t283 = core::mem::transmute::<R<1>, [u32; 16]>(t280);
					let mut t284 = [0u32; 16];
					let mut t285 = t282;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t283[j]);
						t284[j] = t286;
					}
					t281 = core::mem::transmute::<[u32; 16], R<1>>(t284);
				} else {
					t281 = ie753be31fd6aa15a(l, lid0, t272, x16, t280);
				}
				let t287 = splat(4294967295u32);
				let t288: R<1> = R([vceqq_u32(t281[0], t287[0])]);
				t273 = R([vbslq_u32(t272[0], t288[0], t273[0])]);
			}
			x28 = t273;
			let mut t289 = Z1;
			let t290: R<1> = R([vandq_u32(live[0], x28[0])]);
			let t291: R<1> = R([vbicq_u32(live[0], x28[0])]);
			{
				let t292 = splat(1u32);
				t289 = R([vbslq_u32(t290[0], t292[0], t289[0])]);
			}
			{
				t289 = R([vbslq_u32(t291[0], t229[0], t289[0])]);
			}
			let t293 = i1900aeba042390b3(l, lid0, live, t289, x9, x10, arg8);
			x25 = x25.wrapping_add(t293);
			x26 = x26.wrapping_add(x10);
		}
		let t294 = splat(x25);
		x25 = i1f7bb67239c20698(l, lid0, live, t294, x9, arg8);
		x29 = t229;
		let t295: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t296: R<1> = R([vandq_u32(live[0], t295[0])]);
		{
			let t297: R<1>;
			let t298 = bits(&t296);
			let mut t299 = [0u32; 16];
			let mut t300 = t298;
			while t300 != 0 {
				let j = t300.trailing_zeros() as usize;
				t300 &= t300 - 1;
				let t301 = if4a789fdf7d52a3e(l, lid0, x16, x25);
				t299[j] = t301;
			}
			t297 = core::mem::transmute::<[u32; 16], R<1>>(t299);
			x29 = R([vbslq_u32(t296[0], t297[0], x29[0])]);
		}
		x30 = i1f7bb67239c20698(l, lid0, live, x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, live, x16, x25);
		let t302 = icdebbcf750390b4c(l, lid0, live, x16);
		let t303: u32;
		if ((x31) != (t302)) {
			t303 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t303 = 0u32;
		}
		x32 = t303;
		let t304: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i13d2d51d43a9d28e(l, lid0, live, arg5, 12u32, t304);
		let t305: u32;
		if x33 {
			t305 = 1u32;
		} else {
			t305 = 0u32;
		}
		let t306 = splat(t305);
		let t307 = i84c8f47fe652d41b(l, lid0, live, t306, x9, x10, arg8);
		let t308 = splat(t307);
		let t309 = i1f7bb67239c20698(l, lid0, live, t308, x9, arg8);
		if ((t309) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			iaeacf93e43525826(l, lid0, live, x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t229;
		x36 = t229;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t229;
			let t310 = splat(4294967295u32);
			x40 = t310;
			x41 = t229;
			let t311 = iota(x38);
			let t312 = splat(x22);
			let t313: R<1> = R([vcltq_u32(t311[0], t312[0])]);
			let t314: R<1> = R([vandq_u32(live[0], t313[0])]);
			if any(&t314) {
				let t315: R<2>;
				let t316 = bits(&t314);
				if t316.count_ones() <= 2 {
					let mut t317 = [0u32; 32];
					let mut t318 = t316;
					while t318 != 0 {
						let j = t318.trailing_zeros() as usize;
						t318 &= t318 - 1;
						let t319 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
						let t320: u64 = t319 as u64;
						t317[j] = t320 as u32;
						t317[16 + j] = (t320 >> 32) as u32;
					}
					t315 = core::mem::transmute::<[u32; 32], R<2>>(t317);
				} else {
					t315 = iad27f547e8f12d89(l, lid0, t314, x21, t311);
				}
				let t321: R<1> = R([t315[0]]);
				x39 = R([vbslq_u32(t314[0], t321[0], x39[0])]);
				let t322: R<1>;
				let t323 = bits(&t314);
				if t323.count_ones() <= 2 {
					let t324 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
					let mut t325 = [0u32; 16];
					let mut t326 = t323;
					while t326 != 0 {
						let j = t326.trailing_zeros() as usize;
						t326 &= t326 - 1;
						let t327 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t324[j]);
						t325[j] = t327;
					}
					t322 = core::mem::transmute::<[u32; 16], R<1>>(t325);
				} else {
					t322 = ie753be31fd6aa15a(l, lid0, t314, x16, x39);
				}
				x40 = R([vbslq_u32(t314[0], t322[0], x40[0])]);
				let t328: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
					let t329 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t328 = R(core::array::from_fn(|r| vld1q_u32((t329 as *const u32).add(16 * r))));
				} else {
					let mut t330 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
						let t331 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t332 = (4u32 as usize) * 1;
						t330 = ldj_u32(|j| t331.add(j * t332) as *const u8);
					} else {
						let t333: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						let t334 = ix_on(t314, t333);
						t330 = ld_u32(x15 as *const u8, t334, 1);
					}
					t328 = t330;
				}
				x41 = R([vbslq_u32(t314[0], t328[0], x41[0])]);
			}
			let t335: R<1> = R([vceqq_u32(x40[0], t310[0])]);
			let t336 = splat(x22);
			let t337: R<1> = R([vcltq_u32(t311[0], t336[0])]);
			x42 = R([vandq_u32(t337[0], t335[0])]);
			let mut t338 = Z1;
			let t339: R<1> = R([vandq_u32(live[0], x42[0])]);
			let t340: R<1> = R([vbicq_u32(live[0], x42[0])]);
			{
				let t341 = splat(1u32);
				t338 = R([vbslq_u32(t339[0], t341[0], t338[0])]);
			}
			{
				t338 = R([vbslq_u32(t340[0], t229[0], t338[0])]);
			}
			let t342 = ic28e8299ae6df8b2(l, lid0, live, t338, x9, x10, arg8);
			let t343 = iota(0u32);
			let t344 = ix_on(live, t343);
			x43_0 = ld_u32((t342.as_ptr() as *const u8) as *const u8, t344, 8);
			let t345 = ix_on(live, t343);
			x43_4 = ld_u32((t342.as_ptr() as *const u8).wrapping_add(4) as *const u8, t345, 8);
			let t346 = ic28e8299ae6df8b2(l, lid0, live, x41, x9, x10, arg8);
			let t347 = ix_on(live, t343);
			x44_0 = ld_u32((t346.as_ptr() as *const u8) as *const u8, t347, 8);
			let t348 = ix_on(live, t343);
			x44_4 = ld_u32((t346.as_ptr() as *const u8).wrapping_add(4) as *const u8, t348, 8);
			let t349 = splat(x30);
			let t350: R<1> = R([vcltq_u32(x36[0], t349[0])]);
			let mut t351 = Z1;
			let t352: R<1> = R([vandq_u32(live[0], t350[0])]);
			let t353: R<1> = R([vbicq_u32(live[0], t350[0])]);
			{
				let t354 = splat(x30);
				let t355: R<1> = R([vsubq_u32(t354[0], x36[0])]);
				let t356: R<1> = R([vcltq_u32(t355[0], x43_4[0])]);
				let mut t357 = Z1;
				let t358: R<1> = R([vandq_u32(t352[0], t356[0])]);
				let t359: R<1> = R([vbicq_u32(t352[0], t356[0])]);
				{
					let t360 = splat(x30);
					let t361: R<1> = R([vsubq_u32(t360[0], x36[0])]);
					t357 = R([vbslq_u32(t358[0], t361[0], t357[0])]);
				}
				{
					t357 = R([vbslq_u32(t359[0], x43_4[0], t357[0])]);
				}
				t351 = R([vbslq_u32(t352[0], t357[0], t351[0])]);
			}
			{
				t351 = R([vbslq_u32(t353[0], t229[0], t351[0])]);
			}
			x45 = t351;
			let t362: R<1> = R([vceqq_u32(t228[0], t229[0])]);
			let t363: R<1> = R([vandq_u32(live[0], t362[0])]);
			{
				x46 = 0u32;
				let mut t364 = t363;
				loop {
					let t365 = splat(x46);
					let t366: R<1> = R([vcltq_u32(t365[0], x45[0])]);
					t364 = R([vandq_u32(t364[0], t366[0])]);
					if !any(&t364) { break; }
					x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t364) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
					if any(&t364) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t367: R<1> = R([vandq_u32(t364[0], live[0])]);
					let t368 = x46;
					x46 = x46.wrapping_add(1u32);
				}
			}
			i1524a186ede64168(l, lid0, live);
			let t369 = splat(x22);
			let t370: R<1> = R([vcltq_u32(t311[0], t369[0])]);
			let t371: R<1> = R([vandq_u32(live[0], t370[0])]);
			if any(&t371) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t372: R<1> = R([vcneq_u32(x40[0], t310[0])]);
				let mut t373 = Z1;
				let t374: R<1> = R([vandq_u32(t371[0], t372[0])]);
				let t375: R<1> = R([vbicq_u32(t371[0], t372[0])]);
				{
					t373 = R([vbslq_u32(t374[0], x40[0], t373[0])]);
				}
				if any(&t375) {
					let t376 = splat(x30);
					let t377: R<1> = R([vcltq_u32(x48[0], t376[0])]);
					let mut t378 = Z1;
					let t379: R<1> = R([vandq_u32(t375[0], t377[0])]);
					let t380: R<1> = R([vbicq_u32(t375[0], t377[0])]);
					if any(&t379) {
						let t381 = splat(1u32);
						let t382: R<1> = R([vaddq_u32(t381[0], x43_0[0])]);
						let t383 = ix_on(t379, t382);
						let t384 = arg8_x7 as *const u32;
						let mut t385 = Z1;
						let t386 = words1(t383);
						t385 = ldj_u32(|j| t384.add(t386[j] as usize) as *const u8);
						t378 = R([vbslq_u32(t379[0], t385[0], t378[0])]);
					}
					{
						let t387 = splat(x30);
						let t388: R<1> = R([vsubq_u32(x48[0], t387[0])]);
						let t389 = splat(x24);
						let t390: R<1> = R([vmulq_u32(t388[0], t389[0])]);
						let t391 = splat(x34);
						let t392: R<1> = R([vaddq_u32(t391[0], t390[0])]);
						t378 = R([vbslq_u32(t380[0], t392[0], t378[0])]);
					}
					t373 = R([vbslq_u32(t375[0], t378[0], t373[0])]);
				}
				x49 = t373;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t393 = splat(4u32);
				let t394: R<1> = R([vaddq_u32(x49[0], t393[0])]);
				let t395 = words1(t394);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t395[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t396 = splat(0u16 as u32);
					let t397 = words1(x49);
					stj_u16(t371, t396, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t397[j] as usize * 1));
					let t398 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t399 = splat(24u32);
				let t400: R<1> = R([vaddq_u32(x49[0], t399[0])]);
				let t401 = splat(8u32);
				let t402 = words1(t400);
				stj_u32(t371, t401, |j| (x16 as *mut u8).add(t402[j] as usize * 1));
				let t403 = splat(28u32);
				let t404: R<1> = R([vaddq_u32(x49[0], t403[0])]);
				let t405 = words1(t404);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t405[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 8u32) { break; }
					let t406: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t407: R<1>;
					let t408 = bits(&t371);
					if t408.count_ones() <= 2 {
						let t409 = core::mem::transmute::<R<1>, [u32; 16]>(t406);
						let mut t410 = [0u32; 16];
						let mut t411 = t408;
						while t411 != 0 {
							let j = t411.trailing_zeros() as usize;
							t411 &= t411 - 1;
							let t412 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t409[j], x52);
							t410[j] = t412;
						}
						t407 = core::mem::transmute::<[u32; 16], R<1>>(t410);
					} else {
						t407 = i62bb23e3987d8d8f(l, lid0, t371, x15, x22, x23, t406, x52);
					}
					let t413: R<1>;
					let t414 = bits(&t371);
					if t414.count_ones() <= 2 {
						let t415 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
						let mut t416 = [0u32; 16];
						let mut t417 = t414;
						while t417 != 0 {
							let j = t417.trailing_zeros() as usize;
							t417 &= t417 - 1;
							let t418 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t415[j], x52);
							t416[j] = t418;
						}
						t413 = core::mem::transmute::<[u32; 16], R<1>>(t416);
					} else {
						t413 = i62bb23e3987d8d8f(l, lid0, t371, x15, x22, x23, x50, x52);
					}
					let t419: R<1> = R([vsubq_u32(t407[0], t413[0])]);
					let t420 = splat(32u32);
					let t421: R<1> = R([vaddq_u32(x49[0], t420[0])]);
					let t422 = splat(4u32.wrapping_mul(x52));
					let t423: R<1> = R([vaddq_u32(t421[0], t422[0])]);
					let t424 = words1(t423);
					stj_u32(t371, t419, |j| (x16 as *mut u8).add(t424[j] as usize * 1));
					let t425 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t426 = words1(x49);
				stj_u32(t371, x39, |j| (x16 as *mut u8).add(t426[j] as usize * 1));
				let t427: R<1> = R([vandq_u32(t371[0], x42[0])]);
				if any(&t427) {
					i05da7e2a2e2a47e3(l, lid0, t427, x16, x49);
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, live);
			x37 = x37.wrapping_add(x10);
		}
		let t428: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t429: R<1> = R([vandq_u32(live[0], t428[0])]);
		{
			if any(&t429) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
			if ((x25) > (x30)) {
				if any(&t429) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `k0_total`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6874341529fc457a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i687bd85b4f486ff5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6399917cc34b4fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6399917cc34b4fba(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `cache_slots_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a300a9cb5326aca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}


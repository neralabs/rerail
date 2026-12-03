//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_f17_side`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife2a5ae5acabc8d0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: u32, x4: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z1; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((24u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(8u32.wrapping_mul(x3));
	x5 = R([vaddq_u32(t1[0], t2[0])]);
	let t3 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x6 = R([t3[0]]);
	let t4 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x7 = R([t4[0]]);
	x8 = R([vshlq_u32(x4[0], vdupq_n_s32(-10))]);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x8[0])]);
	let t7 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t6)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x9 = R([t7[0]]);
	let t8: R<1> = R([vmulq_u32(t5[0], x8[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], t5[0])]);
	let t10 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t9)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x10 = R([t10[0]]);
	x11 = x10;
	let mut t11 = live;
	loop {
		let t12: R<1> = R([vcltq_u32(x9[0], x10[0])]);
		t11 = R([vandq_u32(t11[0], t12[0])]);
		if !any(&t11) { break; }
		let t13: R<1> = R([vaddq_u32(x9[0], x10[0])]);
		x12 = R([vshlq_u32(t13[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
		let t14 = splat(8u32);
		let t15: R<1> = R([vmulq_u32(t14[0], x12[0])]);
		let t16 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t11)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t15)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t17: R<1> = R([t16[0]]);
		let t18: R<1> = R([vcltq_u32(t17[0], x4[0])]);
		let t19: R<1> = R([vandq_u32(t11[0], t18[0])]);
		{
			let t20 = splat(1u32);
			let t21: R<1> = R([vaddq_u32(x12[0], t20[0])]);
			x9 = R([vbslq_u32(t19[0], t21[0], x9[0])]);
		}
		let t22: R<1> = R([vbicq_u32(t11[0], t18[0])]);
		{
			x10 = R([vbslq_u32(t22[0], x12[0], x10[0])]);
		}
	}
	let t23: R<1> = R([vcltq_u32(x9[0], x11[0])]);
	let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
	let mut t25: R<1> = t23;
	if any(&t24) {
		let t26 = splat(8u32);
		let t27: R<1> = R([vmulq_u32(t26[0], x9[0])]);
		let t28 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t24)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t29: R<1> = R([t28[0]]);
		let t30: R<1> = R([vceqq_u32(t29[0], x4[0])]);
		t25 = R([vbslq_u32(t24[0], t30[0], t25[0])]);
	}
	let t31: R<1> = R([vandq_u32(live[0], t25[0])]);
	if any(&t31) {
		let t32 = splat(8u32);
		let t33: R<1> = R([vmulq_u32(t32[0], x9[0])]);
		let t34: R<1> = R([vaddq_u32(t33[0], t5[0])]);
		let t35 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t31)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t34)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t36: R<1> = R([t35[0]]);
		res = R([vbslq_u32(t31[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], t31[0])]);
	}
	if any(&live) {
		let t37 = Z1;
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife6bdecd6c30e8c4(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 64]; 8] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z1; 16];
	let mut x4_16 = Z2;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 208);
	let t3 = i6d53afe4c539851c(l, lid0, live, x0b, x0i, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	x4_0 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 64);
	let t6 = ix_on(live, t4);
	x4_4 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t6, 64);
	let t7 = ix_on(live, t4);
	x4_8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t7, 64);
	let t8 = ix_on(live, t4);
	x4_12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t8, 64);
	let t9 = ix_on(live, t4);
	x4_16 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t9, 64);
	let t10 = addrs_w(x4_16, live);
	let t11 = ix_on(live, t4);
	x4_24 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(24) as *const u8, t11, 64);
	let t12 = ix_on(live, t4);
	x4_28 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(28) as *const u8, t12, 64);
	let t13 = ix_on(live, t4);
	x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t13, 64);
	let t14 = ix_on(live, t4);
	x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t14, 64);
	let t15 = ix_on(live, t4);
	x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t15, 64);
	let t16 = ix_on(live, t4);
	x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t16, 64);
	let t17 = ix_on(live, t4);
	x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t17, 64);
	let t18 = ix_on(live, t4);
	x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t18, 64);
	let t19 = ix_on(live, t4);
	x4_56 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56) as *const u8, t19, 64);
	let t20 = ix_on(live, t4);
	x4_60 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(60) as *const u8, t20, 64);
	x5 = 0u32;
	let mut t21 = live;
	loop {
		let t22 = splat(if true { u32::MAX } else { 0 });
		t21 = R([vandq_u32(t21[0], t22[0])]);
		if !any(&t21) { break; }
		x6 = R([vsubq_u32(x4_36[0], x4_32[0])]);
		let mut t23 = [[0u8; 64]; 8];
		let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
		let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
		let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x4_16);
		let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
		let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
		let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x4_32);
		let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x4_36);
		let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x4_40);
		let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x4_44);
		let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x4_48);
		let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4_52);
		let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x4_56);
		let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x4_60);
		for j in 0..8 { (t23[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t24[j]); (t23[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t25[j]); (t23[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t26[j]); (t23[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t27[j]); (t23[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t23[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t29[j]); (t23[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t30[j]); (t23[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t31[j]); (t23[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t32[j]); (t23[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t33[j]); (t23[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t34[j]); (t23[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t35[j]); (t23[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t36[j]); (t23[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t37[j]); (t23[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t38[j]); }
		let t39: R<1>;
		let t40 = bits(&t21);
		if t40.count_ones() <= 2 {
			let mut t41 = [0u32; 8];
			let mut t42 = t40;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43: *const u8 = ((t23.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t44 = i1df6cd5bd3d4e253(l, lid0, splat(u32::MAX), t43);
				t41[j] = t44;
			}
			t39 = core::mem::transmute::<[u32; 8], R<1>>(t41);
		} else {
			t39 = ic3f245accbe17f69(l, lid0, t21, t23.as_ptr() as *const u8, 0u32);
		}
		x7 = t39;
		let t45: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t46: R<1> = R([vcltq_u32(x1[0], t45[0])]);
		let t47 = ix_on(t21, t0);
		let t48 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t47, 208);
		let t49 = splat(x5.wrapping_add(1u32));
		let t50: R<1> = R([vceqq_u32(t49[0], t48[0])]);
		let t51: R<1> = R([vorrq_u32(t46[0], t50[0])]);
		let t52: R<1> = R([vandq_u32(t21[0], t51[0])]);
		if any(&t52) {
			let t53: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t52[0], t53[0], (*x3)[0])]);
			let mut t54 = Z1;
			let t55: R<1> = R([vandq_u32(t52[0], (*x3)[0])]);
			let t56: R<1> = R([vbicq_u32(t52[0], (*x3)[0])]);
			if any(&t55) {
				let t57: R<1>;
				let t58 = bits(&t55);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x4_16);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
						t60[j] = t62;
					}
					t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
				} else {
					t57 = i802454d4e888592b(l, lid0, t55, x4_16);
				}
				let t63: R<1> = R([vaddq_u32(t57[0], x1[0])]);
				let t64: R<1> = R([vsubq_u32(t63[0], x6[0])]);
				let t65: R<2>;
				let t66 = bits(&t55);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x4_16);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(t64);
					let mut t69 = [0u32; 16];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j], 1u32);
						let t72: u64 = t71 as u64;
						t69[j] = t72 as u32;
						t69[8 + j] = (t72 >> 32) as u32;
					}
					t65 = core::mem::transmute::<[u32; 16], R<2>>(t69);
				} else {
					let t73 = splat(1u32);
					t65 = i5f3bdfadb926e537(l, lid0, t55, x4_16, t64, t73);
				}
				let t74: R<1> = R([t65[0]]);
				t54 = R([vbslq_u32(t55[0], t74[0], t54[0])]);
			}
			{
				let t75: R<1> = R([vaddq_u32(x4_32[0], x1[0])]);
				t54 = R([vbslq_u32(t56[0], t75[0], t54[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t52[0], t54[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t76 = [[0u8; 64]; 8];
			let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
			let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
			let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
			let t80 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
			let t81 = core::mem::transmute::<R<2>, [u32; 16]>(x4_16);
			let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
			let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
			let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x4_32);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x4_36);
			let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x4_40);
			let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x4_44);
			let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x4_48);
			let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x4_52);
			let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x4_56);
			let t91 = core::mem::transmute::<R<1>, [u32; 8]>(x4_60);
			for j in 0..8 { (t76[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t77[j]); (t76[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t78[j]); (t76[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t79[j]); (t76[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t80[j]); (t76[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t81[8 + j] as u64) << 32 | t81[j] as u64) as usize as *const u8); (t76[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t82[j]); (t76[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t83[j]); (t76[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t84[j]); (t76[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t85[j]); (t76[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t86[j]); (t76[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t87[j]); (t76[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t88[j]); (t76[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t89[j]); (t76[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t90[j]); (t76[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t91[j]); }
			let t92 = core::mem::transmute::<R<1>, [u32; 8]>(t52);
			for j in 0..8 { if t92[j] != 0 { res[j] = (((t76.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t52[0])]);
		}
		let t93: R<1> = R([vandq_u32(t21[0], live[0])]);
		if any(&t93) {
			let t94: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t94[0])]);
			let t95 = i6d53afe4c539851c(l, lid0, t93, x0b, x0i, x4_40);
			let t96 = ix_on(t93, t4);
			x4_0 = ld_u32((t95.as_ptr() as *const u8) as *const u8, t96, 64);
			let t97 = ix_on(t93, t4);
			x4_4 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(4) as *const u8, t97, 64);
			let t98 = ix_on(t93, t4);
			x4_8 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(8) as *const u8, t98, 64);
			let t99 = ix_on(t93, t4);
			x4_12 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(12) as *const u8, t99, 64);
			let t100 = ix_on(t93, t4);
			x4_16 = ld_u64((t95.as_ptr() as *const u8).wrapping_add(16) as *const u8, t100, 64);
			let t101 = addrs_w(x4_16, t93);
			let t102 = ix_on(t93, t4);
			x4_24 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(24) as *const u8, t102, 64);
			let t103 = ix_on(t93, t4);
			x4_28 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(28) as *const u8, t103, 64);
			let t104 = ix_on(t93, t4);
			x4_32 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(32) as *const u8, t104, 64);
			let t105 = ix_on(t93, t4);
			x4_36 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(36) as *const u8, t105, 64);
			let t106 = ix_on(t93, t4);
			x4_40 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(40) as *const u8, t106, 64);
			let t107 = ix_on(t93, t4);
			x4_44 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(44) as *const u8, t107, 64);
			let t108 = ix_on(t93, t4);
			x4_48 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(48) as *const u8, t108, 64);
			let t109 = ix_on(t93, t4);
			x4_52 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(52) as *const u8, t109, 64);
			let t110 = ix_on(t93, t4);
			x4_56 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(56) as *const u8, t110, 64);
			let t111 = ix_on(t93, t4);
			x4_60 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(60) as *const u8, t111, 64);
		}
		let t112: R<1> = R([vandq_u32(t21[0], live[0])]);
		let t113 = x5;
		x5 = x5.wrapping_add(1u32);
		t21 = R([vandq_u32(t21[0], live[0])]);
	}
	res
}

/// `merge_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife9c1389d43dcf06(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie465fe82713dc185(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `clif_f17_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifea8b917153f4d5e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((44u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2: R<1> = R([x3[0]]);
	let t3: R<1> = R([t1[0]]);
	let t4 = cat_w(t2, Z1) * cat_w(t3, Z1);
	let t5 = shr64(t4, 35u64 as u32);
	x4 = R([t5[0]]);
	let t6 = x1 + splat64((20u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t7 = lda_u32(t6, live);
	let t8 = splat(64u32);
	let t9: R<1> = R([vmulq_u32(x4[0], t8[0])]);
	x5 = R([vaddq_u32(t7[0], t9[0])]);
	let t10: R<1> = R([x5[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12 = x1 + splat64((40u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t13 = lda_u32(t12, live);
	let t14: R<1> = R([vmulq_u32(x4[0], t13[0])]);
	let t15: R<1> = R([vsubq_u32(x3[0], t14[0])]);
	let t16: R<1> = R([t15[0]]);
	res = t11 | cat_w(t16, Z1);
	return res;
}

/// `stat_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff5b739eb61316d8(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 24u32.wrapping_mul(x0.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32));
	return res;
}

/// `xctx`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff9336ab700f7eae(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 24]; 8] {
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12, mut x2_16] = [Z1; 3];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x2_0 = ld_u64(x0b as *const u8, t1, 40);
	let t2 = addrs_w(x2_0, live);
	let t3 = ix_on(live, t0);
	x2_8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t3, 40);
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	x2_12 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t5, 200);
	let t6 = ix_on(live, t4);
	let t7 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = splat(1u32);
	x2_16 = R([vsubq_u32(t7[0], t8[0])]);
	let mut t9 = [[0u8; 24]; 8];
	let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2_16);
	for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `consolidate_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffc0dea497817942(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd6f69c934f0972(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words1(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7: R<1> = R([vcltq_u32(x0[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t10 = splat(192u32);
			let t11: R<1> = R([vorrq_u32(t10[0], t9[0])]);
			let t12 = splat(63u32);
			let t13: R<1> = R([vandq_u32(x0[0], t12[0])]);
			let t14: R<1> = R([vorrq_u32(t0[0], t13[0])]);
			let t15: R<1> = R([vshlq_u32(t14[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t16: R<1> = R([vorrq_u32(t11[0], t15[0])]);
			let t17 = iota(x1i);
			let t18 = words1(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = R([vbslq_u32(t8[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21: R<1> = R([vcltq_u32(x0[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			if any(&t22) {
				let t23: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t24 = splat(224u32);
				let t25: R<1> = R([vorrq_u32(t24[0], t23[0])]);
				let t26: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t27 = splat(63u32);
				let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t25[0], t30[0])]);
				let t32: R<1> = R([vandq_u32(x0[0], t27[0])]);
				let t33: R<1> = R([vorrq_u32(t0[0], t32[0])]);
				let t34: R<1> = R([vshlq_u32(t33[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t35: R<1> = R([vorrq_u32(t31[0], t34[0])]);
				let t36 = iota(x1i);
				let t37 = words1(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = R([vbslq_u32(t22[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t40 = splat(240u32);
				let t41: R<1> = R([vorrq_u32(t40[0], t39[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t43 = splat(63u32);
				let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
				let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
				let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t47: R<1> = R([vorrq_u32(t41[0], t46[0])]);
				let t48: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t49: R<1> = R([vandq_u32(t48[0], t43[0])]);
				let t50: R<1> = R([vorrq_u32(t0[0], t49[0])]);
				let t51: R<1> = R([vshlq_u32(t50[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t52: R<1> = R([vorrq_u32(t47[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(x0[0], t43[0])]);
				let t54: R<1> = R([vorrq_u32(t0[0], t53[0])]);
				let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t56: R<1> = R([vorrq_u32(t52[0], t55[0])]);
				let t57 = iota(x1i);
				let t58 = words1(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = R([vbslq_u32(live[0], t59[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ukl_tg_exclusive_max`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffec020ad44bbff8(l: &Launch, lid0: u32, x0: R<1>, x1: u32, x2: u32, shared: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), x7, x8);
		let t0: R<1> = R([vcgtq_u32(x9[0], x7[0])]);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(t3[0], t0[0])]);
		{
			x7 = R([vbslq_u32(t4[0], x9[0], x7[0])]);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z1;
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			x10 = R([vbslq_u32(t8[0], t6[0], x10[0])]);
		}
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(7u32);
		let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (shared.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x7)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (shared.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17: R<1> = R([vcgtq_u32(t16[0], x10[0])]);
	let mut t18 = Z1;
	let t19: R<1> = R([vmvnq_u32(t17[0])]);
	{
		let t20 = splat(x11);
		t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
	}
	{
		t18 = R([vbslq_u32(t19[0], x10[0], t18[0])]);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 8];
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x15_0);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `runs_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifffd04008e69d207(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], x2[0], t3[0])]);
	}
	res = t3;
	return res;
}


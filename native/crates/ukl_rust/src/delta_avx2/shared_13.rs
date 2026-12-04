//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40fa696889852631(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = Z1;
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t5 = splat(1u32);
		let t6: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t6[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9: R<1> = R([vcneq_u32(x3[0], t8[0])]);
		let t10: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12 = splat(128u32);
			let t13: R<1> = R([vcltq_u32(x3[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t5[0], t14[0])]);
			}
			{
				let t17 = splat(224u32);
				let t18: R<1> = R([vcltq_u32(x3[0], t17[0])]);
				let mut t19 = Z1;
				let t20: R<1> = R([vandq_u32(t16[0], t18[0])]);
				let t21: R<1> = R([vbicq_u32(t16[0], t18[0])]);
				{
					let t22 = splat(2u32);
					t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
				}
				{
					let t23 = splat(240u32);
					let t24: R<1> = R([vcltq_u32(x3[0], t23[0])]);
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(t21[0], t24[0])]);
					let t27: R<1> = R([vbicq_u32(t21[0], t24[0])]);
					{
						let t28 = splat(3u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						let t29 = splat(4u32);
						t25 = R([vbslq_u32(t27[0], t29[0], t25[0])]);
					}
					t19 = R([vbslq_u32(t21[0], t25[0], t19[0])]);
				}
				t14 = R([vbslq_u32(t16[0], t19[0], t14[0])]);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t11[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32: R<1> = R([vcltq_u32(t31[0], x4[0])]);
				let t33: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
				let t34: R<1> = R([vandq_u32(t32[0], t33[0])]);
				t30 = R([vandq_u32(t30[0], t34[0])]);
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t36: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t36[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t40: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t39[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t40[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t41: R<1> = R([vandq_u32(t30[0], live[0])]);
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t11[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t43: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t44: R<1> = R([vandq_u32(live[0], t43[0])]);
			if any(&t44) {
				let t45 = i7d881ea48724f194(l, lid0, t44, t8, &mut (*x2));
				res = R([vbslq_u32(t44[0], t45[0], res[0])]);
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t47: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6)]);
				let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[0])]);
				let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[0])]);
				let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[0])]);
				let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[0])]);
				let t54: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[0])]);
				let t55: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t54[0])]);
				let t56 = t55;
				't57: {
					let t58: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], Z))]);
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i7d881ea48724f194(l, lid0, t58, t59, &mut (*x2));
						res = R([vbslq_u32(t58[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t58[0])]);
					}
					let t61: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(1)))]);
					if any(&t61) {
						let t62 = i7d881ea48724f194(l, lid0, t61, t8, &mut (*x2));
						res = R([vbslq_u32(t61[0], t62[0], res[0])]);
						live = R([vbicq_u32(live[0], t61[0])]);
					}
					let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(2)))]);
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i7d881ea48724f194(l, lid0, t63, t64, &mut (*x2));
						res = R([vbslq_u32(t63[0], t65[0], res[0])]);
						live = R([vbicq_u32(live[0], t63[0])]);
					}
					let t66: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(3)))]);
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i7d881ea48724f194(l, lid0, t66, t67, &mut (*x2));
						res = R([vbslq_u32(t66[0], t68[0], res[0])]);
						live = R([vbicq_u32(live[0], t66[0])]);
					}
					let t69: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(4)))]);
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i7d881ea48724f194(l, lid0, t69, t70, &mut (*x2));
						res = R([vbslq_u32(t69[0], t71[0], res[0])]);
						live = R([vbicq_u32(live[0], t69[0])]);
					}
					let t72: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(5)))]);
					if any(&t72) {
						let t73 = idd72bf3c478e7af9(l, lid0, t72, x0, &mut (*x1));
						x7 = R([vbslq_u32(t72[0], t73[0], x7[0])]);
						let t74 = splat(4294967295u32);
						let t75: R<1> = R([vceqq_u32(x7[0], t74[0])]);
						let mut t76 = Z1;
						let t77: R<1> = R([vandq_u32(t72[0], t75[0])]);
						let t78: R<1> = R([vbicq_u32(t72[0], t75[0])]);
						{
							t76 = R([vbslq_u32(t77[0], t74[0], t76[0])]);
						}
						if any(&t78) {
							let t79 = i7d881ea48724f194(l, lid0, t78, x7, &mut (*x2));
							t76 = R([vbslq_u32(t78[0], t79[0], t76[0])]);
						}
						res = R([vbslq_u32(t72[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t72[0])]);
					}
					let t80: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(6)))]);
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t82: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t80[0], t82[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t83 = i7d881ea48724f194(l, lid0, t80, t8, &mut (*x2));
						res = R([vbslq_u32(t80[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
				}
			}
		}
	}
	res
}

/// `merge_encsum_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4106665346b0c9c6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafca8c0ebc765a3d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i87ce024d2df104bb(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `wave_join_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i414d39a67fd20144(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z1; 2];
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i566f639857e32893(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 2u32);
		let t12 = splat(4294967295u32);
		let t13: R<1> = R([vceqq_u32(x13[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i556270d6317fc0ac(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i1cf46c225a00a163(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 2u32);
			let t22 = splat(536870912u32);
			let t23: R<1> = R([vorrq_u32(t22[0], x15[0])]);
			let t24 = splat64(x12 as usize as u64);
			let t25 = splat(3u32);
			let t26 = i5eb6b67aede8ef98(l, lid0, live, t24, t0, t25);
			let t27 = words1(t26);
			stj_u32(live, t23, |j| (x12 as *mut u8).add(t27[j] as usize * 1));
		}
	}
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i417e6678c131dda1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `intern_hash_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41e7de692909803d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5e0ae8cd6d6e8ce2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5e0ae8cd6d6e8ce2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fx_wants`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41f8e7476d06a35e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i421b93e78ad0d1d4(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (x0.wrapping_shl(1i64 as u32) ^ x0.wrapping_shr(63i64 as u32)) as u64;
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i421ddb3943d333f5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i1b10311cb0d47a03(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = iefd3aa7c79041492(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = iec7d8b25d6ee4b51(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = iec7d8b25d6ee4b51(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = iec7d8b25d6ee4b51(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = iec7d8b25d6ee4b51(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = iefd3aa7c79041492(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `chains_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42cdecc210658c86(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t12 = cat_w(lo(t11), Z1);
		let t13 = i33e515bd44c9eac0(l, lid0, live, arg5, 11u32, t12);
		let t14: R<1> = R([vmvnq_u32(t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = ieaa5bd40351b21de(l, lid0, live, arg0, arg2);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ie9b78c54014294ff(l, lid0, live, t16.as_ptr(), t17, x10);
		}
	}
}

/// `sk_decode_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42ce137c249ebd01(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
	let mut x5 = [0u8; 24];
	let mut x16 = [0u8; 24];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: i64 = 0;
	let mut x19: u64 = 0;
	let mut x20: i64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x5.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(x2);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(x3);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut bool).write_unaligned(1i32 != 0);
	let t0 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	if ((((t0) as u32)) != (1u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t1 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	x6 = t1 as u32;
	iea1a89895a6ffe6b(l, lid0, x0);
	let t2 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	(x0 as *mut u64).write_unaligned(t2);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t3 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
		(x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t3);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t5 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
		let t6 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), t5);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(t6 as i32);
		let t7 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	if !(((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned()) {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) == (0u32)) {
		if ((x9) > (64u64)) {
			res = 0i32 != 0;
			return res;
		}
		x10 = 0u32;
		loop {
			if !((x10 as u64) < x9) { break; }
			let t8 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t9 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), t8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t9);
			let t10 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t10 as i64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		if ((x6) == (1u32)) {
			let t12 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t13 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), t12);
			(x0.wrapping_add(24usize) as *mut i64).write_unaligned(t13);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t14 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = 0u64;
			x13 = 0u64;
			't15: loop {
				if !(x13 < x9) { break; }
				x14 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				x12 = x12.wrapping_add(x14);
				let mut t16: bool = x13 > 0u64;
				if t16 {
					t16 = x14 == 0u64;
				}
				let mut t17: bool = t16;
				if !t17 {
					t17 = x12 >= 4096u64;
				}
				if t17 {
					res = 0i32 != 0;
					return res;
				}
				x15 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				(x0.wrapping_add(2384usize).wrapping_add(x12.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x15 as u32);
				let t18 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
				(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(x15.wrapping_mul(x15)));
				let t19 = x13;
				x13 = x13.wrapping_add(1u64);
			}
			(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
		} else {
			if ((x6) == (2u32)) {
				if true { core::ptr::copy(x5.as_mut_ptr() as *const u8, (x16.as_mut_ptr() as *const u8) as *mut u8, 24); }
				x17 = 0u64;
				't20: loop {
					if !(x17 < x9) { break; }
					let t21 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					x18 = t21 as i64;
					let t22 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					let t23 = i0811a12302195364(l, lid0, splat(u32::MAX), x18);
					if !(t23) {
						res = 0i32 != 0;
						return res;
					}
					let t24 = x17;
					x17 = x17.wrapping_add(1u64);
				}
				let mut t25: bool = x9 > 1024u64;
				if !t25 {
					t25 = !((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
				}
				if t25 {
					res = 0i32 != 0;
					return res;
				}
				i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				x19 = 0u64;
				loop {
					if !(x19 < x9) { break; }
					let t26 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					x20 = t26 as i64;
					let t27 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, x20, t27);
					let t28 = x19;
					x19 = x19.wrapping_add(1u64);
				}
			} else {
				if ((x6) == (3u32)) {
					if !(x4) {
						i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
					}
					x21 = 0u64;
					x22 = 0u64;
					't29: loop {
						if !(x22 < x9) { break; }
						x23 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						x21 = x21.wrapping_add(x23);
						let mut t30: bool = x22 > 0u64;
						if t30 {
							t30 = x23 == 0u64;
						}
						let mut t31: bool = t30;
						if !t31 {
							t31 = x21 >= 8192u64;
						}
						if t31 {
							res = 0i32 != 0;
							return res;
						}
						let t32 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						(x0.wrapping_add(51536usize).wrapping_add(x21.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t32 as u32);
						let t33 = x22;
						x22 = x22.wrapping_add(1u64);
					}
					(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
					(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
				} else {
					res = 0i32 != 0;
					return res;
				}
			}
		}
	}
	let mut t34: bool = ((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
	if t34 {
		t34 = ((x5.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const u32).read_unaligned() == x3;
	}
	res = t34;
	return res;
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i432ee795c44c84ee(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vceqq_u32(x0[0], t2[0])]);
	res = R([vorrq_u32(t1[0], t3[0])]);
	return res;
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4340704f39043bdc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	res = ief41f95d6ccb89c5(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	return res;
}

/// `i128_sub`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i434faa4ceb7b98e4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
	let [mut x2_0, mut x2_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 16);
	x2_0 = splat64(a0) - t2;
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat64(a1 as u64) - t4;
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x1b as *const u8, t6, 16);
	let t8 = lt64(splat64(a0), t7);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		let t13 = Z1;
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	let t14: R<1> = R([t9[0]]);
	x2_8 = t5 - cat_w(t14, Z1);
	let mut t15 = [[0u8; 16]; 8];
	let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x2_8);
	for j in 0..8 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[8 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t15.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `sw_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i437c2f88c596cfdc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> [[u8; 104]; 8] {
	let mut x3 = [[0u8; 104]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x4_0, mut x4_8, mut x4_12] = [Z1; 8];
	let mut live = k;
	let mut res: [[u8; 104]; 8] = [[0u8; 104]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 104));
	let t3 = i0dde794b64ee3e35(l, lid0, live, x1b, x1i);
	let t4 = ix_on(live, t1);
	x4_0 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t4, 216);
	let t5 = ix_on(live, t1);
	x4_8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 216);
	let t6 = ix_on(live, t1);
	x4_12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 216);
	let t7 = iota(x1i);
	let t8 = ix_on(live, t7);
	x5 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t8, 48);
	let t9: R<1> = R([vaddq_u32(x4_0[0], x4_8[0])]);
	x6 = R([vmulq_u32(t9[0], x2[0])]);
	let t10 = i90a502af94061c4f(l, lid0, live, 320u32);
	x7 = splat(t10.wrapping_add(4194304u32));
	let t11 = splat(64u32);
	let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
	let t13 = splat(1u32);
	let t14: R<1> = R([vsubq_u32(t12[0], t13[0])]);
	x8 = R([vshlq_u32(t14[0], vdupq_n_s32(-6))]);
	let t15 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t15[j] as usize * 104));
	let t16 = splat(8u32);
	let t17: R<1> = R([vmulq_u32(t16[0], x5[0])]);
	let t18: R<1> = R([vaddq_u32(x7[0], t17[0])]);
	x7 = icf62698554079511(l, lid0, live, t18);
	let t19 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t19[j] as usize * 104));
	let t20: R<1> = R([vaddq_u32(x8[0], t13[0])]);
	let t21: R<1> = R([vmulq_u32(t16[0], t20[0])]);
	let t22: R<1> = R([vaddq_u32(x7[0], t21[0])]);
	x7 = icf62698554079511(l, lid0, live, t22);
	let t23 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t23[j] as usize * 104));
	let t24 = i395bdb0745a0efda(l, lid0, live, x5);
	let t25 = splat(16u32);
	let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
	let t27: R<1> = R([vaddq_u32(x7[0], t26[0])]);
	x7 = icf62698554079511(l, lid0, live, t27);
	let t28 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t28[j] as usize * 104));
	let t29: R<1> = R([vmulq_u32(t16[0], x6[0])]);
	let t30: R<1> = R([vaddq_u32(x7[0], t29[0])]);
	x7 = icf62698554079511(l, lid0, live, t30);
	let t31 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t31[j] as usize * 104));
	let t32 = splat(4u32);
	let t33: R<1> = R([vmulq_u32(t32[0], x6[0])]);
	let t34: R<1> = R([vaddq_u32(x7[0], t33[0])]);
	x7 = icf62698554079511(l, lid0, live, t34);
	let t35 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t35[j] as usize * 104));
	let t36: R<1> = R([vmulq_u32(t32[0], x6[0])]);
	let t37: R<1> = R([vaddq_u32(x7[0], t36[0])]);
	x7 = icf62698554079511(l, lid0, live, t37);
	let t38 = words1(t1);
	stj_u32(live, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 104));
	let t39 = i54ce8d1602b191d5(l, lid0, live, x1b, x1i);
	let t40 = words1(t1);
	stj_u32(live, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *mut u8).add(t40[j] as usize * 104));
	let t41 = ix_on(live, t7);
	let t42 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t41, 48);
	let t43 = t42 + splat64(12u64);
	let t44 = lda_u32(t43, live);
	let t45 = words1(t1);
	stj_u32(live, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t45[j] as usize * 104));
	let t46 = words1(t1);
	stj_u32(live, x4_12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *mut u8).add(t46[j] as usize * 104));
	let t47 = words1(t1);
	stj_u32(live, x4_8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t47[j] as usize * 104));
	let t48 = words1(t1);
	stj_u32(live, x4_0, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t48[j] as usize * 104));
	let t49 = splat(128u32);
	let t50: R<1> = R([vaddq_u32(x2[0], t49[0])]);
	let t51: R<1> = R([vsubq_u32(t50[0], t13[0])]);
	let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32(-7))]);
	let t53 = words1(t1);
	stj_u32(live, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t53[j] as usize * 104));
	let t54: R<1> = R([vaddq_u32(x2[0], t49[0])]);
	let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32(-7))]);
	let t56 = words1(t1);
	stj_u32(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t56[j] as usize * 104));
	let t57 = ix_on(live, t1);
	let t58 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t57, 104);
	let t59 = splat(2u32);
	let t60: R<1> = R([vceqq_u32(t58[0], t59[0])]);
	let mut t61 = Z1;
	let t62: R<1> = R([vandq_u32(live[0], t60[0])]);
	let t63: R<1> = R([vbicq_u32(live[0], t60[0])]);
	{
		let t64 = splat(4096u32);
		let t65: R<1> = R([vaddq_u32(x2[0], t64[0])]);
		let t66: R<1> = R([vsubq_u32(t65[0], t13[0])]);
		let t67: R<1> = R([vshlq_u32(t66[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
		t61 = R([vbslq_u32(t62[0], t67[0], t61[0])]);
	}
	{
		t61 = R([vbslq_u32(t63[0], t13[0], t61[0])]);
	}
	let t68 = words1(t1);
	stj_u32(live, t61, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t68[j] as usize * 104));
	let t69 = ix_on(live, t1);
	let t70 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t69, 104);
	let t71 = Z1;
	let t72: R<1> = R([vceqq_u32(t70[0], t71[0])]);
	let mut t73 = Z1;
	let t74: R<1> = R([vandq_u32(live[0], t72[0])]);
	let t75: R<1> = R([vbicq_u32(live[0], t72[0])]);
	{
		t73 = R([vbslq_u32(t74[0], t71[0], t73[0])]);
	}
	if any(&t75) {
		let t76 = ix_on(t75, t1);
		let t77 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t76, 104);
		let t78 = ix_on(t75, t1);
		let t79 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t78, 104);
		let t80: R<1> = R([vmulq_u32(t59[0], t79[0])]);
		let t81: R<1> = R([vaddq_u32(t77[0], t80[0])]);
		t73 = R([vbslq_u32(t75[0], t81[0], t73[0])]);
	}
	let t82 = words1(t1);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t82[j] as usize * 104));
	let t83 = ix_on(live, t1);
	let t84 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t83, 104);
	let t85: R<1> = R([vceqq_u32(t84[0], t59[0])]);
	let mut t86 = Z1;
	let t87: R<1> = R([vandq_u32(live[0], t85[0])]);
	let t88: R<1> = R([vbicq_u32(live[0], t85[0])]);
	if any(&t87) {
		let t89 = ix_on(t87, t1);
		let t90 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t89, 104);
		let t91: R<1> = R([vmulq_u32(t59[0], t90[0])]);
		let t92 = ix_on(t87, t1);
		let t93 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t92, 104);
		let t94: R<1> = R([vmulq_u32(t91[0], t93[0])]);
		t86 = R([vbslq_u32(t87[0], t94[0], t86[0])]);
	}
	if any(&t88) {
		let t95 = ix_on(t88, t1);
		let t96 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t95, 104);
		let t97: R<1> = R([vmulq_u32(t32[0], t96[0])]);
		let t98 = ix_on(t88, t1);
		let t99 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t98, 104);
		let t100 = splat(6u32);
		let t101: R<1> = R([vmulq_u32(t100[0], t99[0])]);
		let t102: R<1> = R([vaddq_u32(t97[0], t101[0])]);
		t86 = R([vbslq_u32(t88[0], t102[0], t86[0])]);
	}
	x9 = t86;
	let t103 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t103[j] as usize * 104));
	let t104 = ix_on(live, t1);
	let t105 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t104, 104);
	let t106 = splat(384u32);
	let t107: R<1> = R([vmulq_u32(t106[0], t105[0])]);
	let t108 = ix_on(live, t1);
	let t109 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *const u8, t108, 104);
	let t110: R<1> = R([vmulq_u32(t107[0], t109[0])]);
	let t111: R<1> = R([vaddq_u32(x7[0], t110[0])]);
	x7 = icf62698554079511(l, lid0, live, t111);
	let t112 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t112[j] as usize * 104));
	let t113 = ix_on(live, t1);
	let t114 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t113, 104);
	let t115 = splat(768u32);
	let t116: R<1> = R([vmulq_u32(t115[0], t114[0])]);
	let t117 = ix_on(live, t1);
	let t118 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t117, 104);
	let t119: R<1> = R([vmulq_u32(t116[0], t118[0])]);
	let t120: R<1> = R([vaddq_u32(x7[0], t119[0])]);
	x7 = icf62698554079511(l, lid0, live, t120);
	let t121 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t121[j] as usize * 104));
	let t122 = ix_on(live, t1);
	let t123 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t122, 104);
	let t124: R<1> = R([vmulq_u32(t49[0], t123[0])]);
	let t125 = ix_on(live, t1);
	let t126 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t125, 104);
	let t127: R<1> = R([vmulq_u32(t124[0], t126[0])]);
	let t128: R<1> = R([vaddq_u32(x7[0], t127[0])]);
	x7 = icf62698554079511(l, lid0, live, t128);
	let t129 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t129[j] as usize * 104));
	let t130 = ix_on(live, t1);
	let t131 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t130, 104);
	let t132 = splat(256u32);
	let t133: R<1> = R([vmulq_u32(t132[0], t131[0])]);
	let t134: R<1> = R([vaddq_u32(x7[0], t133[0])]);
	x7 = icf62698554079511(l, lid0, live, t134);
	let t135 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t135[j] as usize * 104));
	let t136 = ix_on(live, t1);
	let t137 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t136, 104);
	let t138: R<1> = R([vmulq_u32(t32[0], t137[0])]);
	let t139: R<1> = R([vaddq_u32(x2[0], t13[0])]);
	let t140: R<1> = R([vmulq_u32(t138[0], t139[0])]);
	let t141: R<1> = R([vaddq_u32(x7[0], t140[0])]);
	x7 = icf62698554079511(l, lid0, live, t141);
	let t142 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t142[j] as usize * 104));
	let t143 = ix_on(live, t1);
	let t144 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t143, 104);
	let t145: R<1> = R([vmulq_u32(t16[0], t144[0])]);
	let t146: R<1> = R([vmulq_u32(t145[0], x2[0])]);
	let t147: R<1> = R([vaddq_u32(x7[0], t146[0])]);
	x7 = icf62698554079511(l, lid0, live, t147);
	let t148 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t148[j] as usize * 104));
	let t149: R<1> = R([vaddq_u32(x7[0], t11[0])]);
	let t150 = splat(32u32);
	let t151: R<1> = R([vmulq_u32(t150[0], x9[0])]);
	let t152: R<1> = R([vaddq_u32(t149[0], t151[0])]);
	x7 = icf62698554079511(l, lid0, live, t152);
	let t153 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t153[j] as usize * 104));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104)) as *const [u8; 104]).read_unaligned(); } }
	return res;
}

/// `merge_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43865b7f32500065(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `delta_stopped`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43961c6d73e6846f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `cands_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43d14417e5c076d2(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [u8; 24] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: bool = false;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 24] = [0u8; 24];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = a1;
	x4 = 0u32;
	loop {
		let mut t0: bool = x3 != 4294967295u32;
		if t0 {
			t0 = x3 != a0;
		}
		if !t0 { break; }
		let t1 = iccf92246b536d40a(l, lid0, splat(u32::MAX), arg0, x3);
		let t2 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t1.as_ptr());
		x4 = x4.wrapping_add(t2);
		x3 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	let mut t3: bool = a0 == 4294967295u32;
	if !t3 {
		t3 = x3 != a0;
	}
	x2_20 = t3;
	let t4: u32;
	if x2_20 {
		let t5: u32;
		if ((x2_8) > (x2_12)) {
			t5 = x2_8;
		} else {
			t5 = x2_12;
		}
		t4 = t5;
	} else {
		t4 = x2_12.wrapping_sub(x2_8).wrapping_add(x4);
	}
	x2_16 = t4;
	let mut t6 = [0u8; 24];
	(t6.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t6.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t6.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t6.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t6.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t6.as_mut_ptr().add(20) as *mut bool).write_unaligned(x2_20);
	(t6.as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21);
	(t6.as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22);
	res = (t6.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i440ae5bbf197d76d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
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
			let t24 = ie66e47c31f67939d(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = ie6dfbb56dc12d7be(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `plan_lines_fold_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i442db4c37ffdd973(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9e3ffe6bee5b4522(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9e3ffe6bee5b4522(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_outputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i449d793e0d1585b1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i69f38b0511cbefe1(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			t26 = ie87b9e27d1fb4d24(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ibfaa0988ede7b746(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = i1400ace09a5b8fa4(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t39: R<1>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i5eb6b67aede8ef98(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = ie25ddbdbebf5c963(l, lid0, live, arg0, x2, x13, x3);
			let t49: R<2>;
			let t50 = bits(&live);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
				let mut t52 = [0u32; 16];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 16], R<2>>(t52);
			} else {
				t49 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t49;
			x16 = t32;
			let mut t56: bool = x10 == 1u32;
			if !t56 {
				t56 = x10 == 2u32;
			}
			if t56 {
				let t57: R<1>;
				let t58 = bits(&live);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t59[j]);
						t60[j] = t62;
					}
					t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
				} else {
					let t63 = splat64(x1 as usize as u64);
					t57 = iad5df55d7c5124bd(l, lid0, live, t63, x9);
				}
				x17 = t57;
				let t64: R<2>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
					let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t68 = [0u32; 16];
					let mut t69 = t65;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t71 = i1e231da4a0fd463c(l, lid0, x1, t70, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t71[0]);
						t68[8 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 16], R<2>>(t68);
				} else {
					let t72 = iota(0u32);
					let t73: R<1> = R([vmulq_u32(t72[0], vdupq_n_u32(168))]);
					let t74: R<1> = R([vmulhiq_u32(t72[0], vdupq_n_u32(168))]);
					let t75 = cat_w(lo(t73), lo(t74));
					let t76 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t75;
					let t77 = cat_w(lo(t76), hi(t76));
					t64 = ia6edcf8b6f2f322f(l, lid0, live, x1, t77, x15, x7, x8, x9);
				}
				x18 = t64;
				x19 = R([x18[0]]);
				let t78 = shr64(x18, 32u64 as u32);
				x20 = R([t78[0]]);
				let t79: R<1>;
				let t80 = bits(&live);
				if t80.count_ones() <= 2 {
					let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
					let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let mut t83 = [0u32; 8];
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t86 = ib71a3bf84a354104(l, lid0, splat(u32::MAX), t85, t81[j], t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t86[0]);
					}
					t79 = core::mem::transmute::<[u32; 8], R<1>>(t83);
				} else {
					let t87 = iota(0u32);
					let t88: R<1> = R([vmulq_u32(t87[0], vdupq_n_u32(168))]);
					let t89: R<1> = R([vmulhiq_u32(t87[0], vdupq_n_u32(168))]);
					let t90 = cat_w(lo(t88), lo(t89));
					let t91 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t90;
					let t92 = cat_w(lo(t91), hi(t91));
					t79 = ie4128d52277bfd6d(l, lid0, live, t92, x20, x19);
				}
				x21 = t79;
				let mut t93 = live;
				loop {
					let t94 = splat(4294967295u32);
					let t95: R<1> = R([vcneq_u32(x21[0], t94[0])]);
					t93 = R([vandq_u32(t93[0], t95[0])]);
					if !any(&t93) { break; }
					let t96: R<1>;
					let t97 = bits(&t93);
					if t97.count_ones() <= 2 {
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t101 = [0u32; 8];
						let mut t102 = t97;
						while t102 != 0 {
							let j = t102.trailing_zeros() as usize;
							t102 &= t102 - 1;
							let t103: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t104 = ic39340ef26c056a6(l, lid0, x1, t103, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t99[j], t100[j]);
							t101[j] = vgetq_lane_u32::<0>(t104[0]);
						}
						t96 = core::mem::transmute::<[u32; 8], R<1>>(t101);
					} else {
						let t105 = iota(0u32);
						let t106: R<1> = R([vmulq_u32(t105[0], vdupq_n_u32(168))]);
						let t107: R<1> = R([vmulhiq_u32(t105[0], vdupq_n_u32(168))]);
						let t108 = cat_w(lo(t106), lo(t107));
						let t109 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t108;
						let t110 = cat_w(lo(t109), hi(t109));
						t96 = ie18547a7c513ae79(l, lid0, t93, x1, t110, x15, x7, x8, x9, x21);
					}
					let t111: R<1> = R([vandq_u32(t93[0], t96[0])]);
					{
						let t112 = ne64(x11, splat64(0u64));
						let t113: R<1> = R([vandq_u32(t111[0], t112[0])]);
						{
							let t114: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t115 = bits(&t113);
							if t115.count_ones() <= 2 {
								let t116 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
								let t117 = core::mem::transmute::<R<1>, [u32; 8]>(t114);
								let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
								let t119 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
								let mut t120 = t115;
								while t120 != 0 {
									let j = t120.trailing_zeros() as usize;
									t120 &= t120 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t117[j], 1i32, t118[j], t119[j]);
								}
							} else {
								let t121 = splat64(x7 as usize as u64);
								let t122 = iota(x8);
								let t123 = splat(1i32 as u32);
								i69f38b0511cbefe1(l, lid0, t113, t121, t122, x11, t114, t123, x17, x21);
							}
						}
						let t124 = x16;
						x16 = R([vsubq_u32(x16[0], t111[0])]);
					}
					let t125: R<1> = R([vandq_u32(t93[0], live[0])]);
					let t126: R<1>;
					let t127 = bits(&t125);
					if t127.count_ones() <= 2 {
						let t128 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
						let t129 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t131 = [0u32; 8];
						let mut t132 = t127;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t134 = i16b06a9db8e3491d(l, lid0, splat(u32::MAX), t133, t128[j], t129[j], t130[j]);
							t131[j] = vgetq_lane_u32::<0>(t134[0]);
						}
						t126 = core::mem::transmute::<[u32; 8], R<1>>(t131);
					} else {
						let t135 = iota(0u32);
						let t136: R<1> = R([vmulq_u32(t135[0], vdupq_n_u32(168))]);
						let t137: R<1> = R([vmulhiq_u32(t135[0], vdupq_n_u32(168))]);
						let t138 = cat_w(lo(t136), lo(t137));
						let t139 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t138;
						let t140 = cat_w(lo(t139), hi(t139));
						t126 = i96c3fe8efd2f0c40(l, lid0, t125, t140, x20, x19, x21);
					}
					x21 = t126;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t141: R<2>;
					let t142 = bits(&live);
					if t142.count_ones() <= 2 {
						let t143 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t145 = [0u32; 16];
						let mut t146 = t142;
						while t146 != 0 {
							let j = t146.trailing_zeros() as usize;
							t146 &= t146 - 1;
							let t147: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t148 = i1e231da4a0fd463c(l, lid0, x1, t147, ((t143[8 + j] as u64) << 32 | t143[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t144[j]);
							t145[j] = vgetq_lane_u32::<0>(t148[0]);
							t145[8 + j] = vgetq_lane_u32::<0>(t148[1]);
						}
						t141 = core::mem::transmute::<[u32; 16], R<2>>(t145);
					} else {
						let t149 = iota(0u32);
						let t150: R<1> = R([vmulq_u32(t149[0], vdupq_n_u32(168))]);
						let t151: R<1> = R([vmulhiq_u32(t149[0], vdupq_n_u32(168))]);
						let t152 = cat_w(lo(t150), lo(t151));
						let t153 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t152;
						let t154 = cat_w(lo(t153), hi(t153));
						t141 = ia6edcf8b6f2f322f(l, lid0, live, x1, t154, x15, x7, x8, x9);
					}
					x23 = t141;
					x24 = R([x23[0]]);
					let t155 = shr64(x23, 32u64 as u32);
					x25 = R([t155[0]]);
					let t156: R<1>;
					let t157 = bits(&live);
					if t157.count_ones() <= 2 {
						let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let mut t160 = [0u32; 8];
						let mut t161 = t157;
						while t161 != 0 {
							let j = t161.trailing_zeros() as usize;
							t161 &= t161 - 1;
							let t162: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t163 = ib71a3bf84a354104(l, lid0, splat(u32::MAX), t162, t158[j], t159[j]);
							t160[j] = vgetq_lane_u32::<0>(t163[0]);
						}
						t156 = core::mem::transmute::<[u32; 8], R<1>>(t160);
					} else {
						let t164 = iota(0u32);
						let t165: R<1> = R([vmulq_u32(t164[0], vdupq_n_u32(168))]);
						let t166: R<1> = R([vmulhiq_u32(t164[0], vdupq_n_u32(168))]);
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						t156 = ie4128d52277bfd6d(l, lid0, live, t169, x25, x24);
					}
					x26 = t156;
					let mut t170 = live;
					let mut t171 = Z1;
					loop {
						let t172 = splat(4294967295u32);
						let t173: R<1> = R([vcneq_u32(x26[0], t172[0])]);
						t170 = R([vandq_u32(vbicq_u32(t170[0], t171[0]), t173[0])]);
						if !any(&t170) { break; }
						let t174: R<1>;
						let t175 = bits(&t170);
						if t175.count_ones() <= 2 {
							let t176 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
							let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
							let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
							let mut t179 = [0u32; 8];
							let mut t180 = t175;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t182 = ic39340ef26c056a6(l, lid0, x1, t181, ((t176[8 + j] as u64) << 32 | t176[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t177[j], t178[j]);
								t179[j] = vgetq_lane_u32::<0>(t182[0]);
							}
							t174 = core::mem::transmute::<[u32; 8], R<1>>(t179);
						} else {
							let t183 = iota(0u32);
							let t184: R<1> = R([vmulq_u32(t183[0], vdupq_n_u32(168))]);
							let t185: R<1> = R([vmulhiq_u32(t183[0], vdupq_n_u32(168))]);
							let t186 = cat_w(lo(t184), lo(t185));
							let t187 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t186;
							let t188 = cat_w(lo(t187), hi(t187));
							t174 = ie18547a7c513ae79(l, lid0, t170, x1, t188, x15, x7, x8, x9, x26);
						}
						let t189: R<1> = R([vandq_u32(t170[0], t174[0])]);
						if any(&t189) {
							let t190 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t189[0], t190[0], x22[0])]);
							t171 = R([vorrq_u32(t171[0], t189[0])]);
						}
						let t191: R<1> = R([vbicq_u32(vandq_u32(t170[0], live[0]), t171[0])]);
						let t192: R<1>;
						let t193 = bits(&t191);
						if t193.count_ones() <= 2 {
							let t194 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
							let t195 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
							let t196 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
							let mut t197 = [0u32; 8];
							let mut t198 = t193;
							while t198 != 0 {
								let j = t198.trailing_zeros() as usize;
								t198 &= t198 - 1;
								let t199: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t200 = i16b06a9db8e3491d(l, lid0, splat(u32::MAX), t199, t194[j], t195[j], t196[j]);
								t197[j] = vgetq_lane_u32::<0>(t200[0]);
							}
							t192 = core::mem::transmute::<[u32; 8], R<1>>(t197);
						} else {
							let t201 = iota(0u32);
							let t202: R<1> = R([vmulq_u32(t201[0], vdupq_n_u32(168))]);
							let t203: R<1> = R([vmulhiq_u32(t201[0], vdupq_n_u32(168))]);
							let t204 = cat_w(lo(t202), lo(t203));
							let t205 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t204;
							let t206 = cat_w(lo(t205), hi(t205));
							t192 = i96c3fe8efd2f0c40(l, lid0, t191, t206, x25, x24, x26);
						}
						x26 = t192;
					}
					let t207: R<1>;
					let t208 = bits(&live);
					if t208.count_ones() <= 2 {
						let t209 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t210 = [0u32; 8];
						let mut t211 = t208;
						while t211 != 0 {
							let j = t211.trailing_zeros() as usize;
							t211 &= t211 - 1;
							let t212 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t209[j]);
							t210[j] = if t212 { u32::MAX } else { 0 };
						}
						t207 = core::mem::transmute::<[u32; 8], R<1>>(t210);
					} else {
						let t213 = splat64(x1 as usize as u64);
						t207 = i9b718872bf565273(l, lid0, live, t213, x9);
					}
					let t214: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t215: R<1> = R([vshrq_n_u32::<31>(t207[0])]);
					let t216: R<1> = R([vcneq_u32(t214[0], t215[0])]);
					let mut t217 = Z1;
					let t218: R<1> = R([vandq_u32(live[0], t216[0])]);
					let t219: R<1> = R([vbicq_u32(live[0], t216[0])]);
					{
						let t220 = splat(1u32);
						t217 = R([vbslq_u32(t218[0], t220[0], t217[0])]);
					}
					{
						t217 = R([vbslq_u32(t219[0], t32[0], t217[0])]);
					}
					x16 = t217;
				} else {
					let t221: R<1>;
					let t222 = bits(&live);
					if t222.count_ones() <= 2 {
						let t223 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t224 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t225 = [0u32; 8];
						let mut t226 = t222;
						while t226 != 0 {
							let j = t226.trailing_zeros() as usize;
							t226 &= t226 - 1;
							let t227: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t228 = i107d19e7a8ca1a04(l, lid0, x1, t227, ((t223[8 + j] as u64) << 32 | t223[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t224[j]);
							t225[j] = vgetq_lane_u32::<0>(t228[0]);
						}
						t221 = core::mem::transmute::<[u32; 8], R<1>>(t225);
					} else {
						let t229 = iota(0u32);
						let t230: R<1> = R([vmulq_u32(t229[0], vdupq_n_u32(168))]);
						let t231: R<1> = R([vmulhiq_u32(t229[0], vdupq_n_u32(168))]);
						let t232 = cat_w(lo(t230), lo(t231));
						let t233 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t232;
						let t234 = cat_w(lo(t233), hi(t233));
						t221 = iee78a9761896afa0(l, lid0, live, x1, t234, x15, x7, x8, x9);
					}
					let mut t235 = Z1;
					let t236: R<1> = R([vandq_u32(live[0], t221[0])]);
					let t237: R<1> = R([vbicq_u32(live[0], t221[0])]);
					{
						let t238 = splat(1u32);
						t235 = R([vbslq_u32(t236[0], t238[0], t235[0])]);
					}
					{
						t235 = R([vbslq_u32(t237[0], t32[0], t235[0])]);
					}
					x16 = t235;
				}
				let t239 = splat(1u32);
				let t240: R<1> = R([vceqq_u32(x16[0], t239[0])]);
				let t241 = ne64(x11, splat64(0u64));
				let t242: R<1> = R([vandq_u32(t240[0], t241[0])]);
				let t243: R<1> = R([vandq_u32(live[0], t242[0])]);
				{
					let t244 = bits(&t243);
					if t244.count_ones() <= 2 {
						let t245 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let t246 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t247 = t244;
						while t247 != 0 {
							let j = t247.trailing_zeros() as usize;
							t247 &= t247 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t245[8 + j] as u64) << 32 | t245[j] as u64) as usize as *const u8, t246[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t248 = splat64(x7 as usize as u64);
						let t249 = iota(x8);
						let t250 = splat(1i32 as u32);
						let t251 = splat(4294967295u32);
						i69f38b0511cbefe1(l, lid0, t243, t248, t249, x11, x12, t250, t251, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `text_hex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6451f94dd9343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([x1[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = x1;
		x1 = R([vsubq_u32(x1[0], t7[0])]);
	}
	let t9: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			t12 = R([vandq_u32(t12[0], t13[0])]);
			if !any(&t12) { break; }
			let t14: R<1> = R([x1[0]]);
			let t15 = x0 + cat_w(t14, Z1);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17: R<1> = R([vsubq_u32(x4[0], t16[0])]);
			let t18 = splat(10u32);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t12[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t12[0], t19[0])]);
			{
				let t23: R<1> = R([vsubq_u32(x4[0], t16[0])]);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(32u32);
				let t25: R<1> = R([vorrq_u32(x4[0], t24[0])]);
				let t26 = splat(97u32);
				let t27: R<1> = R([vsubq_u32(t25[0], t26[0])]);
				let t28 = splat(6u32);
				let t29: R<1> = R([vcltq_u32(t27[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t22[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t22[0], t29[0])]);
				{
					let t33: R<1> = R([vorrq_u32(x4[0], t24[0])]);
					let t34: R<1> = R([vsubq_u32(t33[0], t26[0])]);
					let t35: R<1> = R([vaddq_u32(t34[0], t18[0])]);
					t30 = R([vbslq_u32(t31[0], t35[0], t30[0])]);
				}
				{
					let t36 = splat(16u32);
					t30 = R([vbslq_u32(t32[0], t36[0], t30[0])]);
				}
				t20 = R([vbslq_u32(t22[0], t30[0], t20[0])]);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38: R<1> = R([vceqq_u32(x5[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t12[0], t38[0])]);
			{
				let t40 = splat(4294967295u32);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			let t41: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<1> = R([x5[0]]);
				let t44 = t42 + cat_w(t43, Z1);
				x3 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t44[r], x3[r])));
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46: R<1> = R([vandq_u32(t41[0], t45[0])]);
				{
					let t47 = splat(4294967295u32);
					res = R([vbslq_u32(t46[0], t47[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
			}
			let t48: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t49 = splat(1u32);
			let t50: R<1> = R([vaddq_u32(x1[0], t49[0])]);
			let t51 = x1;
			x1 = t50;
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			let t52: R<1> = R([x3[0]]);
			res = R([vbslq_u32(live[0], t52[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6f6fa60418a4c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let mut t2 = [0u32; 8];
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_max(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `layer_serves`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44c7eb0feb761f61(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t4, 80);
	x3 = R([vcleq_u32(x2[0], t5[0])]);
	x4 = 0u32;
	let mut t6 = live;
	loop {
		let t7 = bits(&t6);
		if t7.count_ones() <= 2 {
			let mut t8 = t7;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: u64 = (t9[8 + j] as u64) << 32 | t9[j] as u64;
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t10[j];
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut x3_j: bool = t11[j] != 0;
				let mut x4_j: u32 = x4;
				loop {
					let mut t12: bool = x4_j < x2_j;
					if t12 {
						t12 = x3_j;
					}
					if !t12 { break; }
					x3_j = ((((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)) as usize as u64) as u64).wrapping_add(24u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1_j.wrapping_shr((4u32.wrapping_mul(x4_j) as u64) as u32) as u32) & 15u32);
					let t13 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t14 = words1(x3);
				t14[j] = if x3_j { u32::MAX } else { 0 };
				x3 = regs1(t14);
			}
			break;
		}
		let t15 = splat(x4);
		let t16: R<1> = R([vcltq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vandq_u32(t16[0], x3[0])]);
		t6 = R([vandq_u32(t6[0], t17[0])]);
		if !any(&t6) { break; }
		let t18 = ix_on(t6, t3);
		let t19 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
		let t20 = t19 + splat64(x4 as u64);
		let t21 = lda_u8(t20, t6);
		let t22 = shr64(x1, (4u32.wrapping_mul(x4) as u64) as u32);
		let t23: R<1> = R([t22[0]]);
		let t24 = splat(15u32);
		let t25: R<1> = R([vandq_u32(t23[0], t24[0])]);
		let t26: R<1> = R([vceqq_u32(t21[0], t25[0])]);
		x3 = R([vbslq_u32(t6[0], t26[0], x3[0])]);
		let t27: R<1> = R([vandq_u32(t6[0], live[0])]);
		let t28 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t29: R<1> = R([vandq_u32(live[0], x3[0])]);
	{
		let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t29[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], t29[0])]);
	}
	if any(&live) {
		let t31 = splat(1u32);
		let t32: R<1> = R([vceqq_u32(x2[0], t31[0])]);
		let t33 = ix_on(live, t3);
		let t34 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t33, 80);
		let t35 = ne64(t34, splat64(0u64));
		let t36: R<1> = R([vandq_u32(t32[0], t35[0])]);
		let t37 = ix_on(live, t3);
		let t38 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t37, 80);
		let t39 = splat(2u32);
		let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(t36[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		let mut t43: R<1> = t41;
		if any(&t42) {
			let t44 = ix_on(t42, t3);
			let t45 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 80);
			let t46: R<1> = R([x1[0]]);
			let t47 = splat(15u32);
			let t48: R<1> = R([vandq_u32(t46[0], t47[0])]);
			let t49: R<2>;
			let t50 = bits(&t42);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
				let mut t53 = [0u32; 16];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j]);
					let t56: u64 = t55 as usize as u64;
					t53[j] = t56 as u32;
					t53[8 + j] = (t56 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 16], R<2>>(t53);
			} else {
				t49 = i041a820f3f3153ad(l, lid0, t42, t45, t48);
			}
			let t57 = ne64(t49, splat64(0u64));
			t43 = R([vbslq_u32(t42[0], t57[0], t43[0])]);
		}
		let t58: R<1> = R([vandq_u32(live[0], t43[0])]);
		{
			let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t58[0], t59[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			x5 = 0u32;
			let t60: R<1>;
			let t61 = bits(&live);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t62[j] = t64;
				}
				t60 = core::mem::transmute::<[u32; 8], R<1>>(t62);
			} else {
				t60 = i1d154bedb7f4de09(l, lid0, live, x0b, x0i);
			}
			x6 = t60;
			let mut t65 = live;
			loop {
				let t66 = splat(x5);
				let t67: R<1> = R([vcltq_u32(t66[0], x6[0])]);
				t65 = R([vandq_u32(t65[0], t67[0])]);
				if !any(&t65) { break; }
				let t68: R<2>;
				let t69 = bits(&t65);
				if t69.count_ones() <= 2 {
					let mut t70 = [0u32; 16];
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x5);
						let t73: u64 = t72 as usize as u64;
						t70[j] = t73 as u32;
						t70[8 + j] = (t73 >> 32) as u32;
					}
					t68 = core::mem::transmute::<[u32; 16], R<2>>(t70);
				} else {
					t68 = i8c672693af5a6bcf(l, lid0, t65, x0b, x0i, x5);
				}
				x7 = t68;
				let t74 = addrs_w(x7, t65);
				let t75 = x7 + splat64(0u64);
				let t76: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(0u64 as u64 as usize));
				x8 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
				let t77 = x7 + splat64(4u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(4u64 as u64 as usize));
				x9 = ldj_u32(|j| (t78[j] as *const u8) as *const u8);
				let t79: R<1> = R([vceqq_u32(x9[0], t39[0])]);
				let t80 = splat(3u32);
				let t81: R<1> = R([vceqq_u32(x9[0], t80[0])]);
				let t82: R<1> = R([vorrq_u32(t79[0], t81[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t65[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t65[0], t82[0])]);
				{
					let t86: R<1> = R([vcgeq_u32(x8[0], x2[0])]);
					let t87: R<1> = R([vshrq_n_u32::<31>(t86[0])]);
					t83 = R([vbslq_u32(t84[0], t87[0], t83[0])]);
				}
				{
					let t88: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t89: R<1> = R([vceqq_u32(x8[0], x2[0])]);
					let t90: R<1> = R([vandq_u32(t88[0], t89[0])]);
					let t91: R<1> = R([vshrq_n_u32::<31>(t90[0])]);
					t83 = R([vbslq_u32(t85[0], t91[0], t83[0])]);
				}
				x10 = R([vtstq_u32(t83[0], t83[0])]);
				x11 = 0u32;
				let mut t92 = t65;
				loop {
					let t93 = splat(x11);
					let t94: R<1> = R([vcltq_u32(t93[0], x2[0])]);
					let t95: R<1> = R([vandq_u32(t94[0], x10[0])]);
					t92 = R([vandq_u32(t92[0], t95[0])]);
					if !any(&t92) { break; }
					let t96: R<1>;
					let t97 = bits(&t92);
					if t97.count_ones() <= 2 {
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
						let mut t99 = [0u32; 8];
						let mut t100 = t97;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t98[8 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8, x11);
							t99[j] = t101;
						}
						t96 = core::mem::transmute::<[u32; 8], R<1>>(t99);
					} else {
						let t102 = splat(x11);
						t96 = i71630803d8011a34(l, lid0, t92, x7, t102);
					}
					let t103 = shr64(x1, (4u32.wrapping_mul(x11) as u64) as u32);
					let t104: R<1> = R([t103[0]]);
					let t105 = splat(15u32);
					let t106: R<1> = R([vandq_u32(t104[0], t105[0])]);
					let t107: R<1> = R([vceqq_u32(t96[0], t106[0])]);
					x10 = R([vbslq_u32(t92[0], t107[0], x10[0])]);
					let t108: R<1> = R([vandq_u32(t92[0], live[0])]);
					let t109 = x11;
					x11 = x11.wrapping_add(1u32);
				}
				let t110: R<1> = R([vandq_u32(t65[0], x10[0])]);
				{
					let t111 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t110[0], t111[0], res[0])]);
					live = R([vbicq_u32(live[0], t110[0])]);
				}
				let t112: R<1> = R([vandq_u32(t65[0], live[0])]);
				let t113 = x5;
				x5 = x5.wrapping_add(1u32);
				t65 = R([vandq_u32(t65[0], live[0])]);
			}
			if any(&live) {
				let t114 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t114[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `delta_walk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i452c62fb3619d241(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i6f740536c8e71488(l, lid0, t1, t2, t3);
	}
}

/// `merge_xpasses_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i457c7858b0ccd4dc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `shape_ix_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45a7f71f59c91c44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)).wrapping_add(8u32).wrapping_add(x2) as u64) as usize) as *const u8).read_unaligned() as u32;
	return res;
}

/// `po_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45a8e665eb6e352d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x10] = [Z1; 3];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = Z1;
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t6, 64);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 64);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		x4 = i1a5493a2aded57ce(l, lid0, t5, x0, t7, t9, t10, t11);
		x5 = 0u32;
		let mut t12 = t5;
		loop {
			let t13 = splat(x5);
			let t14: R<1> = R([vcltq_u32(t13[0], x4[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = ix_on(t12, t0);
			let t16 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t15, 64);
			let t17 = ix_on(t12, t0);
			let t18 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 64);
			let t19 = splat64(((-1i32) as i64) as u64);
			let t20 = splat64(((-1i32) as i64) as u64);
			let t21 = splat(x5);
			x6 = i5df711292f71c72e(l, lid0, t12, x0, t16, t18, t19, t20, t21);
			let t22 = splat(4294967295u32);
			let t23: R<1> = R([vcneq_u32(x6[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t12[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26 = ix_on(t24, t0);
				let t27 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t26, 64);
				let t28 = cat_w(lo(x6), Z1);
				let t29 = ic528e7dee18a5e47(l, lid0, t24, x0, t27, t28, &mut x7);
				let t30 = splat(1u32);
				let t31: R<1> = R([vceqq_u32(t29[0], t30[0])]);
				t25 = R([vbslq_u32(t24[0], t31[0], t25[0])]);
			}
			let t32 = eq64(x7, x2);
			let t33: R<1> = R([vandq_u32(t25[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t12[0], t33[0])]);
			{
				let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t37 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
	}
	if any(&live) {
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t39, 64);
			let t41 = splat(x8);
			let t42: R<1> = R([vcltq_u32(t41[0], t40[0])]);
			t38 = R([vandq_u32(t38[0], t42[0])]);
			if !any(&t38) { break; }
			let mut t43 = Z1;
			let t44 = shr64(x3, (x8 as u64) as u32);
			let t45 = splat(1u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47 = eq64(cat_w(t46, Z1), splat64(0u64));
			let t48: R<1> = R([vandq_u32(t38[0], t47[0])]);
			if any(&t48) {
				t43 = R([vorrq_u32(t43[0], t48[0])]);
			}
			let t49: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t43[0])]);
			if any(&t49) {
				x9 = 0u32;
				let t50 = splat(x8);
				x10 = ibfa241751286abf6(l, lid0, t49, x0, x1b, x1i, t50);
				let mut t51 = t49;
				loop {
					let t52 = splat(x9);
					let t53: R<1> = R([vcltq_u32(t52[0], x10[0])]);
					t51 = R([vandq_u32(t51[0], t53[0])]);
					if !any(&t51) { break; }
					let t54 = splat(x8);
					let t55 = i7e0bbaf5e5737f20(l, lid0, t51, x0, x1b, x1i, t54, x9, &mut x11);
					let t56: R<1> = R([vceqq_u32(t55[0], t45[0])]);
					let t57 = eq64(x11, x2);
					let t58: R<1> = R([vandq_u32(t56[0], t57[0])]);
					let t59: R<1> = R([vandq_u32(t51[0], t58[0])]);
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t59[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t59[0])]);
					}
					let t61: R<1> = R([vandq_u32(t51[0], live[0])]);
					let t62 = x9;
					x9 = x9.wrapping_add(1u32);
					t51 = R([vandq_u32(t51[0], live[0])]);
				}
			}
			let t63: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t64 = x8;
			x8 = x8.wrapping_add(1u32);
			t38 = R([vandq_u32(t38[0], live[0])]);
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t65[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `extra_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45ced1c6e7bab206(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 32u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = (x0.wrapping_add((64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64) as usize) as *const u8).read_unaligned() as u32;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `po_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45e4b1f063c2657a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let t0 = splat(x2);
	x5 = ibfa241751286abf6(l, lid0, live, x0, x1b, x1i, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x5[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		x6 = splat64(0i64 as u64);
		let t4 = splat(x2);
		let t5 = i7e0bbaf5e5737f20(l, lid0, t1, x0, x1b, x1i, t4, x4, &mut x6);
		let t6 = splat(1u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8 = eq64(x6, x3);
		let t9: R<1> = R([vandq_u32(t7[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t1[0], t9[0])]);
		{
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t12: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `st_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45f0b33370fd0a0b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `order_rank_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i462f6cfce40c783d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_108;
	}
	res = t1;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i468a533547b74c1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia580efaaa6ebae1e(l, lid0, live, x0, x1);
	}
}

/// `order_open_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i468c0b5d5328f12c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46ba30499d95dd4a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i651eefa97f099607(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `probe_id`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46bbd718f10b34e1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_settled`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46ebc22fc159fcb3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<1> {
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(8 * r))));
	} else {
		let mut t2 = Z1;
		if ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			let t4 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = splat64(x0 as usize as u64);
	x5 = i5fc9e3d704c246fd(l, lid0, live, t7, t0, 4u32);
	let t8: R<1>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t9 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
		t8 = R(core::array::from_fn(|r| vld1q_u32((t9 as *const u32).add(8 * r))));
	} else {
		let mut t10 = Z1;
		if ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t11 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			let t12 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t10 = ldj_u32(|j| t11.add(j * t12) as *const u8);
		} else {
			let t13: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t14 = ix_on(live, t13);
			t10 = ld_u32(x1 as *const u8, t14, 1);
		}
		t8 = t10;
	}
	x6 = t8;
	let t15 = splat(4294967295u32);
	let t16: R<1> = R([vceqq_u32(x5[0], t15[0])]);
	let t17: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32(-3))]);
	let t18 = splat(x3);
	let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vorrq_u32(t16[0], t19[0])]);
	let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
	{
		res = R([vbslq_u32(t21[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t21[0])]);
	}
	if any(&live) {
		let t22: R<1>;
		if ((x4) == (4u32)) {
			let t23 = splat(5u32);
			let t24: R<1> = R([vceqq_u32(x6[0], t23[0])]);
			let t25 = splat(6u32);
			let t26: R<1> = R([vceqq_u32(x6[0], t25[0])]);
			let t27: R<1> = R([vorrq_u32(t24[0], t26[0])]);
			let t28 = splat(7u32);
			let t29: R<1> = R([vceqq_u32(x6[0], t28[0])]);
			let t30: R<1> = R([vorrq_u32(t27[0], t29[0])]);
			t22 = R([vshrq_n_u32::<31>(t30[0])]);
		} else {
			let t31 = Z1;
			let t32: R<1> = R([vceqq_u32(x6[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(vdupq_n_u32(if x4 == 3u32 { u32::MAX } else { 0 }), t32[0])]);
			let t34: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t35 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t34 = R(core::array::from_fn(|r| vld1q_u32((t35 as *const u32).add(8 * r))));
			} else {
				let mut t36 = Z1;
				if ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t37 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t38 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t36 = ldj_u32(|j| t37.add(j * t38) as *const u8);
				} else {
					let t39: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t40 = ix_on(live, t39);
					t36 = ld_u32(x1 as *const u8, t40, 1);
				}
				t34 = t36;
			}
			let t41: R<1> = R([vceqq_u32(t34[0], t31[0])]);
			let t42: R<1> = R([vandq_u32(t33[0], t41[0])]);
			t22 = R([vshrq_n_u32::<31>(t42[0])]);
		}
		x7 = R([vtstq_u32(t22[0], t22[0])]);
		let mut t43 = Z1;
		let t44: R<1> = R([vandq_u32(live[0], x7[0])]);
		let t45: R<1> = R([vbicq_u32(live[0], x7[0])]);
		{
			let t46: R<1> = R([vandq_u32(x5[0], vdupq_n_u32(7u32))]);
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		{
			t43 = R([vbslq_u32(t45[0], t15[0], t43[0])]);
		}
		res = R([vbslq_u32(live[0], t43[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rl_head`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i470b51067f3ebedb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = x2 == 4u32;
	}
	if t0 {
		res = i096e30986a79374c(l, lid0, live, x0, x1, 3u32);
		return res;
	}
	if ((x2) == (1u32)) {
		res = i096e30986a79374c(l, lid0, live, x0, x1, 2u32);
		return res;
	}
	let t1: u32;
	if ((x3) > (0i32)) {
		t1 = i096e30986a79374c(l, lid0, live, x0, x1, 3u32);
	} else {
		t1 = i096e30986a79374c(l, lid0, live, x0, x1, 2u32);
	}
	res = t1;
	return res;
}

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47686b8a6057fdf7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7f51195f2d5f0254(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7f51195f2d5f0254(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_slope`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i477b64830f37bf10(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: i64, x2: u32) -> i64 {
	let mut x4: bool = false;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((x2) < (2u32)) {
		res = 0i64;
		return res;
	}
	let t0 = i0c3af27f6c67a55e(l, lid0, live, x1);
	let t1 = i0c3af27f6c67a55e(l, lid0, live, x0);
	let t2 = i06f9887af9339b8b(l, lid0, live, t0.as_ptr(), t1.as_ptr());
	x3_0 = (t2.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t2.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x4 = x3_8 < 0i64;
	let t3 = i0c3af27f6c67a55e(l, lid0, live, 0i64);
	let mut t4 = [0u8; 16];
	(t4.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t4.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t5 = i06f9887af9339b8b(l, lid0, live, t3.as_ptr(), t4.as_ptr());
	let mut t6 = [0u8; 16];
	(t6.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t6.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t7 = i39424e0107048d74(l, lid0, live, x4, t5.as_ptr(), t6.as_ptr());
	x3_0 = (t7.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t7.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = x2.wrapping_sub(1u32) as u64;
	x6 = x3_0.wrapping_shl(16u64 as u32);
	x7 = x3_0.wrapping_shr(48u64 as u32);
	x8 = x7.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | x6.wrapping_shr(32u64 as u32);
	x10 = x9.checked_div(x5).unwrap_or(0);
	x8 = x9.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | (x6 & 4294967295u64);
	x11 = x10.wrapping_shl(32u64 as u32) | x9.checked_div(x5).unwrap_or(0);
	let t8: i64;
	if x4 {
		t8 = 0u64.wrapping_sub(x11) as i64;
	} else {
		t8 = x11 as i64;
	}
	res = t8;
	return res;
}

/// `po_cheaper`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47a8a42b160e4bc0(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<1>, x3: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x2[0])]);
	let t1: R<1> = R([vceqq_u32(x0[0], x2[0])]);
	let t2 = lt64(x1, x3);
	let t3: R<1> = R([vandq_u32(t1[0], t2[0])]);
	res = R([vorrq_u32(t0[0], t3[0])]);
	return res;
}


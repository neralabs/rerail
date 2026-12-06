//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_held_before`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0e10576fc7afa4b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x1 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	res = i57a0ebdc66a1f0c6(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `rel_claim_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic121fe5739a21196(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = R([vaddq_u32(x3[0], t0[0])]);
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x5[0], t1[0])]);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(20u32);
	let t5: R<1> = R([vaddq_u32(x5[0], t4[0])]);
	let t6 = ix_on(live, t5);
	x7 = ld_u32(x0 as *const u8, t6, 1);
	let t7 = splat(24u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	let t9 = splat64(x0 as usize as u64);
	x8 = i9b1c3f4b861184ea(l, lid0, live, t9, t8, 8u32);
	let t10 = splat(12u32);
	let t11: R<1> = R([vaddq_u32(x5[0], t10[0])]);
	let t12 = ix_on(live, t11);
	x9 = ld_u32(x0 as *const u8, t12, 1);
	let mut t13 = live;
	loop {
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t18 = [0u32; 16];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i0574360066bd113d(l, lid0, splat(u32::MAX), t16[j], t17[j]);
				let t21: u64 = t20;
				t18[j] = t21 as u32;
				t18[8 + j] = (t21 >> 32) as u32;
			}
			t14 = core::mem::transmute::<[u32; 16], R<2>>(t18);
		} else {
			t14 = ib50a5158d0793bd1(l, lid0, t13, x9, x6);
		}
		let t22: R<1> = R([x4[0]]);
		let t23 = lt64(t14, cat_w(t22, Z1));
		t13 = R([vandq_u32(t13[0], t23[0])]);
		if !any(&t13) { break; }
		let t24: R<2>;
		let t25 = bits(&t13);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t28 = [0u32; 16];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ib4bfce1b1ede9047(l, lid0, splat(u32::MAX), t26[j], t27[j]);
				let t31: u64 = t30;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t24 = core::mem::transmute::<[u32; 16], R<2>>(t28);
		} else {
			t24 = i75b98f2d17020c08(l, lid0, t13, x9, x6);
		}
		x10 = R([t24[0]]);
		x11 = 0u32;
		let mut t32 = t13;
		loop {
			let t33 = splat(x11);
			let t34: R<1> = R([vcltq_u32(t33[0], x7[0])]);
			t32 = R([vandq_u32(t32[0], t34[0])]);
			if !any(&t32) { break; }
			let t35 = splat(x11.wrapping_mul(776u32));
			x12 = R([vaddq_u32(x8[0], t35[0])]);
			let t36 = Z1;
			let t37: R<1> = R([vaddq_u32(x12[0], t36[0])]);
			let t38 = ix_on(t32, t37);
			let t39 = ld_u32(x0 as *const u8, t38, 1);
			x13 = R([vmulq_u32(x10[0], t39[0])]);
			let t40 = splat(16384u32);
			let t41: R<1> = R([vcgeq_u32(x13[0], t40[0])]);
			let mut t42 = Z1;
			let t43: R<1> = R([vandq_u32(t32[0], t41[0])]);
			let t44: R<1> = R([vbicq_u32(t32[0], t41[0])]);
			{
				t42 = R([vbslq_u32(t43[0], t40[0], t42[0])]);
			}
			{
				let t45 = splat(64u32);
				t42 = R([vbslq_u32(t44[0], t45[0], t42[0])]);
			}
			x14 = i54fb8c1b97ac96db(l, lid0, t32, arg5, x2, x13, t42);
			let t46 = splat(4294967295u32);
			let t47: R<1> = R([vceqq_u32(x14[0], t46[0])]);
			let t48: R<1> = R([vandq_u32(t32[0], t47[0])]);
			{
				let t49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t48[0], t49[0], res[0])]);
				live = R([vbicq_u32(live[0], t48[0])]);
			}
			let t50: R<1> = R([vandq_u32(t32[0], live[0])]);
			if any(&t50) {
				let t51: R<1> = R([x14[0]]);
				let t52: R<1> = R([x12[0]]);
				let t53 = cat_w(t51, Z1) - cat_w(t52, Z1);
				let t54: R<1> = R([vaddq_u32(x12[0], t1[0])]);
				let t55: R<1> = R([vmulq_u32(t1[0], x9[0])]);
				let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
				let t57 = words1(t56);
				stj_u64(t50, t53, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
			}
			let t58: R<1> = R([vandq_u32(t32[0], live[0])]);
			let t59 = x11;
			x11 = x11.wrapping_add(1u32);
			t32 = R([vandq_u32(t32[0], live[0])]);
		}
		let t60: R<1> = R([vandq_u32(t13[0], live[0])]);
		if any(&t60) {
			let t61 = splat(1u32);
			let t62: R<1> = R([vaddq_u32(x9[0], t61[0])]);
			let t63: R<1> = R([vaddq_u32(x5[0], t10[0])]);
			let t64 = words1(t63);
			stj_u32(t60, t62, |j| (x0 as *mut u8).add(t64[j] as usize * 1));
			let t65: R<1> = R([vaddq_u32(x9[0], t61[0])]);
			let t66: R<2>;
			let t67 = bits(&t60);
			if t67.count_ones() <= 2 {
				let t68 = core::mem::transmute::<R<1>, [u32; 8]>(t65);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i0574360066bd113d(l, lid0, splat(u32::MAX), t68[j], t69[j]);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = core::mem::transmute::<[u32; 16], R<2>>(t70);
			} else {
				t66 = ib50a5158d0793bd1(l, lid0, t60, t65, x6);
			}
			let t74: R<1> = R([t66[0]]);
			let t75 = splat(4u32);
			let t76: R<1> = R([vaddq_u32(x5[0], t75[0])]);
			let t77 = words1(t76);
			stj_u32(t60, t74, |j| (x0 as *mut u8).add(t77[j] as usize * 1));
		}
		let t78: R<1> = R([vandq_u32(t13[0], live[0])]);
		let t79 = splat(1u32);
		let t80: R<1> = R([vaddq_u32(x9[0], t79[0])]);
		let t81 = x9;
		x9 = t80;
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t82 = Z1;
		let t83: R<1> = R([vaddq_u32(x5[0], t82[0])]);
		let t84 = ix_on(live, t83);
		let t85 = ld_u32(x0 as *const u8, t84, 1);
		let t86: R<1> = R([vaddq_u32(t85[0], x4[0])]);
		let t87 = words1(t83);
		stj_u32(live, t86, |j| (x0 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t88[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1436fe7db4e6b6f(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = i69a44e433973f62c(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 31])), x2);
	let t1 = (*x0)[1];
	let t2 = i69a44e433973f62c(l, lid0, live, t1, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 31])), x1);
	let t3: R<1> = R([vcltq_u32(x3[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x3[0], t4[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t4 = R([vbslq_u32(t6[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `wv_claimant`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic14d25d1b3e39352(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<1> {
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 3u32);
	let mut t1 = splat(if (x6.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned().wrapping_shr(28u32 as u32) != 6u32 { u32::MAX } else { 0 });
	if !(((((x6.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()).wrapping_shr((28u32) as u32)) != (6u32))) {
		let t2 = i335ddd22ba69a4e6(l, lid0, live, x1, x4, x6, x8, x9);
		let t3 = splat(4294967295u32);
		t1 = R([vceqq_u32(t2[0], t3[0])]);
	}
	let t4: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t5 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x8, 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 0u32);
			t6 = splat(t11);
		}
		let t12 = ix_on(live, t6);
		let t13 = ld_u32(x6 as *const u8, t12, 1);
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x1, t16[j], x9);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x1 as usize as u64);
			let t21 = splat(x9);
			t14 = ibc0c30cbf3bd0e8e(l, lid0, live, t20, t13, t21);
		}
		x11 = t14;
		let t22: R<1>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let mut t24 = [0u32; 8];
			let mut t25 = t23;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i08d587eb04dd3d78(l, lid0, splat(u32::MAX), x1, x4, x6, x8, x9, x10);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t22 = i08d587eb04dd3d78(l, lid0, live, x1, x4, x6, x8, x9, x10);
		}
		let t27 = splat(x8);
		x12 = i9d5bf1672bbd4171(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t27, x11, t22, x9, x10);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vcneq_u32(x12[0], t28[0])]);
		let t30 = splat(4u32);
		let t31: R<1> = R([vmulq_u32(t30[0], x12[0])]);
		let t32 = Z1;
		let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
		let t34: R<1> = R([vmulq_u32(t30[0], t33[0])]);
		let t35 = splat(384u32);
		let t36: R<1> = R([vaddq_u32(t35[0], t34[0])]);
		let t37 = ix_on(live, t36);
		let t38 = ld_u32(x7 as *const u8, t37, 1);
		let t39 = splat(x8.wrapping_add(1u32));
		let t40: R<1> = R([vceqq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(t29[0], t40[0])]);
		let mut t42 = Z1;
		let t43: R<1> = R([vandq_u32(live[0], t41[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], t41[0])]);
		{
			t42 = R([vbslq_u32(t43[0], x12[0], t42[0])]);
		}
		{
			t42 = R([vbslq_u32(t44[0], t28[0], t42[0])]);
		}
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_source_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic15986c5605d588b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib8ac136404b55f68(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib8ac136404b55f68(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `scan_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic171945e7a3207a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, mut x4: R<1>) -> [[u8; 32]; 8] {
	let mut x12 = [[0u8; 56]; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x5_26: u16 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20, mut x5_24, mut x5_25, mut x5_28] = [Z1; 13];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	x5_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x5_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x5_28 = t0;
	let t1: R<1> = R([vcltq_u32(x4[0], x3[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ia6b5768d1d484c62(l, lid0, t2, (x0.wrapping_add(24usize) as *const *const u8).read_unaligned(), x4);
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 24);
		x5_0 = R([vbslq_u32(t2[0], t6[0], x5_0[0])]);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t7, 24);
		x5_4 = R([vbslq_u32(t2[0], t8[0], x5_4[0])]);
		let t9 = ix_on(t2, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		x5_8 = R([vbslq_u32(t2[0], t10[0], x5_8[0])]);
		let t11 = ix_on(t2, t4);
		let t12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t11, 24);
		x5_12 = R([vbslq_u32(t2[0], t12[0], x5_12[0])]);
		let t13 = ix_on(t2, t4);
		let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t13, 24);
		x5_16 = R([vbslq_u32(t2[0], t14[0], x5_16[0])]);
		let t15 = ix_on(t2, t4);
		let t16 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(20) as *const u8, t15, 24);
		x5_20 = R([vbslq_u32(t2[0], t16[0], x5_20[0])]);
		let mut t17 = [[0u8; 32]; 8];
		let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
		let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
		let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
		let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
		let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
		let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
		let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
		let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
		for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t18[j]); (t17[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t17[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t22[j]); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t23[j]); (t17[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t24[j] != 0); (t17[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t25[j] != 0); (t17[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t17[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t26[j]); }
		let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
		for j in 0..8 { if t27[j] != 0 { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = R([vsubq_u32(x4[0], x3[0])]);
		x6 = (x2.wrapping_add(320usize) as *const u32).read_unaligned();
		x7 = (x2.wrapping_add(324usize) as *const u32).read_unaligned();
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x4[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = i6e79adbd32c800ab(l, lid0, t30, x2, 328u32, 328u32.wrapping_add(x6));
			let t32 = splat((t31.as_ptr() as *const u32).read_unaligned());
			x5_0 = R([vbslq_u32(t30[0], t32[0], x5_0[0])]);
			let t33 = splat((t31.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x5_4 = R([vbslq_u32(t30[0], t33[0], x5_4[0])]);
			let t34 = splat((t31.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x5_8 = R([vbslq_u32(t30[0], t34[0], x5_8[0])]);
			let t35 = splat((t31.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x5_12 = R([vbslq_u32(t30[0], t35[0], x5_12[0])]);
			let t36 = splat((t31.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x5_16 = R([vbslq_u32(t30[0], t36[0], x5_16[0])]);
			let t37 = splat((t31.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x5_20 = R([vbslq_u32(t30[0], t37[0], x5_20[0])]);
			let t38 = splat(320u32);
			x5_28 = R([vbslq_u32(t30[0], t38[0], x5_28[0])]);
			let mut t39 = [[0u8; 32]; 8];
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
			let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
			let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
			for j in 0..8 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); (t39[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t42[j]); (t39[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t43[j]); (t39[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t44[j]); (t39[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t45[j]); (t39[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t46[j] != 0); (t39[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t47[j] != 0); (t39[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t39[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t48[j]); }
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
			for j in 0..8 { if t49[j] != 0 { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t50 = splat(1u32);
			let t51: R<1> = R([vceqq_u32(x4[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			if any(&t52) {
				let t53 = i6e79adbd32c800ab(l, lid0, t52, x2, 328u32.wrapping_add(x6), 328u32.wrapping_add(x6).wrapping_add(x7));
				let t54 = splat((t53.as_ptr() as *const u32).read_unaligned());
				x5_0 = R([vbslq_u32(t52[0], t54[0], x5_0[0])]);
				let t55 = splat((t53.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x5_4 = R([vbslq_u32(t52[0], t55[0], x5_4[0])]);
				let t56 = splat((t53.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x5_8 = R([vbslq_u32(t52[0], t56[0], x5_8[0])]);
				let t57 = splat((t53.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x5_12 = R([vbslq_u32(t52[0], t57[0], x5_12[0])]);
				let t58 = splat((t53.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x5_16 = R([vbslq_u32(t52[0], t58[0], x5_16[0])]);
				let t59 = splat((t53.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x5_20 = R([vbslq_u32(t52[0], t59[0], x5_20[0])]);
				let t60 = splat(324u32);
				x5_28 = R([vbslq_u32(t52[0], t60[0], x5_28[0])]);
				let mut t61 = [[0u8; 32]; 8];
				let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
				let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
				let t70 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
				for j in 0..8 { (t61[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t62[j]); (t61[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t61[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t66[j]); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t67[j]); (t61[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t68[j] != 0); (t61[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t69[j] != 0); (t61[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t61[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t70[j]); }
				let t71 = core::mem::transmute::<R<1>, [u32; 8]>(t52);
				for j in 0..8 { if t71[j] != 0 { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				let t72 = splat(2u32);
				let t73: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				x8 = R([vshlq_u32(t73[0], vdupq_n_s32(-1))]);
				let t74: R<2>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut t77 = [0u32; 16];
					let mut t78 = t75;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, t76[j]);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<2>>(t77);
				} else {
					let t81 = splat64(x0 as usize as u64);
					t74 = ie94bf0d23aeb4259(l, lid0, live, t81, x8);
				}
				x9 = R([t74[0]]);
				let t82: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				let t83: R<1> = R([vandq_u32(t82[0], vdupq_n_u32(1u32))]);
				let t84 = splat(4u32);
				let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
				let t86: R<1> = R([vaddq_u32(x9[0], t85[0])]);
				let t87 = ix_on(live, t86);
				x10 = ld_u32(x1 as *const u8, t87, 1);
				let t88: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				let t89: R<1> = R([vandq_u32(t88[0], vdupq_n_u32(1u32))]);
				x11 = R([vceqq_u32(t89[0], t50[0])]);
				let mut t90 = Z1;
				let t91: R<1> = R([vandq_u32(live[0], x11[0])]);
				let t92: R<1> = R([vbicq_u32(live[0], x11[0])]);
				{
					t90 = R([vbslq_u32(t91[0], t84[0], t90[0])]);
				}
				{
					t90 = R([vbslq_u32(t92[0], t28[0], t90[0])]);
				}
				x5_28 = R([vaddq_u32(x9[0], t90[0])]);
				let mut t93 = Z1;
				let t94: R<1> = R([vandq_u32(live[0], x11[0])]);
				let t95: R<1> = R([vbicq_u32(live[0], x11[0])]);
				{
					let t96: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					let t97: R<1> = R([vshrq_n_u32::<31>(t96[0])]);
					t93 = R([vbslq_u32(t94[0], t97[0], t93[0])]);
				}
				{
					let t98: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					let t99 = splat(4294967294u32);
					let t100: R<1> = R([vceqq_u32(x10[0], t99[0])]);
					let t101: R<1> = R([vorrq_u32(t98[0], t100[0])]);
					let t102: R<1> = R([vshrq_n_u32::<31>(t101[0])]);
					t93 = R([vbslq_u32(t95[0], t102[0], t93[0])]);
				}
				x5_24 = R([vtstq_u32(t93[0], t93[0])]);
				let t103: R<1> = R([vmvnq_u32(x5_24[0])]);
				let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
				if any(&t104) {
					let t105 = i6e79adbd32c800ab(l, lid0, t104, x1, 0u32, 0u32);
					let t106 = splat((t105.as_ptr() as *const u32).read_unaligned());
					x5_0 = R([vbslq_u32(t104[0], t106[0], x5_0[0])]);
					let t107 = splat((t105.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x5_4 = R([vbslq_u32(t104[0], t107[0], x5_4[0])]);
					let t108 = splat((t105.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x5_8 = R([vbslq_u32(t104[0], t108[0], x5_8[0])]);
					let t109 = splat((t105.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x5_12 = R([vbslq_u32(t104[0], t109[0], x5_12[0])]);
					let t110 = splat((t105.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x5_16 = R([vbslq_u32(t104[0], t110[0], x5_16[0])]);
					let t111 = splat((t105.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x5_20 = R([vbslq_u32(t104[0], t111[0], x5_20[0])]);
					let mut t112 = [[0u8; 32]; 8];
					let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
					let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
					let t115 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
					let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
					let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
					let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
					let t119 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
					let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
					let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
					for j in 0..8 { (t112[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t113[j]); (t112[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t114[j]); (t112[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t115[j]); (t112[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t116[j]); (t112[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t119[j] != 0); (t112[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t120[j] != 0); (t112[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t112[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t121[j]); }
					let t122 = core::mem::transmute::<R<1>, [u32; 8]>(t104);
					for j in 0..8 { if t122[j] != 0 { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], t104[0])]);
				}
				if any(&live) {
					let t123 = i02c6446cafed1c2e(l, lid0, live, x0, x8);
					let t124 = core::mem::transmute::<R<1>, [u32; 8]>(live);
					for j in 0..8 { if t124[j] != 0 { core::ptr::copy(((t123.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t125 = Z1;
					let t126: R<1> = R([vandq_u32(live[0], x11[0])]);
					let t127: R<1> = R([vbicq_u32(live[0], x11[0])]);
					if any(&t126) {
						let t128 = iota(0u32);
						let t129 = ix_on(t126, t128);
						let t130 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t129, 56);
						t125 = R([vbslq_u32(t126[0], t130[0], t125[0])]);
					}
					if any(&t127) {
						let t131 = iota(0u32);
						let t132 = ix_on(t127, t131);
						let t133 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t132, 56);
						t125 = R([vbslq_u32(t127[0], t133[0], t125[0])]);
					}
					x5_24 = R([vtstq_u32(t125[0], t125[0])]);
					let t134: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					x5_25 = R([vorrq_u32(x11[0], t134[0])]);
					let mut t135 = Z2;
					let t136: R<1> = R([vandq_u32(live[0], x11[0])]);
					let t137: R<1> = R([vbicq_u32(live[0], x11[0])]);
					{
						let t138 = iota(0u32);
						let t139: R<1> = R([vmulq_u32(t138[0], vdupq_n_u32(56))]);
						let t140: R<1> = R([vmulhiq_u32(t138[0], vdupq_n_u32(56))]);
						let t141 = cat_w(lo(t139), lo(t140));
						let t142 = splat64((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t141;
						let t143 = cat_w(lo(t142), hi(t142));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t136[0], t143[r], t135[r])));
					}
					{
						let t144 = iota(0u32);
						let t145: R<1> = R([vmulq_u32(t144[0], vdupq_n_u32(56))]);
						let t146: R<1> = R([vmulhiq_u32(t144[0], vdupq_n_u32(56))]);
						let t147 = cat_w(lo(t145), lo(t146));
						let t148 = splat64((x12.as_mut_ptr() as *const u8) as usize as u64) + t147;
						let t149 = cat_w(lo(t148), hi(t148));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t137[0], t149[r], t135[r])));
					}
					x5_0 = lda_u32(t135, live);
					let t150 = t135 + splat64(4u64);
					x5_4 = lda_u32(t150, live);
					let t151 = t135 + splat64(8u64);
					x5_8 = lda_u32(t151, live);
					let t152 = t135 + splat64(12u64);
					x5_12 = lda_u32(t152, live);
					let t153 = t135 + splat64(16u64);
					x5_16 = lda_u32(t153, live);
					let t154 = t135 + splat64(20u64);
					x5_20 = lda_u32(t154, live);
					let mut t155 = [[0u8; 32]; 8];
					let t156 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
					let t157 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
					let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x5_8);
					let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x5_12);
					let t160 = core::mem::transmute::<R<1>, [u32; 8]>(x5_16);
					let t161 = core::mem::transmute::<R<1>, [u32; 8]>(x5_20);
					let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x5_24);
					let t163 = core::mem::transmute::<R<1>, [u32; 8]>(x5_25);
					let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x5_28);
					for j in 0..8 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t162[j] != 0); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t163[j] != 0); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t164[j]); }
					let t165 = core::mem::transmute::<R<1>, [u32; 8]>(live);
					for j in 0..8 { if t165[j] != 0 { res[j] = (((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `probe_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic183f778fabe75b0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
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
			let mut t4: bool = (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 3u32;
			if t4 {
				t4 = (x0.wrapping_add(160usize) as *const u32).read_unaligned() != 0u32;
			}
			let t5 = splat(if t4 { u32::MAX } else { 0 });
			t3 = R([vandq_u32(t3[0], t5[0])]);
			if !any(&t3) { break; }
			let mut t6 = Z1;
			x1 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_sub(1u32));
			let t7 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
			x2 = R([vaddq_u32(t7[0], x1[0])]);
			let t8 = splat(4u32);
			let t9: R<1> = R([vmulq_u32(t8[0], x1[0])]);
			let t10 = ix_on(t3, t9);
			let t11 = ld_u32((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(176usize) as *const u64).read_unaligned() as usize as *const u8) as usize) as *const u8, t10, 1);
			let t12 = bits(&t3);
			if t12 != 0 {
			    let j = 31 - t12.leading_zeros() as usize;
			    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
			let t13 = splat64(x0 as usize as u64);
			let t14 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t15 = idfc4a587615c9eb8(l, lid0, t3, t13, x0.wrapping_add(16usize), x2, t14);
			let t16 = splat(0i32 as u32);
			let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vbicq_u32(t3[0], t17[0])]);
			let mut t19: R<1> = t17;
			if any(&t18) {
				let t20 = splat64(x0 as usize as u64);
				let t21 = i0ee28b01b0571164(l, lid0, t18, t20, x0.wrapping_add(16usize), x2);
				t19 = R([vbslq_u32(t18[0], t21[0], t19[0])]);
			}
			let t22: R<1> = R([vandq_u32(t3[0], t19[0])]);
			if any(&t22) {
				t6 = R([vorrq_u32(t6[0], t22[0])]);
			}
			let t23: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
			if any(&t23) {
				let t24 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
				let t26 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
				let t27 = i38c2d08b0ae806f5(l, lid0, t23, t24, t25, t26, x0.wrapping_add(16usize), x2);
				let t28: R<1> = R([vandq_u32(t23[0], t27[0])]);
				if any(&t28) {
					let t29: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					id89a55d56a59255f(l, lid0, t28, t29, 1u32);
					res = R([vbslq_u32(t28[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t28[0])]);
				}
				let t30: R<1> = R([vbicq_u32(vandq_u32(t23[0], live[0]), t6[0])]);
				if any(&t30) {
					let t31: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					i79a4f6a8f7e73c5f(l, lid0, t30, t31, 1u32);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t32) {
			let mut t33 = t32;
			loop {
				let t34 = splat(if (x0.wrapping_add(160usize) as *const u32).read_unaligned() < (x0.wrapping_add(164usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t33 = R([vandq_u32(t33[0], t34[0])]);
				if !any(&t33) { break; }
				let mut t35 = Z1;
				let t36: R<1>;
				if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (1u32)) {
					let t37: R<1>;
					let t38 = bits(&t33);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 8];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t39[j] = t41;
						}
						t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
					} else {
						let t42 = i865fa900732b7e2f(l, lid0, t33, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
						t37 = splat(t42);
					}
					t36 = t37;
				} else {
					let t43: R<1>;
					if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (4u32)) {
						let t44: R<1>;
						let t45 = bits(&t33);
						if t45.count_ones() <= 2 {
							let mut t46 = [0u32; 8];
							let mut t47 = t45;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t46[j] = t48;
							}
							t44 = core::mem::transmute::<[u32; 8], R<1>>(t46);
						} else {
							let t49 = i46bbd718f10b34e1(l, lid0, t33, x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t44 = splat(t49);
						}
						t43 = t44;
					} else {
						let t50: R<1>;
						if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (5u32)) {
							let t51: R<2>;
							let t52 = bits(&t33);
							if t52.count_ones() <= 2 {
								let mut t53 = [0u32; 16];
								let mut t54 = t52;
								while t54 != 0 {
									let j = t54.trailing_zeros() as usize;
									t54 &= t54 - 1;
									let t55: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
									let t56 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), t55, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
									let t57: u64 = t56 as u64;
									t53[j] = t57 as u32;
									t53[8 + j] = (t57 >> 32) as u32;
								}
								t51 = core::mem::transmute::<[u32; 16], R<2>>(t53);
							} else {
								let t58: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
								let t59 = i69b7e33750a67faf(l, lid0, t33, t58, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t51 = splat64(t59 as u64);
							}
							let t60: R<1> = R([t51[0]]);
							let t61 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
							t50 = R([vaddq_u32(t61[0], t60[0])]);
						} else {
							t50 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
						}
						t43 = t50;
					}
					t36 = t43;
				}
				x3 = t36;
				let t62 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
				if any(&t33) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_add(1u32)); }
				let t63 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
				let t64: R<1> = R([vcltq_u32(x3[0], t63[0])]);
				let t65 = splat((x0.wrapping_add(16usize).wrapping_add(48usize) as *const u32).read_unaligned());
				let t66: R<1> = R([vcgeq_u32(x3[0], t65[0])]);
				let t67: R<1> = R([vorrq_u32(t64[0], t66[0])]);
				let t68: R<1> = R([vandq_u32(t33[0], t67[0])]);
				if any(&t68) {
					t35 = R([vorrq_u32(t35[0], t68[0])]);
				}
				let t69: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t35[0])]);
				if any(&t69) {
					let mut t70 = splat(if (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if ((((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (0u32))) {
						let t71 = splat64(x0 as usize as u64);
						let t72 = splat((x0.wrapping_add(168usize) as *const u32).read_unaligned());
						let t73 = idfc4a587615c9eb8(l, lid0, t69, t71, x0.wrapping_add(16usize), x3, t72);
						let t74 = splat(0i32 as u32);
						t70 = R([vcneq_u32(t73[0], t74[0])]);
					}
					let t75: R<1> = R([vandq_u32(t69[0], t70[0])]);
					if any(&t75) {
						if any(&t75) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(164usize) as *const u32).read_unaligned()); }
						t35 = R([vorrq_u32(t35[0], t75[0])]);
					}
					let t76: R<1> = R([vbicq_u32(vandq_u32(t69[0], live[0]), t35[0])]);
					if any(&t76) {
						let t77 = splat64(x0 as usize as u64);
						let t78 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t79 = idfc4a587615c9eb8(l, lid0, t76, t77, x0.wrapping_add(16usize), x3, t78);
						let t80 = splat(0i32 as u32);
						let t81: R<1> = R([vcneq_u32(t79[0], t80[0])]);
						let t82: R<1> = R([vbicq_u32(t76[0], t81[0])]);
						let mut t83: R<1> = t81;
						if any(&t82) {
							let t84 = splat64(x0 as usize as u64);
							let t85 = i0ee28b01b0571164(l, lid0, t82, t84, x0.wrapping_add(16usize), x3);
							t83 = R([vbslq_u32(t82[0], t85[0], t83[0])]);
						}
						let t86: R<1> = R([vandq_u32(t76[0], t83[0])]);
						if any(&t86) {
							let t87: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
							id89a55d56a59255f(l, lid0, t86, t87, 1u32);
							t35 = R([vorrq_u32(t35[0], t86[0])]);
						}
						let t88: R<1> = R([vbicq_u32(vandq_u32(t76[0], live[0]), t35[0])]);
						if any(&t88) {
							let t89 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
							let t90 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
							let t91 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
							let t92 = i38c2d08b0ae806f5(l, lid0, t88, t89, t90, t91, x0.wrapping_add(16usize), x3);
							let t93: R<1> = R([vandq_u32(t88[0], t92[0])]);
							if any(&t93) {
								let t94: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								id89a55d56a59255f(l, lid0, t93, t94, 1u32);
								res = R([vbslq_u32(t93[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t93[0])]);
							}
							let t95: R<1> = R([vbicq_u32(vandq_u32(t88[0], live[0]), t35[0])]);
							if any(&t95) {
								let t96: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								i79a4f6a8f7e73c5f(l, lid0, t95, t96, 1u32);
							}
						}
					}
				}
				t33 = R([vandq_u32(t33[0], live[0])]);
			}
			let t97: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t2[0])]);
			if any(&t97) {
				if (((x0.wrapping_add(148usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					let t98 = splat(4294967295u32);
					res = R([vbslq_u32(t97[0], t98[0], res[0])]);
					live = R([vbicq_u32(live[0], t97[0])]);
				}
				let t99: R<1> = R([vbicq_u32(vandq_u32(t97[0], live[0]), t2[0])]);
				if any(&t99) {
					ib021682f9b182ec4(l, lid0, t99, x0, (x0.wrapping_add(148usize) as *const u32).read_unaligned());
				}
			}
		}
		let t100: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `wv_xv`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic19d3054efcbc3c6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<1> = R([x3[0]]);
	let t5 = t3 + cat_w(t4, Z1);
	let t6 = lda_u32(t5, live);
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10 = ix_on(t9, t1);
		let t11 = ld_u64(x0b as *const u8, t10, 120);
		let t12 = ix_on(t9, t1);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t9, t1);
		let t15 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t14, 120);
		let t16 = ix_on(t9, t1);
		let t17 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t16, 120);
		let t18 = ix_on(t9, t1);
		let t19 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t18, 120);
		let t20: R<1>;
		let t21 = bits(&t9);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i88d618e5f0d8cef2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			t20 = if2be57f46fa6b2d9(l, lid0, t9, x0b, x0i, x2);
		}
		let t25 = ica9710b0a36b9977(l, lid0, t9, t11, t13, t15, t17, t19, t20);
		res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t25[r], res[r])));
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t26 = ie232e1752731a2fa(l, lid0, live, x0b, x0i, x3);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t26[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `intern_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1abf1badf47cabd(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = if4f8b1f886891105(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		icfec4711ccae5f52(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 56u32, x4.wrapping_add(x3));
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 40u32, x5.wrapping_add(x6));
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 32u32, x2.wrapping_add(x3));
}

/// `state_has`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d1fc70cf17ddac(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i4c94d58bc34f72eb(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = R([vcneq_u32(t0[0], t1[0])]);
	return res;
}

/// `wv_writes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1ed42fd1b467e8a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x0[0], t0[0])]);
	let t2 = splat(4294967294u32);
	let t3: R<1> = R([vcneq_u32(x0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t1[0], t3[0])]);
	let t5 = splat(4294967293u32);
	let t6: R<1> = R([vcneq_u32(x0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
	let t8 = splat(4294967292u32);
	let t9: R<1> = R([vcneq_u32(x0[0], t8[0])]);
	res = R([vandq_u32(t7[0], t9[0])]);
	return res;
}

/// `ord_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2162f4df4cdfd21(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [u8; 144] {
	let mut x5 = [0u8; 144];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 144] = [0u8; 144];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	x4 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t0 = iccf92246b536d40a(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 80); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(x3_8);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t1: u32;
		if ((x6) < (x3_8)) {
			t1 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t1 = 0u32;
		}
		((x5.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(x3_12);
	let t3 = ie7fef533ff36bfe2(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut bool).write_unaligned(t3 != 4294967295u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x5.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned()));
	((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(384u32.wrapping_add((x4.wrapping_add(352usize) as *const u64).read_unaligned() as u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(32u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)));
	((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned())));
	((x5.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned().wrapping_add(16u32));
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 144]).read_unaligned();
	return res;
}

/// `ic_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic222c997abfacc75(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `wave_gate_gate_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic231b790186eee6d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_lang_fns_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic23796f2525c91f5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = 336u32.wrapping_add(4u32.wrapping_mul(x1));
	res = x3.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x2.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(3u32) & (!3u32);
	return res;
}

/// `atoms_append`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic26131c7e7afed9b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x6, mut x10, mut x11, mut x12] = [Z1; 4];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = ib4824771414547f4(l, lid0, live, x0, 40u32);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = idd064f70cb3cdea1(l, lid0, live, x1);
	x7 = ib4824771414547f4(l, lid0, live, x0, 56u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 16u32);
	let mut t1 = splat(if x3 >= t0 { u32::MAX } else { 0 });
	if !(((x3) >= (t0))) {
		let t2 = splat(x4);
		let t3: R<1> = R([vaddq_u32(t2[0], x6[0])]);
		let t4 = ib4824771414547f4(l, lid0, live, x0, 24u32);
		let t5 = splat(t4);
		t1 = R([vcgtq_u32(t3[0], t5[0])]);
	}
	let t6 = splat(if x7 >= x5.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32) { u32::MAX } else { 0 });
	let t7: R<1> = R([vorrq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], live[0])]);
	if any(&t8) {
		res = 4294967295u32;
		return res;
	}
	let t9 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	x8 = t9.wrapping_add(x3);
	let t10 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	x9 = t10.wrapping_add(x4);
	x10 = splat(a0);
	let mut t11 = live;
	loop {
		let t12 = idc7d0578fbe271c7(l, lid0, t11, x1, &mut x10, &mut x11);
		x12 = t12;
		let t13 = Z1;
		let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vcneq_u32(x12[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
		t11 = R([vandq_u32(t11[0], t17[0])]);
		if !any(&t11) { break; }
		x13 = 0u32;
		loop {
			let t18 = splat(x13);
			let t19: R<1> = R([vcltq_u32(t18[0], x12[0])]);
			let t20: R<1> = R([vandq_u32(t19[0], t11[0])]);
			if !any(&t20) { break; }
			let t21: R<1> = R([vshlq_u32(x11[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x13) & 31) as i32)))]);
			let t22: R<1> = R([vandq_u32(t21[0], vdupq_n_u32(255))]);
			let t23 = x9;
			x9 = x9.wrapping_add(1u32);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
			let t25 = bits(&t11);
			if t25 != 0 { let j = 31 - t25.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t23 as u64) as usize) as *mut u8).write_unaligned(t24[j] as u8); }
			let t26 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t27 = splat(x4);
	let t28: R<1> = R([vaddq_u32(t27[0], x6[0])]);
	let t29 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
	let t31 = bits(&live);
	if t31 != 0 { let j = 31 - t31.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t29.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t30[j] as usize).wrapping_mul(1) as u64); }
	let t32 = if4f8b1f886891105(l, lid0, live, x0, 72u32, 8u32);
	let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
	let t34 = bits(&live);
	if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t33[8 + j] as u64) << 32 | t33[j] as u64); }
	i6bb0d06247a0251e(l, lid0, live, x0, 56u32, x7.wrapping_add(1u32));
	if6cda26ab58397d6(l, lid0, live, x0, x8, x2);
	let t35 = splat(x4);
	let t36: R<1> = R([vaddq_u32(t35[0], x6[0])]);
	i9fd3e3c9393cea65(l, lid0, live, x0, 40u32, t36);
	i6bb0d06247a0251e(l, lid0, live, x0, 32u32, x3.wrapping_add(1u32));
	res = x8;
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic274fbf89c80876c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 208]; 8];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i2f205a375607f2a6(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x5 = idbb6018b887d2e5d(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x5[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t7 = t3;
		loop {
			let t8: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t7 = R([vandq_u32(t7[0], t8[0])]);
			if !any(&t7) { break; }
			let t9 = splat(x7);
			let t10 = iec7d8b25d6ee4b51(l, lid0, t7, x0, x1, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t7[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18 = splat(4u32);
			let t19 = iec7d8b25d6ee4b51(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = iec7d8b25d6ee4b51(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = iec7d8b25d6ee4b51(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = idbb6018b887d2e5d(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t28[0], t29[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_rel_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic27d7adb93d375ca(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: u32, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = R([vaddq_u32(x14[0], t4[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `chains_place_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d0a0315839dc95(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

/// `blooms_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2fb3db72f4cba9e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let t1: u32;
		if ((t0) == (16u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x1 = x1.wrapping_add(t1);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `ch_fn_pattern`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic30c50c8b55f097b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x11, mut x13] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x6 = R([vsubq_u32(x2[0], t4[0])]);
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t10 = [0u32; 8];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i5b15aa6af28abf99(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64, t9[j]);
				t10[j] = t12;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t5 = ib78d51f9eb30ea9d(l, lid0, live, x0, x1, x6);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t5[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
		let t13: R<1> = R([vceqq_u32((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			res = R([vbslq_u32(t14[0], t0[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15: R<1>;
			let t16 = bits(&live);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
				let mut t19 = [0u32; 8];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = idbefb54a0955186d(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
					t19[j] = if t21 { u32::MAX } else { 0 };
				}
				t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
			} else {
				t15 = id448eb15a6b06b6c(l, lid0, live, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
			}
			x7 = t15;
			let t22: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31))))]);
			x8 = R([vsubq_u32(t22[0], t4[0])]);
			x9 = t1;
			x10 = 0u32;
			let mut t23 = live;
			loop {
				let t24 = splat(x10);
				let t25: R<1> = R([vcltq_u32(t24[0], x6[0])]);
				t23 = R([vandq_u32(t23[0], t25[0])]);
				if !any(&t23) { break; }
				let t26: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((x10 & 31) as i32)))]);
				let t27: R<1> = R([vandq_u32(t26[0], t4[0])]);
				let t28: R<1> = R([vcneq_u32(t27[0], t1[0])]);
				let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
				{
					let t30: R<1>;
					let t31 = bits(&t29);
					if t31.count_ones() <= 2 {
						let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t33 = [0u32; 8];
						let mut t34 = t31;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), x10, t32[j] != 0);
							t33[j] = t35;
						}
						t30 = core::mem::transmute::<[u32; 8], R<1>>(t33);
					} else {
						let t36 = splat(x10);
						t30 = i64bf722434a89e9e(l, lid0, t29, t36, x7);
					}
					let t37: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(t30[0], vdupq_n_u32(31))))]);
					let t38: R<1> = R([vorrq_u32(x9[0], t37[0])]);
					x9 = R([vbslq_u32(t29[0], t38[0], x9[0])]);
				}
				let t39: R<1> = R([vandq_u32(t23[0], live[0])]);
				let t40 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t41: R<1> = R([vandq_u32(x4[0], x8[0])]);
			let t42: R<1> = R([vcneq_u32(t41[0], t1[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			{
				res = R([vbslq_u32(t43[0], t0[0], res[0])]);
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t44: R<1> = R([vandq_u32(x9[0], x8[0])]);
				let t45: R<1> = R([vceqq_u32(t44[0], x8[0])]);
				let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
				{
					res = R([vbslq_u32(t46[0], t1[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
				if any(&live) {
					let t47: R<1> = R([vmvnq_u32(x9[0])]);
					x11 = R([vandq_u32(x8[0], t47[0])]);
					let t48: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31)))))]);
					let t49: R<1> = R([vandq_u32(t48[0], t4[0])]);
					let t50: R<1> = R([vceqq_u32(t49[0], t1[0])]);
					let t51: R<1> = R([vsubq_u32(x11[0], t4[0])]);
					let t52: R<1> = R([vandq_u32(x11[0], t51[0])]);
					let t53: R<1> = R([vcneq_u32(t52[0], t1[0])]);
					let t54: R<1> = R([vorrq_u32(t50[0], t53[0])]);
					let t55: R<1> = R([vandq_u32(live[0], t54[0])]);
					{
						res = R([vbslq_u32(t55[0], t0[0], res[0])]);
						live = R([vbicq_u32(live[0], t55[0])]);
					}
					if any(&live) {
						x12 = 1u32;
						let mut t56 = live;
						loop {
							let t57 = splat(if x12 < 3u32 { u32::MAX } else { 0 });
							t56 = R([vandq_u32(t56[0], t57[0])]);
							if !any(&t56) { break; }
							let t58: R<1>;
							let t59 = bits(&t56);
							if t59.count_ones() <= 2 {
								let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
								let t61 = core::mem::transmute::<R<1>, [u32; 8]>((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
								let mut t62 = [0u32; 8];
								let mut t63 = t59;
								while t63 != 0 {
									let j = t63.trailing_zeros() as usize;
									t63 &= t63 - 1;
									let t64 = i620aca10881b087b(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j], 1u32.wrapping_add(x12));
									t62[j] = t64;
								}
								t58 = core::mem::transmute::<[u32; 8], R<1>>(t62);
							} else {
								let t65 = splat(1u32.wrapping_add(x12));
								t58 = i3e91ac5fac0f36e0(l, lid0, t56, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0], t65);
							}
							x13 = t58;
							let t66: R<1> = R([vcneq_u32(x13[0], t1[0])]);
							let t67 = splat(15u32);
							let t68: R<1> = R([vandq_u32(x13[0], t67[0])]);
							let t69: R<1> = R([vandq_u32(x9[0], x8[0])]);
							let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
							let t71: R<1> = R([vandq_u32(t66[0], t70[0])]);
							let t72: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))]);
							let t73: R<1> = R([vandq_u32(t72[0], t67[0])]);
							let t74: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(t73[0], vdupq_n_u32(31))))]);
							let t75: R<1> = R([vceqq_u32(x11[0], t74[0])]);
							let t76: R<1> = R([vandq_u32(t71[0], t75[0])]);
							let t77: R<1> = R([vandq_u32(t56[0], t76[0])]);
							{
								let t78 = splat(x12);
								res = R([vbslq_u32(t77[0], t78[0], res[0])]);
								live = R([vbicq_u32(live[0], t77[0])]);
							}
							let t79: R<1> = R([vandq_u32(t56[0], live[0])]);
							let t80 = x12;
							x12 = x12.wrapping_add(1u32);
							t56 = R([vandq_u32(t56[0], live[0])]);
						}
						if any(&live) {
							res = R([vbslq_u32(live[0], t0[0], res[0])]);
							live = R([vbicq_u32(live[0], live[0])]);
						}
					}
				}
			}
		}
	}
	res
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic35c51273f281402(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
		let t7 = ib5260a8b9d41cc80(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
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

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3744f53dcabc6e6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	if (((x15.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x20 = 0u32;
		't15: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t16 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x21);
		x23 = i6fb247a44eee1e74(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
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
					let mut t23 = [0u32; 16];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t26: u64 = t25 as u64;
						t23[j] = t26 as u32;
						t23[8 + j] = (t26 >> 32) as u32;
					}
					t21 = core::mem::transmute::<[u32; 16], R<2>>(t23);
				} else {
					t21 = iad27f547e8f12d89(l, lid0, t19, x21, t17);
				}
				let t27: R<1> = R([t21[0]]);
				let t28: R<1>;
				let t29 = bits(&t19);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t30[j]);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
				} else {
					t28 = i387e49f2e31fec0b(l, lid0, t19, x16, t27);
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
			let t40 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t36, x9, x10, arg8);
			x25 = x25.wrapping_add(t40);
			x26 = x26.wrapping_add(x10);
		}
		let t41 = splat(x25);
		x25 = ia87517d7e8824567(l, lid0, splat(u32::MAX), t41, x9, arg8);
		let t42 = Z1;
		x29 = t42;
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t43 = iota(x9);
			let t44: R<1> = R([vceqq_u32(t43[0], t42[0])]);
			let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
			{
				let t46: R<1>;
				let t47 = bits(&t45);
				let mut t48 = [0u32; 8];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = i1423e850b4f1c39f(l, lid0, x16, x25);
					t48[j] = t50;
				}
				t46 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				x29 = R([vbslq_u32(t45[0], t46[0], x29[0])]);
			}
		}
		x30 = ia87517d7e8824567(l, lid0, splat(u32::MAX), x29, x9, arg8);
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
		x33 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 13u32, t53);
		let t54: u32;
		if x33 {
			t54 = 1u32;
		} else {
			t54 = 0u32;
		}
		let t55 = splat(t54);
		let t56 = i6bb0a54df7032608(l, lid0, splat(u32::MAX), t55, x9, x10, arg8);
		let t57 = splat(t56);
		let t58 = ia87517d7e8824567(l, lid0, splat(u32::MAX), t57, x9, arg8);
		if ((t58) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			id8bbda7a653c0f6c(l, lid0, splat(u32::MAX), x16, x31, x9, x10);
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
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				let t60 = iota(x38);
				let t61 = iad27f547e8f12d89(l, lid0, splat(u32::MAX), x21, t60);
				x39 = R([t61[0]]);
				x40 = i387e49f2e31fec0b(l, lid0, splat(u32::MAX), x16, x39);
				let t62: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t63 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
					t62 = R(core::array::from_fn(|r| vld1q_u32((t63 as *const u32).add(8 * r))));
				} else {
					let mut t64 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
						let t66 = (4u32 as usize) * 1;
						t64 = ldj_u32(|j| t65.add(j * t66) as *const u8);
					} else {
						let t67: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(428u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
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
						let mut t74 = [0u32; 16];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
							let t77: u64 = t76 as u64;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t72 = core::mem::transmute::<[u32; 16], R<2>>(t74);
					} else {
						t72 = iad27f547e8f12d89(l, lid0, t71, x21, t68);
					}
					let t78: R<1> = R([t72[0]]);
					x39 = R([vbslq_u32(t71[0], t78[0], x39[0])]);
					let t79: R<1>;
					let t80 = bits(&t71);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t81[j]);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						t79 = i387e49f2e31fec0b(l, lid0, t71, x16, x39);
					}
					x40 = R([vbslq_u32(t71[0], t79[0], x40[0])]);
					let t85: R<1>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
						let t86 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
						t85 = R(core::array::from_fn(|r| vld1q_u32((t86 as *const u32).add(8 * r))));
					} else {
						let mut t87 = Z1;
						if ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
							let t88 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
							let t89 = (4u32 as usize) * 1;
							t87 = ldj_u32(|j| t88.add(j * t89) as *const u8);
						} else {
							let t90: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(428u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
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
			let t99 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t96, x9, x10, arg8);
			let t100 = iota(0u32);
			x43_0 = ld_u32((t99.as_ptr() as *const u8) as *const u8, t100, 8);
			x43_4 = ld_u32((t99.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t101 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x41, x9, x10, arg8);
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
			if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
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
				let t150 = splat(9u32);
				let t151 = words1(t149);
				stjf_u32(t150, |j| (x16 as *mut u8).add(t151[j] as usize * 1));
				let t152 = splat(28u32);
				let t153: R<1> = R([vaddq_u32(x49[0], t152[0])]);
				let t154 = words1(t153);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t155: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t156 = ibdae0d097e06deee(l, lid0, splat(u32::MAX), x15, x22, x23, t155, x52);
					let t157 = ibdae0d097e06deee(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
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
					ie8f8128b357cb2d3(l, lid0, x42, x16, x49);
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
					let t198 = splat(9u32);
					let t199 = words1(t197);
					stj_u32(t168, t198, |j| (x16 as *mut u8).add(t199[j] as usize * 1));
					let t200 = splat(28u32);
					let t201: R<1> = R([vaddq_u32(x49[0], t200[0])]);
					let t202 = words1(t201);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 9u32) { break; }
						let t203: R<1> = R([vaddq_u32(x50[0], x41[0])]);
						let t204: R<1>;
						let t205 = bits(&t168);
						if t205.count_ones() <= 2 {
							let t206 = core::mem::transmute::<R<1>, [u32; 8]>(t203);
							let mut t207 = [0u32; 8];
							let mut t208 = t205;
							while t208 != 0 {
								let j = t208.trailing_zeros() as usize;
								t208 &= t208 - 1;
								let t209 = i482149dd2b5c75c3(l, lid0, splat(u32::MAX), x15, x22, x23, t206[j], x52);
								t207[j] = t209;
							}
							t204 = core::mem::transmute::<[u32; 8], R<1>>(t207);
						} else {
							t204 = ibdae0d097e06deee(l, lid0, t168, x15, x22, x23, t203, x52);
						}
						let t210: R<1>;
						let t211 = bits(&t168);
						if t211.count_ones() <= 2 {
							let t212 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
							let mut t213 = [0u32; 8];
							let mut t214 = t211;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = i482149dd2b5c75c3(l, lid0, splat(u32::MAX), x15, x22, x23, t212[j], x52);
								t213[j] = t215;
							}
							t210 = core::mem::transmute::<[u32; 8], R<1>>(t213);
						} else {
							t210 = ibdae0d097e06deee(l, lid0, t168, x15, x22, x23, x50, x52);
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
						ie8f8128b357cb2d3(l, lid0, t224, x16, x49);
					}
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x37 = x37.wrapping_add(x10);
		}
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t235 = [0u32; 8];
				let mut t236 = t234;
				while t236 != 0 {
					let j = t236.trailing_zeros() as usize;
					t236 &= t236 - 1;
					let t237 = i2f8ba3661375c634(l, lid0, x17);
					t235[j] = t237;
				}
				t233 = core::mem::transmute::<[u32; 8], R<1>>(t235);
				let t238 = splat(x18);
				let t239: R<1> = R([vcltq_u32(t238[0], t233[0])]);
				t232 = R([vandq_u32(t232[0], t239[0])]);
				if !any(&t232) { break; }
				let mut t240 = Z1;
				let t241: R<2>;
				let t242 = bits(&t232);
				let mut t243 = [0u32; 16];
				let mut t244 = t242;
				while t244 != 0 {
					let j = t244.trailing_zeros() as usize;
					t244 &= t244 - 1;
					let t245 = ic7474d6b40a5db1b(l, lid0, x17, x18);
					let t246: u64 = t245 as u64;
					t243[j] = t246 as u32;
					t243[8 + j] = (t246 >> 32) as u32;
				}
				t241 = core::mem::transmute::<[u32; 16], R<2>>(t243);
				let t247: R<1> = R([t241[0]]);
				let t248: R<1>;
				let t249 = bits(&t232);
				let t250 = core::mem::transmute::<R<1>, [u32; 8]>(t247);
				let mut t251 = [0u32; 8];
				let mut t252 = t249;
				while t252 != 0 {
					let j = t252.trailing_zeros() as usize;
					t252 &= t252 - 1;
					let t253 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x16, t250[j]);
					t251[j] = t253;
				}
				t248 = core::mem::transmute::<[u32; 8], R<1>>(t251);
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
					let t263 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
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
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t268 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, live, x21);
		x23 = i6fb247a44eee1e74(l, lid0, live, x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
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
					let mut t276 = [0u32; 16];
					let mut t277 = t275;
					while t277 != 0 {
						let j = t277.trailing_zeros() as usize;
						t277 &= t277 - 1;
						let t278 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t279: u64 = t278 as u64;
						t276[j] = t279 as u32;
						t276[8 + j] = (t279 >> 32) as u32;
					}
					t274 = core::mem::transmute::<[u32; 16], R<2>>(t276);
				} else {
					t274 = iad27f547e8f12d89(l, lid0, t272, x21, t269);
				}
				let t280: R<1> = R([t274[0]]);
				let t281: R<1>;
				let t282 = bits(&t272);
				if t282.count_ones() <= 2 {
					let t283 = core::mem::transmute::<R<1>, [u32; 8]>(t280);
					let mut t284 = [0u32; 8];
					let mut t285 = t282;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t283[j]);
						t284[j] = t286;
					}
					t281 = core::mem::transmute::<[u32; 8], R<1>>(t284);
				} else {
					t281 = i387e49f2e31fec0b(l, lid0, t272, x16, t280);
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
			let t293 = i6223205258cc3a4b(l, lid0, live, t289, x9, x10, arg8);
			x25 = x25.wrapping_add(t293);
			x26 = x26.wrapping_add(x10);
		}
		let t294 = splat(x25);
		x25 = ia87517d7e8824567(l, lid0, live, t294, x9, arg8);
		x29 = t229;
		let t295: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t296: R<1> = R([vandq_u32(live[0], t295[0])]);
		{
			let t297: R<1>;
			let t298 = bits(&t296);
			let mut t299 = [0u32; 8];
			let mut t300 = t298;
			while t300 != 0 {
				let j = t300.trailing_zeros() as usize;
				t300 &= t300 - 1;
				let t301 = i1423e850b4f1c39f(l, lid0, x16, x25);
				t299[j] = t301;
			}
			t297 = core::mem::transmute::<[u32; 8], R<1>>(t299);
			x29 = R([vbslq_u32(t296[0], t297[0], x29[0])]);
		}
		x30 = ia87517d7e8824567(l, lid0, live, x29, x9, arg8);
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
		x33 = ia847df80af381a4b(l, lid0, live, arg5, 13u32, t304);
		let t305: u32;
		if x33 {
			t305 = 1u32;
		} else {
			t305 = 0u32;
		}
		let t306 = splat(t305);
		let t307 = i6bb0a54df7032608(l, lid0, live, t306, x9, x10, arg8);
		let t308 = splat(t307);
		let t309 = ia87517d7e8824567(l, lid0, live, t308, x9, arg8);
		if ((t309) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			id8bbda7a653c0f6c(l, lid0, live, x16, x31, x9, x10);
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
					let mut t317 = [0u32; 16];
					let mut t318 = t316;
					while t318 != 0 {
						let j = t318.trailing_zeros() as usize;
						t318 &= t318 - 1;
						let t319 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
						let t320: u64 = t319 as u64;
						t317[j] = t320 as u32;
						t317[8 + j] = (t320 >> 32) as u32;
					}
					t315 = core::mem::transmute::<[u32; 16], R<2>>(t317);
				} else {
					t315 = iad27f547e8f12d89(l, lid0, t314, x21, t311);
				}
				let t321: R<1> = R([t315[0]]);
				x39 = R([vbslq_u32(t314[0], t321[0], x39[0])]);
				let t322: R<1>;
				let t323 = bits(&t314);
				if t323.count_ones() <= 2 {
					let t324 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
					let mut t325 = [0u32; 8];
					let mut t326 = t323;
					while t326 != 0 {
						let j = t326.trailing_zeros() as usize;
						t326 &= t326 - 1;
						let t327 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t324[j]);
						t325[j] = t327;
					}
					t322 = core::mem::transmute::<[u32; 8], R<1>>(t325);
				} else {
					t322 = i387e49f2e31fec0b(l, lid0, t314, x16, x39);
				}
				x40 = R([vbslq_u32(t314[0], t322[0], x40[0])]);
				let t328: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
					let t329 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
					t328 = R(core::array::from_fn(|r| vld1q_u32((t329 as *const u32).add(8 * r))));
				} else {
					let mut t330 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
						let t331 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
						let t332 = (4u32 as usize) * 1;
						t330 = ldj_u32(|j| t331.add(j * t332) as *const u8);
					} else {
						let t333: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(428u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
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
			let t342 = ib959f363e7329cc2(l, lid0, live, t338, x9, x10, arg8);
			let t343 = iota(0u32);
			let t344 = ix_on(live, t343);
			x43_0 = ld_u32((t342.as_ptr() as *const u8) as *const u8, t344, 8);
			let t345 = ix_on(live, t343);
			x43_4 = ld_u32((t342.as_ptr() as *const u8).wrapping_add(4) as *const u8, t345, 8);
			let t346 = ib959f363e7329cc2(l, lid0, live, x41, x9, x10, arg8);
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
				let t401 = splat(9u32);
				let t402 = words1(t400);
				stj_u32(t371, t401, |j| (x16 as *mut u8).add(t402[j] as usize * 1));
				let t403 = splat(28u32);
				let t404: R<1> = R([vaddq_u32(x49[0], t403[0])]);
				let t405 = words1(t404);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t405[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t406: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t407: R<1>;
					let t408 = bits(&t371);
					if t408.count_ones() <= 2 {
						let t409 = core::mem::transmute::<R<1>, [u32; 8]>(t406);
						let mut t410 = [0u32; 8];
						let mut t411 = t408;
						while t411 != 0 {
							let j = t411.trailing_zeros() as usize;
							t411 &= t411 - 1;
							let t412 = i482149dd2b5c75c3(l, lid0, splat(u32::MAX), x15, x22, x23, t409[j], x52);
							t410[j] = t412;
						}
						t407 = core::mem::transmute::<[u32; 8], R<1>>(t410);
					} else {
						t407 = ibdae0d097e06deee(l, lid0, t371, x15, x22, x23, t406, x52);
					}
					let t413: R<1>;
					let t414 = bits(&t371);
					if t414.count_ones() <= 2 {
						let t415 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
						let mut t416 = [0u32; 8];
						let mut t417 = t414;
						while t417 != 0 {
							let j = t417.trailing_zeros() as usize;
							t417 &= t417 - 1;
							let t418 = i482149dd2b5c75c3(l, lid0, splat(u32::MAX), x15, x22, x23, t415[j], x52);
							t416[j] = t418;
						}
						t413 = core::mem::transmute::<[u32; 8], R<1>>(t416);
					} else {
						t413 = ibdae0d097e06deee(l, lid0, t371, x15, x22, x23, x50, x52);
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
					ie8f8128b357cb2d3(l, lid0, t427, x16, x49);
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

/// `order_seal_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic38a66f70d26360e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i945306a10887187f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i945306a10887187f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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


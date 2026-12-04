//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16b54f199ba73658(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i23fa898e87babca6(l, lid0, live, x0, x1);
	let t0 = i3190d2aeec91e013(l, lid0, live, x0);
	let t1 = splat64(t0 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = i9d717b69ec7f538a(l, lid0, live, x2);
	if t4 {
		let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t6 = words1(t2);
		stj_u8(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t6[j] as usize * 80));
		let t7 = splat64(x2 as usize as u64);
		let t8 = words1(t2);
		stj_u64(live, t7, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = splat64(x2 as usize as u64);
		let t10 = words1(t2);
		stj_u64(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = splat64(x2 as usize as u64);
		let t12 = words1(t2);
		stj_u64(live, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t12[j] as usize * 80));
		let t13 = i62d8bbccd25488cd(l, lid0, live, x2);
		let t14 = splat(t13);
		let t15 = words1(t2);
		stj_u32(live, t14, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t15[j] as usize * 80));
		let t16 = ix_on(live, t2);
		let t17 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		let t18 = splat64(x0 as usize as u64);
		let t19 = i315cf881aa9a2649(l, lid0, live, t18, t17);
		let t20 = words1(t2);
		stj_u32(live, t19, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t20[j] as usize * 80));
		let t21 = ix_on(live, t2);
		let t22 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 80);
		let t23 = idb16c44b2d552bb4(l, lid0, live, x2);
		let t24 = splat(t23);
		let t25: R<1> = R([vaddq_u32(t22[0], t24[0])]);
		let t26 = words1(t2);
		stj_u32(live, t25, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = splat((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		let t28 = words1(t2);
		stj_u32(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t28[j] as usize * 80));
		let t29 = splat((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		let t30 = words1(t2);
		stj_u32(live, t29, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t30[j] as usize * 80));
		let t31 = splat64(x2.wrapping_add(344usize).wrapping_add(48usize) as usize as u64);
		let t32 = words1(t2);
		stj_u64(live, t31, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t32[j] as usize * 80));
		let t33 = splat64(0u64);
		let t34 = words1(t2);
		stj_u64(live, t33, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t34[j] as usize * 80));
		let t35 = Z1;
		let t36 = words1(t2);
		stj_u32(live, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t37 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t38 = words1(t2);
	stj_u8(live, t37, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 80));
	let t39 = splat64(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t40 = words1(t2);
	stj_u64(live, t39, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t40[j] as usize * 80));
	let t41 = splat64(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t42 = words1(t2);
	stj_u64(live, t41, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t42[j] as usize * 80));
	let t43 = splat64(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t44 = words1(t2);
	stj_u64(live, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t44[j] as usize * 80));
	let t45 = ix_on(live, t2);
	let t46 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t45, 80);
	let t47 = i802454d4e888592b(l, lid0, live, t46);
	let t48 = words1(t2);
	stj_u32(live, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t48[j] as usize * 80));
	let t49 = splat((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let t50 = words1(t2);
	stj_u32(live, t49, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t50[j] as usize * 80));
	let t51 = ix_on(live, t2);
	let t52 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t51, 80);
	let t53 = Z1;
	let t54: R<1> = R([vcneq_u32(t52[0], t53[0])]);
	let t55 = splat(if (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64 { u32::MAX } else { 0 });
	let t56: R<1> = R([vandq_u32(t54[0], t55[0])]);
	let mut t57 = Z2;
	let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
	let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
	{
		let t60 = splat64(x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize) as usize as u64);
		t57 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t60[r], t57[r])));
	}
	{
		let t61 = splat64(0u64);
		t57 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t61[r], t57[r])));
	}
	let t62 = words1(t2);
	stj_u64(live, t57, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t62[j] as usize * 80));
	let t63 = if298084b9426c423(l, lid0, live, x2);
	let t64 = splat(t63);
	let t65 = words1(t2);
	stj_u32(live, t64, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t65[j] as usize * 80));
	let t66 = ix_on(live, t2);
	let t67 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t66, 80);
	let t68 = t67 + splat64(4u64);
	let t69 = lda_u32(t68, live);
	let t70 = splat(64u32);
	let t71: R<1> = R([vandq_u32(t69[0], t70[0])]);
	let t72: R<1> = R([vcneq_u32(t71[0], t53[0])]);
	let mut t73 = Z1;
	let t74: R<1> = R([vandq_u32(live[0], t72[0])]);
	let t75: R<1> = R([vbicq_u32(live[0], t72[0])]);
	if any(&t74) {
		let t76 = ix_on(t74, t2);
		let t77 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t76, 80);
		let t78 = t77 + splat64(208u64);
		let t79 = lda_u32(t78, t74);
		t73 = R([vbslq_u32(t74[0], t79[0], t73[0])]);
	}
	{
		let t80 = splat(4294967295u32);
		t73 = R([vbslq_u32(t75[0], t80[0], t73[0])]);
	}
	let t81 = words1(t2);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t81[j] as usize * 80));
	let t82 = splat((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	let t83 = words1(t2);
	stj_u32(live, t82, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t83[j] as usize * 80));
	let t84 = splat((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	let t85 = words1(t2);
	stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t85[j] as usize * 80));
	let t86 = splat64(x2.wrapping_add(432usize).wrapping_add(48usize) as usize as u64);
	let t87 = words1(t2);
	stj_u64(live, t86, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t87[j] as usize * 80));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `square_map_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i173eaf989860e8a8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i05c4c0f8f1915e02(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i05c4c0f8f1915e02(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fx_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i173f440489d068de(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t4, 120);
	let t6: R<1> = R([vceqq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], t0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `delta_wide`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17446045e25d06db(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `wv_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1793a6df431def88(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = iab6e06c132a24a82(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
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
			let t18 = i194862ca826d451b(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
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

/// `runs_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1795bd3a2d78c4bf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	ifdd0dc4f49de63e6(l, lid0, live, x0, x1, x2);
}

/// `ic_run_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17b04bd68410dd2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) >= ((x0.wrapping_add(16usize) as *const u32).read_unaligned())) {
		t0 = ic222c997abfacc75(l, lid0, live, x0);
	} else {
		let t1 = ibe3b12774145c74b(l, lid0, live, x0);
		let t2 = i889334a4d0167dda(l, lid0, live, x2);
		let t3 = i8c3f977d400ef2df(l, lid0, live, t1, (x1 as u64).wrapping_mul(x2 as u64), t2);
		t0 = t3 as u32;
	}
	res = t0;
	return res;
}

/// `chains_finish_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17bcc1c90795044b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: bool = false;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: bool = false;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u32 = 0;
	let mut x64: bool = false;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x11_8: u32 = 0;
	let [mut x18, mut x22, mut x62, mut x63] = [Z1; 4];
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
		let t11 = ieaa5bd40351b21de(l, lid0, live, arg0, arg2);
		x11_8 = (t11.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i66cbcdea38c251b5(l, lid0, live, arg0, arg2);
		x14 = (x12.wrapping_add(488usize) as *const u32).read_unaligned();
		x15 = (x12.wrapping_add(504usize) as *const u32).read_unaligned();
		x16 = 0u32;
		x17 = 0u32;
		x18 = Z1;
		x19 = 0u32;
		x20 = 0u32;
		x21 = 0u32;
		x22 = splat(0i32 as u32);
		x23 = 0u32;
		x24 = 0u32;
		x25 = 0u32;
		x26 = 0u32;
		x27 = 0u32;
		x28 = 0u32;
		loop {
			if !(x28 < x13) { break; }
			x29 = 2528u32.wrapping_add(16u32.wrapping_mul(x28));
			x30 = (x12.wrapping_add((x29 as u64) as usize) as *const u32).read_unaligned();
			x31 = (x12.wrapping_add((x29.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x32 = 0i32 != 0;
			let mut t12: bool = (x12.wrapping_add((x29.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
			if t12 {
				t12 = x31 > 0u32;
			}
			if t12 {
				x33 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x30)) as u64) as usize) as *const u32).read_unaligned();
				let mut t13: bool = (x12.wrapping_add((x33.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t13 {
					t13 = ifdddf35f4f4a4756(l, lid0, live, x12, x33);
				}
				x32 = t13;
			}
			let t14: u32;
			if x32 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			(x12.wrapping_add((x29.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t14);
			let t15 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		x34 = 0u32;
		loop {
			if !(x34 < x13) { break; }
			x35 = 2528u32.wrapping_add(16u32.wrapping_mul(x34));
			let mut t16: bool = ((x12.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
			if t16 {
				t16 = i072b0bffc10558bd(l, lid0, live, x12, x13, x14, x34);
			}
			if t16 {
				(x12.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 2u32);
			}
			let t17 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		x36 = 0u32;
		loop {
			if !(x36 < x13) { break; }
			x37 = 2528u32.wrapping_add(16u32.wrapping_mul(x36));
			let t18 = i11b5aa44193b293b(l, lid0, live, x12, x36);
			let mut t19: bool = t18;
			if t19 {
				t19 = i1892acaf9b159328(l, lid0, live, x12, x13, x14, x36);
			}
			if t19 {
				(x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 8u32);
			}
			let t20 = x36;
			x36 = x36.wrapping_add(1u32);
		}
		x38 = 0u32;
		loop {
			if !(x38 < x13) { break; }
			x39 = 2528u32.wrapping_add(16u32.wrapping_mul(x38));
			if (((((x12.wrapping_add((((x39).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (8u32))) != (0u32)) {
				(x12.wrapping_add((x39.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(9u32);
			}
			let t21 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		x40 = 0u32;
		't22: loop {
			if !(x40 < x13) { break; }
			't23: {
				x41 = 2528u32.wrapping_add(16u32.wrapping_mul(x40));
				x42 = (x12.wrapping_add((x41 as u64) as usize) as *const u32).read_unaligned();
				x43 = (x12.wrapping_add((x41.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if (((x12.wrapping_add((((x41).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
					break 't23;
				}
				x44 = i632e2d36fc65f8e7(l, lid0, live, x12, x13, x14, x40);
				x45 = 0u32;
				't24: loop {
					if !(x45 < x43) { break; }
					't25: {
						x46 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x42.wrapping_add(x45))) as u64) as usize) as *const u32).read_unaligned();
						x47 = i68a0a3359dc84a1c(l, lid0, live, x12, x46);
						let mut t26: bool = x44;
						if t26 {
							t26 = x47 == 3u32;
						}
						if t26 {
							break 't25;
						}
						if ((x47) == (0u32)) {
							let t27 = x23;
							x23 = x23.wrapping_add(1u32);
						} else {
							if ((x47) == (1u32)) {
								let t28 = x24;
								x24 = x24.wrapping_add(1u32);
							} else {
								if ((x47) == (2u32)) {
									let t29 = x25;
									x25 = x25.wrapping_add(1u32);
								} else {
									let t30 = x26;
									x26 = x26.wrapping_add(1u32);
								}
							}
						}
						let mut t31: bool = x47 == 2u32;
						if t31 {
							t31 = i42d7d8ebe8a65fce(l, lid0, live, x12, x13, x14, x46);
						}
						if t31 {
							let t32 = x27;
							x27 = x27.wrapping_add(1u32);
						}
					}
					let t33 = x45;
					x45 = x45.wrapping_add(1u32);
				}
			}
			let t34 = x40;
			x40 = x40.wrapping_add(1u32);
		}
		x48 = x15;
		x49 = x48.wrapping_add(4u32.wrapping_mul(x23));
		x50 = x49.wrapping_add(4u32.wrapping_mul(x24));
		x51 = x50.wrapping_add(4u32.wrapping_mul(x25));
		x52 = 0u32;
		x53 = 0u32;
		x54 = x27;
		x55 = 0u32;
		x56 = 0u32;
		x57 = 0u32;
		't35: loop {
			if !(x57 < x13) { break; }
			't36: {
				x58 = 2528u32.wrapping_add(16u32.wrapping_mul(x57));
				x59 = (x12.wrapping_add((x58 as u64) as usize) as *const u32).read_unaligned();
				x60 = (x12.wrapping_add((x58.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				x61 = (x12.wrapping_add((x58.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x61) != (0u32)) {
					let t37 = x16;
					x16 = x16.wrapping_add(1u32);
					let t38 = i68924594b9faf908(l, lid0, live, arg0, x11_8, x57, 0u32);
					x62 = R([t38[0]]);
					let t39 = i68924594b9faf908(l, lid0, live, arg0, x11_8, x57, 1u32);
					x63 = R([t39[0]]);
					let t40: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x62[0]), vreinterpretq_s32_u32(x22[0]))]);
					let t41: R<1> = R([vorrq_u32(vdupq_n_u32(if x17 == 0u32 { u32::MAX } else { 0 }), t40[0])]);
					let t42: R<1> = R([vceqq_u32(x62[0], x22[0])]);
					let t43: R<1> = R([vcltq_u32(x63[0], x18[0])]);
					let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
					let t45: R<1> = R([vorrq_u32(t41[0], t44[0])]);
					let t46: R<1> = R([vandq_u32(t45[0], live[0])]);
					if any(&t46) {
						x22 = x62;
						x18 = x63;
						x17 = x61;
					}
					break 't36;
				}
				x64 = i632e2d36fc65f8e7(l, lid0, live, x12, x13, x14, x57);
				x65 = 0u32;
				't47: loop {
					if !(x65 < x60) { break; }
					't48: {
						x66 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x59.wrapping_add(x65))) as u64) as usize) as *const u32).read_unaligned();
						x67 = (x12.wrapping_add((x66.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
						x68 = x66.wrapping_add(48u32);
						x69 = i68a0a3359dc84a1c(l, lid0, live, x12, x66);
						let mut t49: bool = x64;
						if t49 {
							t49 = x69 == 3u32;
						}
						if t49 {
							break 't48;
						}
						x70 = (x12.wrapping_add((x66.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x71 = 4294967295u32;
						x72 = 0u32;
						loop {
							let mut t50: bool = x72 < 8u32;
							if t50 {
								t50 = x71 == 4294967295u32;
							}
							if !t50 { break; }
							let mut t51: bool = x70 != 0u32;
							if t51 {
								t51 = (x12.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(x72))) as u64) as usize) as *const u32).read_unaligned() == x70;
							}
							if t51 {
								x71 = x72;
							}
							let t52 = x72;
							x72 = x72.wrapping_add(1u32);
						}
						(x12.wrapping_add((x66.wrapping_add(44u32) as u64) as usize) as *mut u32).write_unaligned(x71);
						let mut t53: bool = x71 == 4294967295u32;
						if t53 {
							t53 = x69 == 0u32;
						}
						if t53 {
							let t54 = x20;
							x20 = x20.wrapping_add(1u32);
						}
						if (((x12.wrapping_add((((x66).wrapping_add(28u32)) as u64) as usize) as *const u32).read_unaligned()) > (x19)) {
							x19 = (x12.wrapping_add((x66.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						}
						let t55 = i2ade6d11fee12c5d(l, lid0, live, x12, x66);
						x21 = x21.wrapping_add(t55);
						if ((x69) == (0u32)) {
							let t56 = x52;
							x52 = x52.wrapping_add(1u32);
							(x12.wrapping_add((x48.wrapping_add(4u32.wrapping_mul(t56)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
						} else {
							if ((x69) == (1u32)) {
								let t57 = x53;
								x53 = x53.wrapping_add(1u32);
								(x12.wrapping_add((x49.wrapping_add(4u32.wrapping_mul(t57)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
							} else {
								let mut t58: bool = x69 == 2u32;
								if t58 {
									t58 = i42d7d8ebe8a65fce(l, lid0, live, x12, x13, x14, x66);
								}
								if t58 {
									let t59 = x56;
									x56 = x56.wrapping_add(1u32);
									(x12.wrapping_add((x50.wrapping_add(4u32.wrapping_mul(t59)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
								} else {
									if ((x69) == (2u32)) {
										let t60 = x54;
										x54 = x54.wrapping_add(1u32);
										(x12.wrapping_add((x50.wrapping_add(4u32.wrapping_mul(t60)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
									} else {
										let t61 = x55;
										x55 = x55.wrapping_add(1u32);
										(x12.wrapping_add((x51.wrapping_add(4u32.wrapping_mul(t61)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
									}
								}
							}
						}
						x73 = 0u32;
						loop {
							if !(x73 < x67) { break; }
							x68 = x68.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x12.wrapping_add((x68.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
							let t62 = x73;
							x73 = x73.wrapping_add(1u32);
						}
						if x64 {
							(x12.wrapping_add((x68.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x68.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() | 16777216u32);
						}
					}
					let t63 = x65;
					x65 = x65.wrapping_add(1u32);
				}
			}
			let t64 = x57;
			x57 = x57.wrapping_add(1u32);
		}
		let t65 = i751499a83db67082(l, lid0, live, x12, x13);
		(x12.wrapping_add(476usize) as *mut u32).write_unaligned(t65);
		(x12.wrapping_add(460usize) as *mut u32).write_unaligned(x16);
		(x12.wrapping_add(496usize) as *mut u32).write_unaligned(x19);
		(x12.wrapping_add(500usize) as *mut u32).write_unaligned(x23);
		(x12.wrapping_add(504usize) as *mut u32).write_unaligned(x48);
		(x12.wrapping_add(512usize) as *mut u32).write_unaligned(x24);
		(x12.wrapping_add(516usize) as *mut u32).write_unaligned(x49);
		(x12.wrapping_add(520usize) as *mut u32).write_unaligned(x25);
		(x12.wrapping_add(524usize) as *mut u32).write_unaligned(x50);
		(x12.wrapping_add(528usize) as *mut u32).write_unaligned(x26);
		(x12.wrapping_add(532usize) as *mut u32).write_unaligned(x51);
		(x12.wrapping_add(508usize) as *mut u32).write_unaligned(x20);
		(x12.wrapping_add(536usize) as *mut u32).write_unaligned(x27);
		(x12.wrapping_add(540usize) as *mut u32).write_unaligned(x21);
		if ((x17) != (0u32)) {
			(x12.wrapping_add(464usize) as *mut u32).write_unaligned(x17);
			let t66 = bits(&live);
			if t66 != 0 {
			    let j = 31 - t66.leading_zeros() as usize;
			    (x12.wrapping_add(468usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x22)[j]);
			}
			let t67 = bits(&live);
			if t67 != 0 {
			    let j = 31 - t67.leading_zeros() as usize;
			    (x12.wrapping_add(472usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x18)[j]);
			}
		}
		(arg5.wrapping_add(103u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add(492usize) as *const u32).read_unaligned().wrapping_sub(320u32));
		if ((x16) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x17);
		}
	}
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17d75b1609337e35(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: R<1> = R([x2[0]]);
	let t7 = t5 + cat_w(t6, Z1);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14: R<1> = R([vaddq_u32(x2[0], t13[0])]);
		x3 = R([vbslq_u32(t12[0], t14[0], x3[0])]);
		x4 = R([vbslq_u32(t12[0], x3[0], x4[0])]);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words1(x4);
					t21[j] = x4_j as u32;
					x4 = regs1(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 56);
			let t24: R<1> = R([vcltq_u32(x4[0], t23[0])]);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 56);
			let t27: R<1> = R([x4[0]]);
			let t28 = t26 + cat_w(t27, Z1);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31: R<1> = R([vcneq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t24[0], t31[0])]);
			t15 = R([vandq_u32(t15[0], t32[0])]);
			if !any(&t15) { break; }
			let t33: R<1> = R([vandq_u32(t15[0], live[0])]);
			let t34 = x4;
			x4 = R([vsubq_u32(x4[0], t33[0])]);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 56);
		let t37: R<1> = R([vcltq_u32(x4[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t12[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t12[0], t37[0])]);
		{
			let t41: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], x4[0], t38[0])]);
		}
		x5 = R([vbslq_u32(t12[0], t38[0], x5[0])]);
	}
	let t42: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t42) {
		x3 = R([vbslq_u32(t42[0], x2[0], x3[0])]);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 56);
		let t47: R<1>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
		} else {
			t47 = i10dfb54ebaf6a1b2(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = R([vbslq_u32(t42[0], t47[0], x5[0])]);
		x4 = R([vbslq_u32(t42[0], t47[0], x4[0])]);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x4[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(t42[0], t56[0])]);
		{
			res = R([vbslq_u32(t57[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t57[0])]);
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 56);
		let t60: R<1>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
			let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t65);
		} else {
			t60 = i44b6451f94dd9343(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t68 = splat(4294967295u32);
		let t69: R<1> = R([vceqq_u32(x6[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
		{
			res = R([vbslq_u32(t70[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], t70[0])]);
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72: R<1> = R([vcgeq_u32(x6[0], t71[0])]);
			let t73 = splat(56320u32);
			let t74: R<1> = R([vcltq_u32(x6[0], t73[0])]);
			let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 56);
			let t80: R<1> = R([vcltq_u32(t77[0], t79[0])]);
			let t81: R<1> = R([vandq_u32(t75[0], t80[0])]);
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 56);
			let t84: R<1> = R([x5[0]]);
			let t85 = t83 + cat_w(t84, Z1);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([vandq_u32(t81[0], t88[0])]);
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 56);
			let t92: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t93: R<1> = R([t92[0]]);
			let t94 = t91 + cat_w(t93, Z1);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vandq_u32(t89[0], t97[0])]);
			let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 56);
				let t102 = splat(2u32);
				let t103: R<1> = R([vaddq_u32(x5[0], t102[0])]);
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 56);
				let t106: R<1>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<2>, [u32; 16]>(t101);
					let t109 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
					let t110 = core::mem::transmute::<R<1>, [u32; 8]>(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t111);
				} else {
					t106 = i10dfb54ebaf6a1b2(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114: R<1> = R([vceqq_u32(x7[0], t68[0])]);
				let mut t115 = Z1;
				let t116: R<1> = R([vandq_u32(t99[0], t114[0])]);
				let t117: R<1> = R([vbicq_u32(t99[0], t114[0])]);
				{
					t115 = R([vbslq_u32(t116[0], t68[0], t115[0])]);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 56);
					let t120: R<1> = R([vaddq_u32(x5[0], t102[0])]);
					let t121: R<1>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
						let t124 = core::mem::transmute::<R<1>, [u32; 8]>(t120);
						let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = core::mem::transmute::<[u32; 8], R<1>>(t126);
					} else {
						t121 = i44b6451f94dd9343(l, lid0, t117, t119, t120, x7);
					}
					t115 = R([vbslq_u32(t117[0], t121[0], t115[0])]);
				}
				x8 = t115;
				let t129: R<1> = R([vcgeq_u32(x8[0], t73[0])]);
				let t130 = splat(57344u32);
				let t131: R<1> = R([vcltq_u32(x8[0], t130[0])]);
				let t132: R<1> = R([vandq_u32(t129[0], t131[0])]);
				let t133: R<1> = R([vandq_u32(t99[0], t132[0])]);
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t133[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t134: R<1> = R([vsubq_u32(x6[0], t71[0])]);
					let t135: R<1> = R([vshlq_u32(t134[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t136 = splat(65536u32);
					let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
					let t138: R<1> = R([vsubq_u32(x8[0], t73[0])]);
					let t139: R<1> = R([vaddq_u32(t137[0], t138[0])]);
					res = R([vbslq_u32(t133[0], t139[0], res[0])]);
					live = R([vbicq_u32(live[0], t133[0])]);
				}
			}
			if any(&live) {
				let t140: R<1>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = core::mem::transmute::<[u32; 8], R<1>>(t143);
				} else {
					t140 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t146 = Z1;
				let t147: R<1> = R([vandq_u32(live[0], t140[0])]);
				let t148: R<1> = R([vbicq_u32(live[0], t140[0])]);
				{
					t146 = R([vbslq_u32(t147[0], x6[0], t146[0])]);
				}
				{
					t146 = R([vbslq_u32(t148[0], t68[0], t146[0])]);
				}
				res = R([vbslq_u32(live[0], t146[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_list`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18020c1d9e92c5db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `ukl_atomic_or`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180af0dfdd45ddc3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(8 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(8 * r), x1[r]); }
	for j in 0..8 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((x0b as *mut u8).add(t1[j] as usize * 1) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180ca8d5ab5706b0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<1>) -> R<1> {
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
		let t6 = i53f67c9294f978b8(l, lid0, t0, x1b, x1i, x2, t5);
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
				let t58 = i53f67c9294f978b8(l, lid0, t40, x1b, x1i, x2, t57);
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

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i181ba078c8f3faeb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i061bd83fd2f3be87(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i061bd83fd2f3be87(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `po_close`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i183f3546037c22b0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: &mut R<2>, x3: &mut R<2>, x4: &mut R<2>) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		x5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x6 = 0u32;
		let mut t3 = t0;
		loop {
			let t4 = iota(x1i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t5, 64);
			let t7 = splat(x6);
			let t8: R<1> = R([vcltq_u32(t7[0], t6[0])]);
			t3 = R([vandq_u32(t3[0], t8[0])]);
			if !any(&t3) { break; }
			let mut t9 = Z1;
			let t10 = shr64((*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0], (x6 as u64) as u32);
			let t11 = splat(1u32);
			let t12: R<1> = R([vandq_u32(t10[0], t11[0])]);
			let t13 = ne64(cat_w(t12, Z1), splat64(0u64));
			let t14: R<1> = R([vandq_u32(t3[0], t13[0])]);
			if any(&t14) {
				t9 = R([vorrq_u32(t9[0], t14[0])]);
			}
			let t15: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t9[0])]);
			if any(&t15) {
				let t16 = splat(x6);
				let t17 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0];
				let t18 = ie810ec277b2d5012(l, lid0, t15, x0, x1b, x1i, t16, t17, &mut x7);
				let t19 = Z1;
				let t20: R<1> = R([vceqq_u32(x7[0], t19[0])]);
				let t21: R<1> = R([vbicq_u32(t15[0], t20[0])]);
				let mut t22: R<1> = t20;
				if any(&t21) {
					let t23 = splat(x6);
					let t24 = i14a77a64ed78465d(l, lid0, t21, x0, x1b, x1i, t23, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
					let t25: R<1> = R([vmvnq_u32(t24[0])]);
					t22 = R([vbslq_u32(t21[0], t25[0], t22[0])]);
				}
				let t26: R<1> = R([vandq_u32(t15[0], t22[0])]);
				if any(&t26) {
					t9 = R([vorrq_u32(t9[0], t26[0])]);
				}
				let t27: R<1> = R([vbicq_u32(vandq_u32(t15[0], live[0]), t9[0])]);
				if any(&t27) {
					let t28 = splat(x6);
					let t29 = ifcb3270e6f561d7c(l, lid0, t27, x0, x1b, x1i, t28, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
					let t30 = iota(0u32);
					let t31 = ix_on(t27, t30);
					let t32 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t31, 48);
					let t33: R<1> = R([vceqq_u32(t32[0], t19[0])]);
					let t34: R<1> = R([vandq_u32(t27[0], t33[0])]);
					{
						let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t34[0], t35[0], res[0])]);
						live = R([vbicq_u32(live[0], t34[0])]);
					}
					let t36: R<1> = R([vbicq_u32(vandq_u32(t27[0], live[0]), t9[0])]);
					if any(&t36) {
						let t37: R<2>;
						let t38 = bits(&t36);
						if t38.count_ones() <= 2 {
							let t39 = core::mem::transmute::<R<2>, [u32; 16]>((*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t40 = core::mem::transmute::<R<2>, [u32; 16]>((*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
							let mut t41 = [0u32; 16];
							let mut t42 = t38;
							while t42 != 0 {
								let j = t42.trailing_zeros() as usize;
								t42 &= t42 - 1;
								let t43: *const u8 = ((t29.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t44 = if970ca69a8884664(l, lid0, splat(u32::MAX), t43, (t39[8 + j] as u64) << 32 | t39[j] as u64, (t40[8 + j] as u64) << 32 | t40[j] as u64);
								let t45: u64 = t44;
								t41[j] = t45 as u32;
								t41[8 + j] = (t45 >> 32) as u32;
							}
							t37 = core::mem::transmute::<[u32; 16], R<2>>(t41);
						} else {
							t37 = i85081aa5721dca26(l, lid0, t36, t29.as_ptr() as *const u8, 0u32, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
						}
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t36[0], t37[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
						let t46 = ix_on(t36, t30);
						let t47 = ld_u64((t29.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t46, 48);
						let t48: R<2>;
						let t49 = bits(&t36);
						if t49.count_ones() <= 2 {
							let t50 = core::mem::transmute::<R<2>, [u32; 16]>((*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
							let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t47);
							let mut t52 = [0u32; 16];
							let mut t53 = t49;
							while t53 != 0 {
								let j = t53.trailing_zeros() as usize;
								t53 &= t53 - 1;
								let t54 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t50[8 + j] as u64) << 32 | t50[j] as u64, (t51[8 + j] as u64) << 32 | t51[j] as u64);
								let t55: u64 = t54;
								t52[j] = t55 as u32;
								t52[8 + j] = (t55 >> 32) as u32;
							}
							t48 = core::mem::transmute::<[u32; 16], R<2>>(t52);
						} else {
							t48 = i20b42e3bc53d17de(l, lid0, t36, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0], t47);
						}
						(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t36[0], t48[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
						let t56 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | splat64(1u64.wrapping_shl((x6 as u64) as u32));
						(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t36[0], t56[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
						let t57 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x5 = R([vbslq_u32(t36[0], t57[0], x5[0])]);
					}
				}
			}
			let t58: R<1> = R([vandq_u32(t3[0], live[0])]);
			let t59 = x6;
			x6 = x6.wrapping_add(1u32);
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t60: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t60) {
			let t61: R<1> = R([vmvnq_u32(x5[0])]);
			let t62: R<1> = R([vandq_u32(t60[0], t61[0])]);
			{
				let t63 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t62[0], t63[0], res[0])]);
				live = R([vbicq_u32(live[0], t62[0])]);
			}
		}
		let t64: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `ch_negates_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1892acaf9b159328(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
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
	x4 = i908827ea1b0c6400(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((2528u32.wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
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
				t3 = i117f5626ad8ee620(l, lid0, live, x0, x1, x2, x9, x4);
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

/// `consolidate_encsum_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18abce3cfdd2851d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3a552e4c8260414d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3a552e4c8260414d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18aeeecc77a5de85(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5fd46182117becb4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5fd46182117becb4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `replace_rows_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18b31b0c3312cd5e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13: *const u8 = t12.wrapping_add((((arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32) as u64) as usize);
			iab393d33c61eec29(l, lid0, live, t11, t13);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18bd3816eefd2f18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u32;
	x6 = x4.wrapping_shr(32u64 as u32) as u32;
	x7 = x6;
	x8 = x7.wrapping_mul(18446744072069020081u64 as u32);
	x9 = x5 ^ x8;
	x10 = x9.wrapping_shr(16u32 as u32);
	x11 = x9 ^ x10;
	x12 = x11.wrapping_mul(18446744071661406827u64 as u32);
	x13 = x12.wrapping_shr(13u32 as u32);
	x14 = x12 ^ x13;
	x15 = x14.wrapping_mul(18446744072681074229u64 as u32);
	x16 = x15.wrapping_shr(16u32 as u32);
	x17 = x15 ^ x16;
	x18 = x17.wrapping_mul(668265263u32);
	x19 = x18.wrapping_shr(15u32 as u32);
	x20 = x18 ^ x19;
	x21 = x17 as u64;
	x22 = x20 as u64;
	x23 = x22.wrapping_shl(32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18c01426f65d8c2e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [u8; 80] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	let t0 = iccf92246b536d40a(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	't1: loop {
		if !true { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		x7 = iee711960cdf35c4e(l, lid0, live, x4.as_mut_ptr() as *const u8);
		let t2 = splat(x6.wrapping_add(x7));
		let t3: R<1> = R([vcltq_u32(x1[0], t2[0])]);
		let t4 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t6) {
			let t7 = splat(x6);
			let t8: R<1> = R([vcgeq_u32(x1[0], t7[0])]);
			(*x3) = t8;
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(live[0], (*x3)[0])]);
			let t11: R<1> = R([vbicq_u32(live[0], (*x3)[0])]);
			if any(&t10) {
				let t12: R<1>;
				let t13 = bits(&t10);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 8];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t17 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), t16);
						t14[j] = t17;
					}
					t12 = core::mem::transmute::<[u32; 8], R<1>>(t14);
				} else {
					let t18: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t19 = ie713fe6cb41d6eb5(l, lid0, t10, t18);
					t12 = splat(t19);
				}
				let t20: R<1> = R([vaddq_u32(t12[0], x1[0])]);
				let t21 = splat(x6);
				let t22: R<1> = R([vsubq_u32(t20[0], t21[0])]);
				let t23: R<2>;
				let t24 = bits(&t10);
				if t24.count_ones() <= 2 {
					let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
					let mut t26 = [0u32; 16];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t29 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), t28, t25[j], 1u32);
						t26[j] = vgetq_lane_u32::<0>(t29[0]);
						t26[8 + j] = vgetq_lane_u32::<0>(t29[1]);
					}
					t23 = core::mem::transmute::<[u32; 16], R<2>>(t26);
				} else {
					let t30: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t31 = splat64(t30 as usize as u64);
					let t32 = splat(1u32);
					t23 = ib56d9c7a0af815c3(l, lid0, t10, t31, t22, t32);
				}
				let t33: R<1> = R([t23[0]]);
				t9 = R([vbslq_u32(t10[0], t33[0], t9[0])]);
			}
			{
				let t34 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t35: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				t9 = R([vbslq_u32(t11[0], t35[0], t9[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
			return res;
		}
		let t36 = splat(x6.wrapping_add(x7));
		x1 = R([vsubq_u32(x1[0], t36[0])]);
		let t37 = iccf92246b536d40a(l, lid0, live, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		if any(&live) { core::ptr::copy(t37.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		let t38 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res
}

/// `wv_add64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18dd5391171cd949(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>) {
	let mut x3 = Z1;
	let mut live = k;
	let t0 = x0 + splat64(x1 as u64);
	x3 = i71bb1b75f391f696(l, lid0, live, t0, x2);
	let t1: R<1> = R([vaddq_u32(x3[0], x2[0])]);
	let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = x0 + splat64(x1 as u64);
		let t5 = t4 + splat64(4u64);
		let t6 = splat(1u32);
		let t7 = i71bb1b75f391f696(l, lid0, t3, t5, t6);
	}
}

/// `po_estimate`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1908f47426c226e8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<2>, x6: &mut R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x18: [R<2>; 3] = [Z2; 3];
	let mut x20: [R<2>; 3] = [Z2; 3];
	let mut x12: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x7, mut x10, mut x11, mut x14, mut x17] = [Z1; 5];
	let [mut x8, mut x9, mut x13, mut x15, mut x16, mut x21] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = i01e2b1fbf53ce195(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(3u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4: R<2>;
		let t5 = bits(&t3);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
			let mut t7 = [0u32; 16];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t6[8 + j] as u64) << 32 | t6[j] as u64, 65536u64);
				let t10: u64 = t9;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t4 = core::mem::transmute::<[u32; 16], R<2>>(t7);
		} else {
			let t11 = splat64(65536u64);
			t4 = i10d091c8a05d7d02(l, lid0, t3, x5, t11);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x8 = splat64(0u64);
		x10 = t1;
		let t12 = splat(4294967295u32);
		x11 = t12;
		x12 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x12);
			let t15: R<1> = R([vcltq_u32(t14[0], x7[0])]);
			let t16 = splat(if x12 < 16u32 { u32::MAX } else { 0 });
			let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
			t13 = R([vandq_u32(t13[0], t17[0])]);
			if !any(&t13) { break; }
			let mut t18 = Z1;
			let t19: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x12 & 31) as i32)))]);
			let t20 = splat(1u32);
			let t21: R<1> = R([vandq_u32(t19[0], t20[0])]);
			let t22: R<1> = R([vceqq_u32(t21[0], t1[0])]);
			let t23: R<1> = R([vandq_u32(t13[0], t22[0])]);
			if any(&t23) {
				t18 = R([vorrq_u32(t18[0], t23[0])]);
			}
			let t24: R<1> = R([vbicq_u32(vandq_u32(t13[0], live[0]), t18[0])]);
			if any(&t24) {
				x14 = i08bf7150433689c5(l, lid0, t24, x0, x1b, x1i, x2, x12, &mut x13);
				iba69b6f30cac88b0(l, lid0, t24, a0, x3, x12, &mut x18);
				let t25 = splat(4u32);
				let t26: R<1> = R([vceqq_u32(x14[0], t25[0])]);
				let t27 = splat(5u32);
				let t28: R<1> = R([vceqq_u32(x14[0], t27[0])]);
				let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
				let t30: R<1> = R([vandq_u32(t24[0], t29[0])]);
				let mut t31: R<1> = t29;
				if any(&t30) {
					let t32 = icc7eb2fef15425eb(l, lid0, t30, a0, x3, x12, x13, &mut x15);
					t31 = R([vbslq_u32(t30[0], t32[0], t31[0])]);
				}
				let t33: R<1> = R([vandq_u32(t24[0], t31[0])]);
				{
					let t34: R<2>;
					let t35 = bits(&t33);
					if t35.count_ones() <= 2 {
						let t36 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let mut t37 = [0u32; 16];
						let mut t38 = t35;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t36[8 + j] as u64) << 32 | t36[j] as u64, 65536u64);
							let t40: u64 = t39;
							t37[j] = t40 as u32;
							t37[8 + j] = (t40 >> 32) as u32;
						}
						t34 = core::mem::transmute::<[u32; 16], R<2>>(t37);
					} else {
						let t41 = splat64(65536u64);
						t34 = i10d091c8a05d7d02(l, lid0, t33, x15, t41);
					}
					x16 = R(core::array::from_fn(|r| vbslq_u32(t33[0], t34[r], x16[r])));
					x17 = R([vbslq_u32(t33[0], t20[0], x17[0])]);
				}
				let t42: R<1> = R([vbicq_u32(t24[0], t31[0])]);
				{
					let t43 = eq64(x18[0], splat64(0u64));
					let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
					{
						let t45: R<2>;
						let t46 = bits(&t44);
						if t46.count_ones() <= 2 {
							let t47 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
							let mut t48 = [0u32; 16];
							let mut t49 = t46;
							while t49 != 0 {
								let j = t49.trailing_zeros() as usize;
								t49 &= t49 - 1;
								let t50 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t47[8 + j] as u64) << 32 | t47[j] as u64, 65536u64);
								let t51: u64 = t50;
								t48[j] = t51 as u32;
								t48[8 + j] = (t51 >> 32) as u32;
							}
							t45 = core::mem::transmute::<[u32; 16], R<2>>(t48);
						} else {
							let t52 = splat64(65536u64);
							t45 = i10d091c8a05d7d02(l, lid0, t44, x5, t52);
						}
						x16 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t45[r], x16[r])));
						x17 = R([vbslq_u32(t44[0], t25[0], x17[0])]);
					}
					let t53: R<1> = R([vbicq_u32(t42[0], t43[0])]);
					{
						let t54: R<2>;
						let t55 = bits(&t53);
						if t55.count_ones() <= 2 {
							let t56 = core::mem::transmute::<R<2>, [u32; 16]>(x18[2]);
							let mut t57 = [0u32; 16];
							let mut t58 = t55;
							while t58 != 0 {
								let j = t58.trailing_zeros() as usize;
								t58 &= t58 - 1;
								let t59 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t56[8 + j] as u64) << 32 | t56[j] as u64, 65536u64);
								let t60: u64 = t59;
								t57[j] = t60 as u32;
								t57[8 + j] = (t60 >> 32) as u32;
							}
							t54 = core::mem::transmute::<[u32; 16], R<2>>(t57);
						} else {
							let t61 = splat64(65536u64);
							t54 = i10d091c8a05d7d02(l, lid0, t53, x18[2], t61);
						}
						let (mut t62xl, mut t62xh, mut t62yl, mut t62yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t62xl.as_mut_ptr().add(0), t54[0]); vst1q_u32(t62xh.as_mut_ptr().add(0), t54[1]); vst1q_u32(t62yl.as_mut_ptr().add(0), x18[0][0]); vst1q_u32(t62yh.as_mut_ptr().add(0), x18[0][1]);
						for j in 0..8 { let q = (((t62xh[j] as u64) << 32 | t62xl[j] as u64) as u64).checked_div(((t62yh[j] as u64) << 32 | t62yl[j] as u64) as u64).unwrap_or(0) as u64; t62xl[j] = q as u32; t62xh[j] = (q >> 32) as u32; }
						let t63: R<1> = R([vld1q_u32(t62xl.as_ptr().add(0))]);
						let t64: R<1> = R([vld1q_u32(t62xh.as_ptr().add(0))]);
						let t65 = cat_w(t63, t64);
						x16 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t65[r], x16[r])));
						let t66 = splat(2u32);
						x17 = R([vbslq_u32(t53[0], t66[0], x17[0])]);
					}
				}
				let t67: R<1> = R([vceqq_u32(x11[0], t12[0])]);
				let t68 = lt64(x16, x8);
				let t69: R<1> = R([vorrq_u32(t67[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(t24[0], t69[0])]);
				{
					x8 = R(core::array::from_fn(|r| vbslq_u32(t70[0], x16[r], x8[r])));
					x10 = R([vbslq_u32(t70[0], x17[0], x10[0])]);
					let t71 = splat(x12);
					x11 = R([vbslq_u32(t70[0], t71[0], x11[0])]);
				}
			}
			let t72: R<1> = R([vandq_u32(t13[0], live[0])]);
			let t73 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x9 = x8;
		(*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x10[0], (*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0].0[0])]);
		x19 = 0u32;
		let mut t74 = live;
		loop {
			let t75 = splat(x19);
			let t76: R<1> = R([vcltq_u32(t75[0], x7[0])]);
			let t77 = splat(if x19 < 16u32 { u32::MAX } else { 0 });
			let t78: R<1> = R([vandq_u32(t76[0], t77[0])]);
			t74 = R([vandq_u32(t74[0], t78[0])]);
			if !any(&t74) { break; }
			let mut t79 = Z1;
			let t80: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x19 & 31) as i32)))]);
			let t81 = splat(1u32);
			let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
			let t83: R<1> = R([vceqq_u32(t82[0], t1[0])]);
			let t84 = splat(x19);
			let t85: R<1> = R([vceqq_u32(t84[0], x11[0])]);
			let t86: R<1> = R([vorrq_u32(t83[0], t85[0])]);
			let t87: R<1> = R([vandq_u32(t74[0], t86[0])]);
			if any(&t87) {
				t79 = R([vorrq_u32(t79[0], t87[0])]);
			}
			let t88: R<1> = R([vbicq_u32(vandq_u32(t74[0], live[0]), t79[0])]);
			if any(&t88) {
				iba69b6f30cac88b0(l, lid0, t88, a0, x3, x19, &mut x20);
				x21 = x20[1];
				let t89 = lt64(splat64(1u64), x21);
				let mut t90 = Z2;
				let t91: R<1> = R([vandq_u32(t88[0], t89[0])]);
				let t92: R<1> = R([vbicq_u32(t88[0], t89[0])]);
				{
					t90 = R(core::array::from_fn(|r| vbslq_u32(t91[0], x21[r], t90[r])));
				}
				{
					let t93 = splat64(1u64);
					t90 = R(core::array::from_fn(|r| vbslq_u32(t92[0], t93[r], t90[r])));
				}
				let (mut t94xl, mut t94xh, mut t94yl, mut t94yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t94xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t94xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t94yl.as_mut_ptr().add(0), t90[0]); vst1q_u32(t94yh.as_mut_ptr().add(0), t90[1]);
				for j in 0..8 { let q = (((t94xh[j] as u64) << 32 | t94xl[j] as u64) as u64).checked_div(((t94yh[j] as u64) << 32 | t94yl[j] as u64) as u64).unwrap_or(0) as u64; t94xl[j] = q as u32; t94xh[j] = (q >> 32) as u32; }
				let t95: R<1> = R([vld1q_u32(t94xl.as_ptr().add(0))]);
				let t96: R<1> = R([vld1q_u32(t94xh.as_ptr().add(0))]);
				let t97 = cat_w(t95, t96);
				x9 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t97[r], x9[r])));
			}
			let t98: R<1> = R([vandq_u32(t74[0], live[0])]);
			let t99 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], x9[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i190e9ae4ce8c7bf1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, x2);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x5 = id5fca817e27ac488(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = i021962cfc8765814(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x4[0])]);
	let t4 = id54357cdfcf8d192(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ibda2be0d5585d43e(l, lid0, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t9 = i8912502233fac193(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	{
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x7[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `replace_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i192b2e30f6049373(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8) {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x10, mut x15, mut x18, mut x22, mut x19_0, mut x23_0, mut x19_4, mut x23_4] = [Z1; 8];
	let mut live = splat(u32::MAX);
	x8 = a0 as u32;
	let t0: u32;
	if ((a1) != (0u32)) {
		t0 = 0u32;
	} else {
		t0 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x2);
	}
	x9 = t0;
	let t1 = Z1;
	x10 = t1;
	let mut t2: bool = a2 != 0u32;
	if !t2 {
		t2 = a1 != 0u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x8 != 4294967295u32;
	}
	let t4: u32;
	if t3 {
		t4 = iccbc2e91b7e306fc(l, lid0, splat(u32::MAX), arg0, x8);
	} else {
		t4 = 0u32;
	}
	x11 = t4;
	x12 = x4;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7: R<1> = R([vcltq_u32(t5[0], t6[0])]);
		if !all(&t7) { break; }
		let t8 = id736f5b3d36abc98(l, lid0, splat(u32::MAX), arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		x10 = R([vaddq_u32(x10[0], t8[0])]);
		x12 = x12.wrapping_add(x5);
	}
	let mut t9 = live;
	loop {
		let t10 = iota(x12);
		let t11 = splat(x11);
		let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
		t9 = R([vandq_u32(t9[0], t12[0])]);
		if !any(&t9) { break; }
		let t13 = id736f5b3d36abc98(l, lid0, t9, arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		let t14: R<1> = R([vaddq_u32(x10[0], t13[0])]);
		x10 = R([vbslq_u32(t9[0], t14[0], x10[0])]);
		let t15: R<1> = R([vandq_u32(t9[0], live[0])]);
		x12 = x12.wrapping_add(x5);
	}
	x13 = x4;
	loop {
		let t16 = iota(x13);
		let t17 = splat(x9);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i78c42ce45a8a51d3(l, lid0, splat(u32::MAX), arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		x10 = R([vaddq_u32(x10[0], t19[0])]);
		x13 = x13.wrapping_add(x5);
	}
	let mut t20 = live;
	loop {
		let t21 = iota(x13);
		let t22 = splat(x9);
		let t23: R<1> = R([vcltq_u32(t21[0], t22[0])]);
		t20 = R([vandq_u32(t20[0], t23[0])]);
		if !any(&t20) { break; }
		let t24 = i78c42ce45a8a51d3(l, lid0, t20, arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		let t25: R<1> = R([vaddq_u32(x10[0], t24[0])]);
		x10 = R([vbslq_u32(t20[0], t25[0], x10[0])]);
		let t26: R<1> = R([vandq_u32(t20[0], live[0])]);
		x13 = x13.wrapping_add(x5);
	}
	let t27 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x10, x4, x5, arg8);
	x10 = splat(t27);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t28 = iota(x4);
		let t29: R<1> = R([vceqq_u32(t28[0], t1[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31 = splat64(x3 as usize as u64);
			let t32 = i5e3ec8b09dba24e5(l, lid0, t30, t31, x10);
			let t33 = bits(&t30);
			if t33 != 0 {
			    let j = 31 - t33.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t32)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x15 = t1;
	x16 = 0u32;
	loop {
		if !(x16 < x11) { break; }
		x17 = x4.wrapping_add(x16);
		let t34 = iota(x17);
		let t35 = splat(x11);
		let t36: R<1> = R([vcltq_u32(t34[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(t36[0])]);
		if any(&t36) {
			let t39 = id736f5b3d36abc98(l, lid0, t36, arg0, x8, x17, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
			t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
		}
		{
			t37 = R([vbslq_u32(t38[0], t1[0], t37[0])]);
		}
		x18 = t37;
		let t40 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x18, x4, x5, arg8);
		let t41 = iota(0u32);
		x19_0 = ld_u32((t40.as_ptr() as *const u8) as *const u8, t41, 8);
		x19_4 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 8);
		let t42: R<1> = R([vcneq_u32(x18[0], t1[0])]);
		let t43 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
		if any(&t44) {
			let t45 = splat(x14);
			let t46: R<1> = R([vaddq_u32(t45[0], x15[0])]);
			let t47: R<1> = R([vaddq_u32(t46[0], x19_0[0])]);
			let t48 = id736f5b3d36abc98(l, lid0, t44, arg0, x8, x17, x2, a3, a1, x3, t47);
		}
		x15 = R([vaddq_u32(x15[0], x19_4[0])]);
		x16 = x16.wrapping_add(x5);
	}
	x20 = 0u32;
	loop {
		if !(x20 < x9) { break; }
		x21 = x4.wrapping_add(x20);
		let t49 = iota(x21);
		let t50 = splat(x9);
		let t51: R<1> = R([vcltq_u32(t49[0], t50[0])]);
		let mut t52 = Z1;
		let t53: R<1> = R([vmvnq_u32(t51[0])]);
		if any(&t51) {
			let t54 = i78c42ce45a8a51d3(l, lid0, t51, arg0, x8, x2, x21, a3, a4, 0u64 as u64 as usize as *const u8, t1);
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t1[0], t52[0])]);
		}
		x22 = t52;
		let t55 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x22, x4, x5, arg8);
		let t56 = iota(0u32);
		x23_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x23_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		let t57: R<1> = R([vcneq_u32(x22[0], t1[0])]);
		let t58 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t59: R<1> = R([vandq_u32(t57[0], t58[0])]);
		if any(&t59) {
			let t60 = splat(x14);
			let t61: R<1> = R([vaddq_u32(t60[0], x15[0])]);
			let t62: R<1> = R([vaddq_u32(t61[0], x23_0[0])]);
			let t63 = i78c42ce45a8a51d3(l, lid0, t59, arg0, x8, x2, x21, a3, a4, x3, t62);
		}
		x15 = R([vaddq_u32(x15[0], x23_4[0])]);
		x20 = x20.wrapping_add(x5);
	}
}

/// `chains_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i192ff2c97e23b13c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i49b9bc60d0ff60ed(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i49b9bc60d0ff60ed(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i194862ca826d451b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = if5c1a8d9aa4812fb(l, lid0, live, t5, t4, t6);
	let t7 = i3c9670dfa41a49a7(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8: R<1> = R([vceqq_u32(t7[0], x9[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = i6b371e870e33c626(l, lid0, t9, t17, x13);
		}
		let t18: R<1>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = i6b371e870e33c626(l, lid0, t9, t24, x8);
		}
		let t25: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		t10 = R([vbslq_u32(t9[0], t25[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<1>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = i6b371e870e33c626(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35: R<1> = R([vcltq_u32(t34[0], t27[0])]);
		let t36: R<1> = R([vandq_u32(t35[0], x14[0])]);
		t26 = R([vandq_u32(t26[0], t36[0])]);
		if !any(&t26) { break; }
		let t37 = ibcb6c675dcf544cc(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = ibcb6c675dcf544cc(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = R([vbslq_u32(t26[0], t39[0], x14[0])]);
		let t40: R<1> = R([vandq_u32(t26[0], live[0])]);
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1949ce74b563d1ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `by_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19643f5bde274112(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i4e99dd696fd2ddd3(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i4e99dd696fd2ddd3(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			let t8 = lt64s(x4, x5);
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `bloom_x`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i199f8be04ef62f9a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5: R<1>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = ib506404988dba191(l, lid0, t0, x0, x2);
		}
		let t11 = splat(16u32);
		let t12: R<1> = R([vceqq_u32(t5[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = R([vaddq_u32(x1[0], t13[0])]);
			let t16 = Z1;
			let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
			t14 = R([vbslq_u32(t13[0], t17[0], t14[0])]);
		}
		let t18: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			let t19 = splat(x2);
			res = R([vbslq_u32(t18[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t21 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `anti_rows_anti_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19b5a28e57a99615(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i361983a813197899(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i361983a813197899(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `packed_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19f055e2d0d50a2b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x6 = Z1;
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fc027e268e943d9(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = i9363505b8ca6b5ab(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i3fc027e268e943d9(l, lid0, live, x0, t4);
	x4 = i9363505b8ca6b5ab(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = ia79ce7418f96440c(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = ia79ce7418f96440c(l, lid0, live, t14, x1);
	let t17: R<1> = R([x6[0]]);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<1> = R([x6[0]]);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<1> = R([x6[0]]);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}


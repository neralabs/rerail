//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f11222f6092c9ac(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x3 = Z1;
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
		let t3 = i0b6c449cdedff4b9(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5: R<1> = R([vcgeq_u32(x2[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t5[0], t0[0])]);
		if any(&t6) {
			let t7 = splat(x4_48);
			let t8: R<1> = R([vcltq_u32(x2[0], t7[0])]);
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(t0[0], t8[0])]);
			let t11: R<1> = R([vbicq_u32(t0[0], t8[0])]);
			{
				t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
			}
			{
				t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
			}
			res = R([vbslq_u32(t0[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t0[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t12) {
			x3 = splat(x4_52);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		return res;
	}
	res
}

/// `wave_head_settle_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4a136e325143d7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `fx_removing`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f5df7cfa7757c6e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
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

/// `probe_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f8d55becd14de51(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x8] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i8606449c724b172b(l, lid0, t0, t3, x5);
		x7 = (x2 as u32) & 15u32;
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<1> = R([vtstq_u32(t7[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t0[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t0[0], t8[0])]);
		if any(&t10) {
			let mut t12 = splat(if x3 > 0u32 { u32::MAX } else { 0 });
			if (((x3) > (0u32))) {
				let t13 = ix_on(t10, t5);
				let t14 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t13, 80);
				let t15 = t14 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x7)) as u64);
				let t16 = lda_u64(t15, t10);
				t12 = ne64(t16, splat64(0u64));
			}
			let t17: R<1> = R([vshrq_n_u32::<31>(t12[0])]);
			t9 = R([vbslq_u32(t10[0], t17[0], t9[0])]);
		}
		if any(&t11) {
			let t18: R<1>;
			let t19 = bits(&t11);
			if t19.count_ones() <= 2 {
				let mut t20 = [0u32; 8];
				let mut t21 = t19;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t23 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t22, x2, x3);
					t20[j] = if t23 { u32::MAX } else { 0 };
				}
				t18 = core::mem::transmute::<[u32; 8], R<1>>(t20);
			} else {
				let t24 = splat64(x2);
				let t25 = splat(x3);
				t18 = iacd36fc02d8f000c(l, lid0, t11, t4.as_ptr() as *const u8, 0u32, t24, t25);
			}
			let t26: R<1> = R([vshrq_n_u32::<31>(t18[0])]);
			t9 = R([vbslq_u32(t11[0], t26[0], t9[0])]);
		}
		x8 = R([vtstq_u32(t9[0], t9[0])]);
		let mut t27 = Z2;
		let t28: R<1> = R([vandq_u32(t0[0], x8[0])]);
		let t29: R<1> = R([vbicq_u32(t0[0], x8[0])]);
		{
			let t30 = splat64(1u64);
			t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
		}
		if any(&t29) {
			let t31 = ix_on(t29, t5);
			let t32 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t31, 80);
			let t33 = ix_on(t29, t5);
			let t34 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t33, 80);
			let t35: R<1> = R([vsubq_u32(t32[0], t34[0])]);
			let t36 = cat_w(lo(t35), Z1);
			t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t36[r], t27[r])));
		}
		let t37 = x4 + t27;
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t37[r], x4[r])));
		let t38 = ix_on(t0, t5);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t38, 80);
		let t39: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x4;
	return res;
}

/// `wv_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fab11dbcd5c38d4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32) -> R<1> {
	let mut x13: u32 = 0;
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t1 = i432ee795c44c84ee(l, lid0, live, x11);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z1;
		let t5 = i23b969184acd88d8(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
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
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z1;
			t6 = i5eb6b67aede8ef98(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t16 = ie87b9e27d1fb4d24(l, lid0, live, x1, t15);
		}
		let t22 = Z1;
		let t23: R<1> = R([vceqq_u32(t16[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = splat(3u32);
			let t26: R<1> = R([vceqq_u32(x11[0], t25[0])]);
			let t27 = splat(4u32);
			let t28: R<1> = R([vceqq_u32(x11[0], t27[0])]);
			let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t24[0], t29[0])]);
			{
				let t31 = splat(1u32);
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vandq_u32(t24[0], live[0])]);
			if any(&t32) {
				let t33 = splat(1u32);
				let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
				let t35 = splat(2u32);
				let t36: R<1> = R([vcneq_u32(x11[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				let t38: R<1> = R([vandq_u32(t32[0], t37[0])]);
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = i23b969184acd88d8(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = R([vbslq_u32(t38[0], t40[0], res[0])]);
					live = R([vbicq_u32(live[0], t38[0])]);
				}
				let t41: R<1> = R([vandq_u32(t32[0], live[0])]);
				if any(&t41) {
					let t42: R<1>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 8];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = core::mem::transmute::<[u32; 8], R<1>>(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i5eb6b67aede8ef98(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = ie25ddbdbebf5c963(l, lid0, t41, arg0, x2, x12, x3);
					let t51: R<2>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[8 + j] = (t57 >> 32) as u32;
						}
						t51 = core::mem::transmute::<[u32; 16], R<2>>(t54);
					} else {
						t51 = iad27f547e8f12d89(l, lid0, t41, x2, x12);
					}
					let t58: R<1>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
						let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t62 = [0u32; 8];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t65 = ie84c2984cf147376(l, lid0, x1, t64, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = core::mem::transmute::<[u32; 8], R<1>>(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(168))]);
						let t68: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(168))]);
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = id67bac8229ae6200(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = R([vbslq_u32(t41[0], t58[0], res[0])]);
					live = R([vbicq_u32(live[0], t41[0])]);
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73: R<1> = R([vceqq_u32(x11[0], t72[0])]);
			let t74 = splat(2u32);
			let t75: R<1> = R([vceqq_u32(x11[0], t74[0])]);
			let t76: R<1> = R([vorrq_u32(t73[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			if any(&t77) {
				let t78 = iota(x8);
				let t79 = i66203369f83ff588(l, lid0, t77, arg0, x1, x4, x7, t78, x6);
				let t80 = ie3a9f7ad2da61949(l, lid0, t77, t79.as_ptr() as *const u8, 0u32, x9);
				res = R([vbslq_u32(t77[0], t80[0], res[0])]);
				live = R([vbicq_u32(live[0], t77[0])]);
			}
			if any(&live) {
				let t81 = splat(3u32);
				let t82: R<1> = R([vceqq_u32(x11[0], t81[0])]);
				let t83 = splat(4u32);
				let t84: R<1> = R([vceqq_u32(x11[0], t83[0])]);
				let t85: R<1> = R([vorrq_u32(t82[0], t84[0])]);
				let t86: R<1> = R([vandq_u32(live[0], t85[0])]);
				{
					res = R([vbslq_u32(t86[0], t72[0], res[0])]);
					live = R([vbicq_u32(live[0], t86[0])]);
				}
				if any(&live) {
					let t87 = splat64(0u64);
					let t88 = i23b969184acd88d8(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t87, t22);
					res = R([vbslq_u32(live[0], t88[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `consolidate_enckeys_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fba4befa421c624(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i77562e6054d87e7f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i77562e6054d87e7f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fefdd5928f98e54(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if ((x1) <= (1u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	if ((x1) == (2u32)) {
		let t0 = iafd2418960552b15(l, lid0, live, x0, x2);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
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
					let t9 = if1238c6aaf5a8fc7(l, lid0, splat(u32::MAX), x0, x2);
					t7[j] = vgetq_lane_u32::<0>(t9[0]);
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
			} else {
				t5 = if1238c6aaf5a8fc7(l, lid0, t3, x0, x2);
			}
			let t10 = splat(4294967295u32);
			let t11: R<1> = R([vcneq_u32(t5[0], t10[0])]);
			t4 = R([vbslq_u32(t3[0], t11[0], t4[0])]);
		}
		res = t4;
		return res;
	}
	if ((x1) == (3u32)) {
		let t12 = i158451c689b16b66(l, lid0, live, x0, x2);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15: R<1>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let mut t17 = [0u32; 8];
				let mut t18 = t16;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = if1238c6aaf5a8fc7(l, lid0, splat(u32::MAX), x0, x2);
					t17[j] = vgetq_lane_u32::<0>(t19[0]);
				}
				t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
			} else {
				t15 = if1238c6aaf5a8fc7(l, lid0, t13, x0, x2);
			}
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vcneq_u32(t15[0], t20[0])]);
			t14 = R([vbslq_u32(t13[0], t21[0], t14[0])]);
		}
		res = t14;
		return res;
	}
	if ((x1) == (4u32)) {
		let t22 = i1cba9b614f67d330(l, lid0, live, x0, x2);
		res = splat(if t22 != 0u32 { u32::MAX } else { 0 });
		return res;
	}
	if ((x1) == (5u32)) {
		x3 = splat64(0i64 as u64);
		let t23 = splat64(x0 as usize as u64);
		let t24 = splat(x2);
		let t25 = i8d241f19ec09f2d5(l, lid0, live, t23, t24, &mut x3);
		let t26: R<1> = R([vbicq_u32(live[0], t25[0])]);
		let mut t27: R<1> = t25;
		if any(&t26) {
			let t28: R<1>;
			let t29 = bits(&t26);
			if t29.count_ones() <= 2 {
				let mut t30 = [0u32; 8];
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t33 = i2efb769205b4f50e(l, lid0, x0, x2, t32);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t28 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				let t34 = splat64(x0 as usize as u64);
				let t35 = splat(x2);
				let t36 = iota(0u32);
				let t37: R<1> = R([vmulq_u32(t36[0], vdupq_n_u32(24))]);
				let t38: R<1> = R([vmulhiq_u32(t36[0], vdupq_n_u32(24))]);
				let t39 = cat_w(lo(t37), lo(t38));
				let t40 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t39;
				let t41 = cat_w(lo(t40), hi(t40));
				t28 = ibd40ceb45cf87a75(l, lid0, t26, t34, t35, t41);
			}
			t27 = R([vbslq_u32(t26[0], t28[0], t27[0])]);
		}
		res = t27;
		return res;
	}
	res = splat(if x2 == 0u32 { u32::MAX } else { 0 });
	return res;
}

/// `merge_encwords_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ff462046839a92d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib593f34075ff0641(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ibc991c97bc83e3d8(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i5f7fff3d3ad101e0(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x13, x10);
	}
}

/// `ic_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i800022d4b7c7e079(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = shr64(x1, 6u64 as u32);
	x3 = R([t0[0]]);
	let t1 = splat(63u32);
	x4 = R([vandq_u32(x1[0], t1[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x5 = lda_u64(t5, live);
	let t6: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	x6 = lda_u64(t9, live);
	let t10: R<1> = R([x4[0]]);
	let t11 = shrv64(x5, t10);
	let t12 = shl64(x6, 1u64 as u32);
	let t13: R<1> = R([vsubq_u32(t1[0], x4[0])]);
	let t14: R<1> = R([t13[0]]);
	let t15 = shlv64(t12, t14);
	let t16 = t11 | t15;
	res = t16 & x2;
	return res;
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802454d4e888592b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80bbb10da8387740(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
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
			if7e9bece56f26c96(l, lid0, t34, t38, 1u32);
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

/// `i128_bottom`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80c55c8148687ae7(l: &Launch, lid0: u32, k: R<1>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = 0u64;
	x0_8 = (-9223372036854775807i64).wrapping_sub(1i64);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d297bd6c8e7a1c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: &mut [R<1>; 4]) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t1: R<1> = R([(*x2)[t0][0]]);
		let t2 = shl64(cat_w(t1, Z1), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7: R<1> = R([veorq_u32(x0[0], t5[0])]);
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = R([t11[0]]);
	return res;
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80ebbc824f838156(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810d938260f55650(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `phase_bloom_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8112210e92a1cc94(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, arg5: *const u8) {
    let a0: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	x4 = 0u32;
	x5 = ic2fb3db72f4cba9e(l, lid0, live, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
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
				let t6 = i05d2dbd38ed457a9(l, lid0, splat(u32::MAX), a0);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
		} else {
			let t7 = i05d2dbd38ed457a9(l, lid0, t0, a0);
			t2 = splat(t7);
		}
		x6 = t2;
		x7 = ifbf29e6a87ce9f48(l, lid0, t0, arg5, 1u32, 64u32, 64u32);
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x6[0])]);
		let t10 = splat(64u32);
		x8 = i54fb8c1b97ac96db(l, lid0, t0, arg5, 1u32, t9, t10);
		let t11 = splat(4294967295u32);
		let t12: R<1> = R([vceqq_u32(x7[0], t11[0])]);
		let t13: R<1> = R([vceqq_u32(x8[0], t11[0])]);
		let t14: R<1> = R([vorrq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t16) {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t18[j], t19[j], t20[j], 8u32);
				}
			} else {
				i2fda202160dbcb07(l, lid0, t16, x1, x7, x8, x6, 8u32);
			}
			let t22: R<1>;
			let t23 = bits(&t16);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i9868e50c257ca2a9(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
					t24[j] = t26;
				}
				t22 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				let t27 = i9868e50c257ca2a9(l, lid0, t16, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
				t22 = splat(t27);
			}
			let t28: R<1> = R([vmulq_u32(t8[0], t22[0])]);
			let t29 = splat(400u32);
			let t30: R<1> = R([vaddq_u32(t29[0], t28[0])]);
			let t31 = cat_w(lo(x7), Z1);
			let t32 = words1(t30);
			stj_u64(t16, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
		}
		let t33: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t34 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
}

/// `cache_is_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811c2976aac694ba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = iedeb92724043aa38(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `merge_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8121c0e569c48492(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6399917cc34b4fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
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

/// `wv_memo_counts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8127d746dd807508(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x4) >= (64u32)) {
		return;
	}
	x6 = 0u32;
	't0: loop {
		if !(x6 < x3) { break; }
		't1: {
			let t2 = ida1ddee9d697f8f3(l, lid0, live, x1, x6, 3u32);
			x7 = (x1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned();
			let t3 = ida1ddee9d697f8f3(l, lid0, live, x1, x6, 0u32);
			x8 = (x1.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned();
			let mut t4: bool = x7.wrapping_shr(28u32 as u32) != x5;
			if !t4 {
				t4 = x8 == 4294967295u32;
			}
			if t4 {
				break 't1;
			}
			x9 = 336u32.wrapping_add(1704u32.wrapping_mul(x8)).wrapping_add(4u32.wrapping_mul(x4));
			x10 = (x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *const u32).read_unaligned();
			let t5: u32;
			if ((x10) == (4294967295u32)) {
				t5 = x10;
			} else {
				t5 = x10.wrapping_add(1u32);
			}
			(x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *mut u32).write_unaligned(t5);
			let t6 = i72c8acca3779576b(l, lid0, live, x0, x1, x6, x4);
			if !(t6) {
				x11 = ((x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_add((x7 & 268435455u32) as u64);
				let t7: u32;
				if ((x11) > (4294967295u64)) {
					t7 = 4294967295u32;
				} else {
					t7 = x11 as u32;
				}
				(x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *mut u32).write_unaligned(t7);
			}
		}
		let t8 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `entry_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i812924939c0dbe85(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x1) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814a10425bec4c3e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x5 = (x3 as *const u64).read_unaligned().wrapping_shr((x4 as u64) as u32);
	let mut t0: bool = x4 != 0u32;
	if t0 {
		t0 = x4.wrapping_add(x2.wrapping_mul(8u32)) > 64u32;
	}
	let t1: u64;
	if t0 {
		t1 = x5 | (x3.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned().wrapping_shl((64u32.wrapping_sub(x4) as u64) as u32);
	} else {
		t1 = x5;
	}
	res = t1;
	return res;
}

/// `src_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814f84ff8db800a1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i233d0d84a711d64c(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x3[0]), vreinterpretq_s32_u32(t0[0]))]);
	let t2: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t3: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	res = R([vorrq_u32(t1[0], t4[0])]);
	return res;
}

/// `consolidate_sort_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i815b680a5681f277(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i8c282d9d0c648f8f(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `enc_slope`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8173a8c2b63de0e2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x3_0, mut x3_8] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(0i64 as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = i26eb9fbcfa37d8df(l, lid0, live, x1);
		let t5 = i26eb9fbcfa37d8df(l, lid0, live, x0);
		let t6 = iea16b1e97f0ac810(l, lid0, live, t4.as_ptr() as *const u8, 0u32, t5.as_ptr() as *const u8, 0u32);
		let t7 = iota(0u32);
		let t8 = ix_on(live, t7);
		x3_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t8, 16);
		let t9 = ix_on(live, t7);
		x3_8 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 16);
		x4 = lt64s(x3_8, splat64(0i64 as u64));
		let t10 = i0c3af27f6c67a55e(l, lid0, live, 0i64);
		let mut t11 = [[0u8; 16]; 8];
		let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
		let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
		for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
		let t14 = i434faa4ceb7b98e4(l, lid0, live, t10.as_ptr(), t11.as_ptr() as *const u8, 0u32);
		let mut t15 = [[0u8; 16]; 8];
		let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
		let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
		for j in 0..8 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[8 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		let t18 = i927d5541c11323ba(l, lid0, live, x4, t14.as_ptr() as *const u8, 0u32, t15.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t7);
		x3_0 = ld_u64((t18.as_ptr() as *const u8) as *const u8, t19, 16);
		let t20 = ix_on(live, t7);
		x3_8 = ld_u64((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 16);
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(x2[0], t21[0])]);
		x5 = cat_w(lo(t22), Z1);
		x6 = shl64(x3_0, 16u64 as u32);
		x7 = shr64(x3_0, 48u64 as u32);
		let (mut t23xl, mut t23xh, mut t23yl, mut t23yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t23xl.as_mut_ptr().add(0), x7[0]); vst1q_u32(t23xh.as_mut_ptr().add(0), x7[1]); vst1q_u32(t23yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t23yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t23xh[j] as u64) << 32 | t23xl[j] as u64) as u64).checked_rem(((t23yh[j] as u64) << 32 | t23yl[j] as u64) as u64).unwrap_or(0) as u64; t23xl[j] = q as u32; t23xh[j] = (q >> 32) as u32; }
		let t24: R<1> = R([vld1q_u32(t23xl.as_ptr().add(0))]);
		let t25: R<1> = R([vld1q_u32(t23xh.as_ptr().add(0))]);
		x8 = cat_w(t24, t25);
		let t26 = shl64(x8, 32u64 as u32);
		let t27 = shr64(x6, 32u64 as u32);
		x9 = t26 | t27;
		let (mut t28xl, mut t28xh, mut t28yl, mut t28yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t28xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t28xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t28yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t28yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t28xh[j] as u64) << 32 | t28xl[j] as u64) as u64).checked_div(((t28yh[j] as u64) << 32 | t28yl[j] as u64) as u64).unwrap_or(0) as u64; t28xl[j] = q as u32; t28xh[j] = (q >> 32) as u32; }
		let t29: R<1> = R([vld1q_u32(t28xl.as_ptr().add(0))]);
		let t30: R<1> = R([vld1q_u32(t28xh.as_ptr().add(0))]);
		x10 = cat_w(t29, t30);
		let (mut t31xl, mut t31xh, mut t31yl, mut t31yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t31xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t31xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t31yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t31yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t31xh[j] as u64) << 32 | t31xl[j] as u64) as u64).checked_rem(((t31yh[j] as u64) << 32 | t31yl[j] as u64) as u64).unwrap_or(0) as u64; t31xl[j] = q as u32; t31xh[j] = (q >> 32) as u32; }
		let t32: R<1> = R([vld1q_u32(t31xl.as_ptr().add(0))]);
		let t33: R<1> = R([vld1q_u32(t31xh.as_ptr().add(0))]);
		x8 = cat_w(t32, t33);
		let t34 = shl64(x8, 32u64 as u32);
		let t35 = splat(4294967295u32);
		let t36: R<1> = R([vandq_u32(x6[0], t35[0])]);
		x9 = t34 | cat_w(t36, Z1);
		let t37 = shl64(x10, 32u64 as u32);
		let (mut t38xl, mut t38xh, mut t38yl, mut t38yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t38xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t38xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t38yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t38yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t38xh[j] as u64) << 32 | t38xl[j] as u64) as u64).checked_div(((t38yh[j] as u64) << 32 | t38yl[j] as u64) as u64).unwrap_or(0) as u64; t38xl[j] = q as u32; t38xh[j] = (q >> 32) as u32; }
		let t39: R<1> = R([vld1q_u32(t38xl.as_ptr().add(0))]);
		let t40: R<1> = R([vld1q_u32(t38xh.as_ptr().add(0))]);
		let t41 = cat_w(t39, t40);
		x11 = t37 | t41;
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], x4[0])]);
		{
			let t45 = splat64(0u64) - x11;
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		{
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], x11[r], t42[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_runs_shape_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8173ce7b6f0c2fdd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `layer_reading`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81a6735c034b680e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: &mut [R<2>; 3]) -> R<1> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = i70926e701b833e67(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 80);
		let t6 = i55ddaba9acc85652(l, lid0, t1, t5, x3, x4, &mut (*x2));
		t2 = R([vbslq_u32(t1[0], t6[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `sk_labels_begin`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81cd153d6211179d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `wv_compare`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8228aa2bb06dde08(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if ((x0) == (0u32)) {
		res = x1 == x2;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1 != x2;
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 < x2;
		return res;
	}
	if ((x0) == (3u32)) {
		res = x1 <= x2;
		return res;
	}
	if ((x0) == (4u32)) {
		res = x1 > x2;
		return res;
	}
	res = x1 >= x2;
	return res;
}

/// `ukl_sg_sum`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82364be371bf28a3(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ifdfcf46e126f7f02(l, lid0, live, x0);
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8262c88851a82d87(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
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
		let t13 = splat(480u32);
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
			let t32 = i63bb7d88164dfb91(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t34 = ne64(t32, (*x5)[t33]);
			let t35: R<1> = R([vandq_u32(t28[0], t34[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t38 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		let t39: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t39) {
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t39[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
	}
	if any(&live) {
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, x2, t44[j]);
				let t48: u64 = t47 as usize as u64;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
		} else {
			t41 = i4f1e80375c560e64(l, lid0, live, x0, x2, x3);
		}
		x12 = t41;
		let t49 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t50 = live;
		loop {
			let t51 = splat(x13);
			let t52: R<1> = R([vcltq_u32(t51[0], x6[0])]);
			t50 = R([vandq_u32(t50[0], t52[0])]);
			if !any(&t50) { break; }
			let t53: R<2>;
			let t54 = bits(&t50);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let t56 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t57 = [0u32; 16];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], x13);
					let t60: u64 = t59 as u64;
					t57[j] = t60 as u32;
					t57[8 + j] = (t60 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 16], R<2>>(t57);
			} else {
				let t61 = splat(x13);
				t53 = ida10d64194e4ab8c(l, lid0, t50, x12, x7, t61);
			}
			let t62 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t63 = ne64(t53, (*x5)[t62]);
			let t64: R<1> = R([vandq_u32(t50[0], t63[0])]);
			{
				let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t64[0], t65[0], res[0])]);
				live = R([vbicq_u32(live[0], t64[0])]);
			}
			let t66: R<1> = R([vandq_u32(t50[0], live[0])]);
			let t67 = x13;
			x13 = x13.wrapping_add(1u32);
			t50 = R([vandq_u32(t50[0], live[0])]);
		}
		if any(&live) {
			let t68 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `phase_seal`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i829ce516c3874bad(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = i51ca57f8c0a59267(l, lid0, live, x0, x2);
		x5 = i089732c819d78a5d(l, lid0, live, t0.as_ptr());
		let t1 = i5f24ed675e925d7d(l, lid0, live, x2);
		x6 = iae1f517d99912b43(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x2);
		let t3 = iae1f517d99912b43(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		let t4: u64;
		if ((a1) != (4294967295u32)) {
			let t5 = i23fa898e87babca6(l, lid0, live, a2, a1);
			t4 = (t5.wrapping_add(384usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		(x2.wrapping_add(384usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(t4));
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(56u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t6 = i31094903b6b44f74(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t6 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t7: u32;
	if ((x4) == (0u32)) {
		t7 = ie1516f91b8819a19(l, lid0, live, a2, a1, x5.wrapping_add(x6));
	} else {
		t7 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t7 as u64);
	let t8 = idb16c44b2d552bb4(l, lid0, live, a3);
	(x3.wrapping_add(368usize) as *mut u64).write_unaligned(t8 as u64);
}

/// `packed_perm`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82c196956b6d4d35(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 40u32, 8u32);
	x2 = x0.wrapping_add((t0 as u64) as usize);
	x3 = 0u32;
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	't1: loop {
		if !(x3 < x4) { break; }
		if (((x2.wrapping_add((((x3).wrapping_mul(200u32)) as u64) as usize).wrapping_add(0usize) as *const u32).read_unaligned()) == (x1)) {
			res = x2.wrapping_add((x3.wrapping_mul(200u32) as u64) as usize);
			return res;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 0u64 as u64 as usize as *const u8;
	return res;
}

/// `po_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82c9361dd45aeaae(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>, x3: R<1>, x4: &mut R<2>, x5: *const u8, x6: bool, x7: &mut R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x8, mut x12, mut x15, mut x17, mut x19, mut x21, mut x23, mut x25, mut x26, mut x27, mut x28, mut x20_24, mut x20_28] = [Z1; 13];
	let [mut x9, mut x10, mut x11, mut x13, mut x20_0, mut x20_8, mut x20_16] = [Z2; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x8 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 56);
	let t2 = splat64(0u64);
	x9 = t2;
	x10 = splat64(65536u64);
	x11 = t2;
	let t3 = Z1;
	x12 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t4, 56);
	let t6 = splat(64u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let mut t8 = Z2;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11 = splat64(18446744073709551615u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t8[r])));
	}
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t12, 56);
		let t14: R<1> = R([t13[0]]);
		let t15 = shlv64(splat64(1u64), t14);
		let t16 = t15 - splat64(1u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t16[r], t8[r])));
	}
	x13 = t8;
	if x6 {
		x14 = 0u32;
		loop {
			if !(x14 < 64u32) { break; }
			let t17 = splat(88u32);
			let t18: R<1> = R([vaddq_u32(x8[0], t17[0])]);
			let t19 = splat(x14);
			let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
			let t21 = splat(0u8 as u32);
			let t22 = words1(t20);
			stj_u8(live, t21, |j| (x5 as *mut u8).add(t22[j] as usize * 1));
			let t23 = splat(152u32);
			let t24: R<1> = R([vaddq_u32(x8[0], t23[0])]);
			let t25 = splat(4u32.wrapping_mul(x14));
			let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
			let t27 = words1(t26);
			stj_u32(live, t3, |j| (x5 as *mut u8).add(t27[j] as usize * 1));
			let t28 = x14;
			x14 = x14.wrapping_add(1u32);
		}
	}
	let mut t29 = live;
	loop {
		let t30 = ne64(x2, x13);
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let mut t31 = Z1;
		x15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x16 = 0u32;
		let mut t32 = t29;
		loop {
			let t33 = ix_on(t32, t0);
			let t34 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t33, 56);
			let t35 = splat(x16);
			let t36: R<1> = R([vcltq_u32(t35[0], t34[0])]);
			t32 = R([vandq_u32(t32[0], t36[0])]);
			if !any(&t32) { break; }
			let mut t37 = Z1;
			let t38 = shr64(x2, (x16 as u64) as u32);
			let t39 = splat(1u32);
			let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
			let t41 = ne64(cat_w(t40, Z1), splat64(0u64));
			let t42: R<1> = R([vandq_u32(t32[0], t41[0])]);
			if any(&t42) {
				t37 = R([vorrq_u32(t37[0], t42[0])]);
			}
			let t43: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t37[0])]);
			if any(&t43) {
				let t44 = splat(x16);
				let t45 = i13e48d629d437611(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x17);
				let t46: R<1> = R([vceqq_u32(x17[0], t3[0])]);
				let t47: R<1> = R([vandq_u32(t43[0], t46[0])]);
				if any(&t47) {
					t37 = R([vorrq_u32(t37[0], t47[0])]);
				}
				let t48: R<1> = R([vbicq_u32(vandq_u32(t43[0], live[0]), t37[0])]);
				if any(&t48) {
					let t49 = splat(x16);
					let t50 = i3c15de4b829bf714(l, lid0, t48, x0, x1b, x1i, t49, x2);
					let t51 = iota(0u32);
					let t52 = ix_on(t48, t51);
					let t53 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t52, 32);
					let t54: R<1> = R([vceqq_u32(t53[0], t3[0])]);
					let t55: R<1> = R([vandq_u32(t48[0], t54[0])]);
					{
						let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t55[0], t56[0], res[0])]);
						live = R([vbicq_u32(live[0], t55[0])]);
					}
					let t57: R<1> = R([vbicq_u32(vandq_u32(t48[0], live[0]), t37[0])]);
					if any(&t57) {
						let t58: R<2>;
						let t59 = bits(&t57);
						if t59.count_ones() <= 2 {
							let mut t60 = [0u32; 16];
							let mut t61 = t59;
							while t61 != 0 {
								let j = t61.trailing_zeros() as usize;
								t61 &= t61 - 1;
								let t62: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
								let t63 = ie35f1c841d0b9f65(l, lid0, splat(u32::MAX), t62);
								let t64: u64 = t63;
								t60[j] = t64 as u32;
								t60[8 + j] = (t64 >> 32) as u32;
							}
							t58 = core::mem::transmute::<[u32; 16], R<2>>(t60);
						} else {
							t58 = if4789d3d0b575e6e(l, lid0, t57, t50.as_ptr() as *const u8, 0u32);
						}
						let t65: R<2>;
						let t66 = bits(&t57);
						if t66.count_ones() <= 2 {
							let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t68 = core::mem::transmute::<R<2>, [u32; 16]>(t58);
							let mut t69 = [0u32; 16];
							let mut t70 = t66;
							while t70 != 0 {
								let j = t70.trailing_zeros() as usize;
								t70 &= t70 - 1;
								let t71 = i1f49ad4760a86899(l, lid0, splat(u32::MAX), (t67[8 + j] as u64) << 32 | t67[j] as u64, (t68[8 + j] as u64) << 32 | t68[j] as u64);
								let t72: u64 = t71;
								t69[j] = t72 as u32;
								t69[8 + j] = (t72 >> 32) as u32;
							}
							t65 = core::mem::transmute::<[u32; 16], R<2>>(t69);
						} else {
							t65 = i08faa7ee0f53be57(l, lid0, t57, x10, t58);
						}
						let t73: R<2>;
						let t74 = bits(&t57);
						if t74.count_ones() <= 2 {
							let t75 = core::mem::transmute::<R<2>, [u32; 16]>(x9);
							let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t65);
							let mut t77 = [0u32; 16];
							let mut t78 = t74;
							while t78 != 0 {
								let j = t78.trailing_zeros() as usize;
								t78 &= t78 - 1;
								let t79 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t75[8 + j] as u64) << 32 | t75[j] as u64, (t76[8 + j] as u64) << 32 | t76[j] as u64);
								let t80: u64 = t79;
								t77[j] = t80 as u32;
								t77[8 + j] = (t80 >> 32) as u32;
							}
							t73 = core::mem::transmute::<[u32; 16], R<2>>(t77);
						} else {
							t73 = ifb0ed58d024ed8fa(l, lid0, t57, x9, t65);
						}
						x9 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t73[r], x9[r])));
						let t81 = ix_on(t57, t51);
						let t82 = ld_u64((t50.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t81, 32);
						let t83: R<2>;
						let t84 = bits(&t57);
						if t84.count_ones() <= 2 {
							let t85 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t82);
							let mut t87 = [0u32; 16];
							let mut t88 = t84;
							while t88 != 0 {
								let j = t88.trailing_zeros() as usize;
								t88 &= t88 - 1;
								let t89 = i1f49ad4760a86899(l, lid0, splat(u32::MAX), (t85[8 + j] as u64) << 32 | t85[j] as u64, (t86[8 + j] as u64) << 32 | t86[j] as u64);
								let t90: u64 = t89;
								t87[j] = t90 as u32;
								t87[8 + j] = (t90 >> 32) as u32;
							}
							t83 = core::mem::transmute::<[u32; 16], R<2>>(t87);
						} else {
							t83 = i08faa7ee0f53be57(l, lid0, t57, x10, t82);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t83[r], x10[r])));
						if x6 {
							let t91 = ix_on(t57, t51);
							let t92 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t91, 32);
							let t93: R<1> = R([vandq_u32(t92[0], vdupq_n_u32(255))]);
							let t94 = splat(88u32);
							let t95: R<1> = R([vaddq_u32(x8[0], t94[0])]);
							let t96 = splat(x16);
							let t97: R<1> = R([vaddq_u32(t95[0], t96[0])]);
							let t98 = words1(t97);
							stj_u8(t57, t93, |j| (x5 as *mut u8).add(t98[j] as usize * 1));
							let t99 = ix_on(t57, t51);
							let t100 = ld_u64((t50.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t99, 32);
							let t101 = lt64(splat64(4294967295u64), t100);
							let mut t102 = Z1;
							let t103: R<1> = R([vandq_u32(t57[0], t101[0])]);
							let t104: R<1> = R([vbicq_u32(t57[0], t101[0])]);
							{
								let t105 = splat(4294967295u32);
								t102 = R([vbslq_u32(t103[0], t105[0], t102[0])]);
							}
							if any(&t104) {
								let t106 = ix_on(t104, t51);
								let t107 = ld_u64((t50.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t106, 32);
								let t108: R<1> = R([t107[0]]);
								t102 = R([vbslq_u32(t104[0], t108[0], t102[0])]);
							}
							let t109 = splat(152u32);
							let t110: R<1> = R([vaddq_u32(x8[0], t109[0])]);
							let t111 = splat(4u32.wrapping_mul(x16));
							let t112: R<1> = R([vaddq_u32(t110[0], t111[0])]);
							let t113 = words1(t112);
							stj_u32(t57, t102, |j| (x5 as *mut u8).add(t113[j] as usize * 1));
						}
						let t114 = x2 | splat64(1u64.wrapping_shl((x16 as u64) as u32));
						x2 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t114[r], x2[r])));
						let t115 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x15 = R([vbslq_u32(t57[0], t115[0], x15[0])]);
					}
				}
			}
			let t116: R<1> = R([vandq_u32(t32[0], live[0])]);
			let t117 = x16;
			x16 = x16.wrapping_add(1u32);
			t32 = R([vandq_u32(t32[0], live[0])]);
		}
		let t118: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t31[0])]);
		if any(&t118) {
			let t119: R<1> = R([vandq_u32(t118[0], x15[0])]);
			if any(&t119) {
				t31 = R([vorrq_u32(t31[0], t119[0])]);
			}
			let t120: R<1> = R([vbicq_u32(vandq_u32(t118[0], live[0]), t31[0])]);
			if any(&t120) {
				let t121 = splat(4294967295u32);
				x19 = t121;
				x20_0 = t2;
				x20_8 = t2;
				x20_16 = t2;
				x20_24 = t3;
				x20_28 = t3;
				x21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x22 = 0u32;
				let mut t122 = t120;
				loop {
					let t123 = splat(if x22 < 64u32 { u32::MAX } else { 0 });
					t122 = R([vandq_u32(t122[0], t123[0])]);
					if !any(&t122) { break; }
					let mut t124 = Z1;
					let t125 = splat(2u32);
					let t126: R<1> = R([vceqq_u32(x3[0], t125[0])]);
					let mut t127 = Z1;
					let t128: R<1> = R([vandq_u32(t122[0], t126[0])]);
					let t129: R<1> = R([vbicq_u32(t122[0], t126[0])]);
					if any(&t128) {
						let t130 = ix_on(t128, t0);
						let t131 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t130, 56);
						let t132 = splat(24u32);
						let t133: R<1> = R([vaddq_u32(x8[0], t132[0])]);
						let t134 = splat(x22);
						let t135: R<1> = R([vaddq_u32(t133[0], t134[0])]);
						let t136: R<1> = R([t135[0]]);
						let t137 = t131 + cat_w(t136, Z1);
						let t138 = lda_u8(t137, t128);
						t127 = R([vbslq_u32(t128[0], t138[0], t127[0])]);
					}
					{
						let t139 = splat(x22);
						t127 = R([vbslq_u32(t129[0], t139[0], t127[0])]);
					}
					x23 = t127;
					let t140 = ix_on(t122, t0);
					let t141 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t140, 56);
					let t142: R<1> = R([vcgeq_u32(x23[0], t141[0])]);
					let t143: R<1> = R([x23[0]]);
					let t144 = shrv64(x2, t143);
					let t145 = splat(1u32);
					let t146: R<1> = R([vandq_u32(t144[0], t145[0])]);
					let t147 = ne64(cat_w(t146, Z1), splat64(0u64));
					let t148: R<1> = R([vorrq_u32(t142[0], t147[0])]);
					let t149: R<1> = R([vbicq_u32(t122[0], t148[0])]);
					let mut t150: R<1> = t148;
					if any(&t149) {
						let t151 = if62a8a9720c34b2a(l, lid0, t149, x0, x1b, x1i, x23);
						let t152: R<1> = R([vmvnq_u32(t151[0])]);
						t150 = R([vbslq_u32(t149[0], t152[0], t150[0])]);
					}
					let t153: R<1> = R([vandq_u32(t122[0], t150[0])]);
					if any(&t153) {
						t124 = R([vorrq_u32(t124[0], t153[0])]);
					}
					let t154: R<1> = R([vbicq_u32(vandq_u32(t122[0], live[0]), t124[0])]);
					if any(&t154) {
						let t155 = i3c15de4b829bf714(l, lid0, t154, x0, x1b, x1i, x23, x2);
						let t156 = iota(0u32);
						let t157 = ix_on(t154, t156);
						let t158 = ld_u32((t155.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t157, 32);
						let t159: R<1> = R([vceqq_u32(t158[0], t3[0])]);
						let t160: R<1> = R([vandq_u32(t154[0], t159[0])]);
						{
							let t161 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t160[0], t161[0], res[0])]);
							live = R([vbicq_u32(live[0], t160[0])]);
						}
						let t162: R<1> = R([vbicq_u32(vandq_u32(t154[0], live[0]), t124[0])]);
						if any(&t162) {
							let t163 = i13e48d629d437611(l, lid0, t162, x0, x1b, x1i, x23, x2, &mut x25);
							x26 = R([vcneq_u32(t163[0], t3[0])]);
							let t164: R<1> = R([vceqq_u32(x19[0], t121[0])]);
							let mut t165 = Z1;
							let t166: R<1> = R([vandq_u32(t162[0], t164[0])]);
							let t167: R<1> = R([vbicq_u32(t162[0], t164[0])]);
							{
								let t168 = splat(1i32 as u32);
								t165 = R([vbslq_u32(t166[0], t168[0], t165[0])]);
							}
							if any(&t167) {
								let t169: R<1> = R([vcneq_u32(x3[0], t145[0])]);
								let mut t170 = Z1;
								let t171: R<1> = R([vandq_u32(t167[0], t169[0])]);
								let t172: R<1> = R([vbicq_u32(t167[0], t169[0])]);
								{
									let t173 = splat(0i32 as u32);
									t170 = R([vbslq_u32(t171[0], t173[0], t170[0])]);
								}
								if any(&t172) {
									let t174: R<1> = R([vmvnq_u32(x21[0])]);
									let t175: R<1> = R([vandq_u32(x26[0], t174[0])]);
									let t176: R<1> = R([vbicq_u32(t172[0], t175[0])]);
									let mut t177: R<1> = t175;
									if any(&t176) {
										let t178: R<1> = R([vshrq_n_u32::<31>(x26[0])]);
										let t179: R<1> = R([vshrq_n_u32::<31>(x21[0])]);
										let t180: R<1> = R([vceqq_u32(t178[0], t179[0])]);
										let t181: R<1> = R([vandq_u32(t176[0], t180[0])]);
										let mut t182: R<1> = t180;
										if any(&t181) {
											let t183: R<2>;
											let t184 = bits(&t181);
											if t184.count_ones() <= 2 {
												let mut t185 = [0u32; 16];
												let mut t186 = t184;
												while t186 != 0 {
													let j = t186.trailing_zeros() as usize;
													t186 &= t186 - 1;
													let t187: *const u8 = ((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
													let t188 = ie35f1c841d0b9f65(l, lid0, splat(u32::MAX), t187);
													let t189: u64 = t188;
													t185[j] = t189 as u32;
													t185[8 + j] = (t189 >> 32) as u32;
												}
												t183 = core::mem::transmute::<[u32; 16], R<2>>(t185);
											} else {
												t183 = if4789d3d0b575e6e(l, lid0, t181, t155.as_ptr() as *const u8, 0u32);
											}
											let mut t190 = [[0u8; 32]; 8];
											let t191 = core::mem::transmute::<R<2>, [u32; 16]>(x20_0);
											let t192 = core::mem::transmute::<R<2>, [u32; 16]>(x20_8);
											let t193 = core::mem::transmute::<R<2>, [u32; 16]>(x20_16);
											let t194 = core::mem::transmute::<R<1>, [u32; 8]>(x20_24);
											let t195 = core::mem::transmute::<R<1>, [u32; 8]>(x20_28);
											for j in 0..8 { (t190[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t191[8 + j] as u64) << 32 | t191[j] as u64); (t190[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t192[8 + j] as u64) << 32 | t192[j] as u64); (t190[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t193[8 + j] as u64) << 32 | t193[j] as u64); (t190[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t194[j]); (t190[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t195[j]); }
											let t196: R<2>;
											let t197 = bits(&t181);
											if t197.count_ones() <= 2 {
												let mut t198 = [0u32; 16];
												let mut t199 = t197;
												while t199 != 0 {
													let j = t199.trailing_zeros() as usize;
													t199 &= t199 - 1;
													let t200: *const u8 = ((t190.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
													let t201 = ie35f1c841d0b9f65(l, lid0, splat(u32::MAX), t200);
													let t202: u64 = t201;
													t198[j] = t202 as u32;
													t198[8 + j] = (t202 >> 32) as u32;
												}
												t196 = core::mem::transmute::<[u32; 16], R<2>>(t198);
											} else {
												t196 = if4789d3d0b575e6e(l, lid0, t181, t190.as_ptr() as *const u8, 0u32);
											}
											let t203 = lt64(t183, t196);
											t182 = R([vbslq_u32(t181[0], t203[0], t182[0])]);
										}
										t177 = R([vbslq_u32(t176[0], t182[0], t177[0])]);
									}
									let t204: R<1> = R([vshrq_n_u32::<31>(t177[0])]);
									t170 = R([vbslq_u32(t172[0], t204[0], t170[0])]);
								}
								t165 = R([vbslq_u32(t167[0], t170[0], t165[0])]);
							}
							x27 = R([vtstq_u32(t165[0], t165[0])]);
							let t205: R<1> = R([vandq_u32(t162[0], x27[0])]);
							if any(&t205) {
								x19 = R([vbslq_u32(t205[0], x23[0], x19[0])]);
								let t206 = ix_on(t205, t156);
								let t207 = ld_u64((t155.as_ptr() as *const u8) as *const u8, t206, 32);
								x20_0 = R(core::array::from_fn(|r| vbslq_u32(t205[0], t207[r], x20_0[r])));
								let t208 = ix_on(t205, t156);
								let t209 = ld_u64((t155.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t208, 32);
								x20_8 = R(core::array::from_fn(|r| vbslq_u32(t205[0], t209[r], x20_8[r])));
								let t210 = ix_on(t205, t156);
								let t211 = ld_u64((t155.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t210, 32);
								x20_16 = R(core::array::from_fn(|r| vbslq_u32(t205[0], t211[r], x20_16[r])));
								let t212 = ix_on(t205, t156);
								let t213 = ld_u32((t155.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t212, 32);
								x20_24 = R([vbslq_u32(t205[0], t213[0], x20_24[0])]);
								let t214 = ix_on(t205, t156);
								let t215 = ld_u32((t155.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t214, 32);
								x20_28 = R([vbslq_u32(t205[0], t215[0], x20_28[0])]);
								x21 = R([vbslq_u32(t205[0], x26[0], x21[0])]);
							}
						}
					}
					let t216: R<1> = R([vandq_u32(t122[0], live[0])]);
					let t217 = x22;
					x22 = x22.wrapping_add(1u32);
					t122 = R([vandq_u32(t122[0], live[0])]);
				}
				let t218: R<1> = R([vbicq_u32(vandq_u32(t120[0], live[0]), t31[0])]);
				if any(&t218) {
					let t219: R<1> = R([vceqq_u32(x19[0], t121[0])]);
					let t220: R<1> = R([vandq_u32(t218[0], t219[0])]);
					{
						let t221 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t220[0], t221[0], res[0])]);
						live = R([vbicq_u32(live[0], t220[0])]);
					}
					let t222: R<1> = R([vbicq_u32(vandq_u32(t218[0], live[0]), t31[0])]);
					if any(&t222) {
						let mut t223 = [[0u8; 32]; 8];
						let t224 = core::mem::transmute::<R<2>, [u32; 16]>(x20_0);
						let t225 = core::mem::transmute::<R<2>, [u32; 16]>(x20_8);
						let t226 = core::mem::transmute::<R<2>, [u32; 16]>(x20_16);
						let t227 = core::mem::transmute::<R<1>, [u32; 8]>(x20_24);
						let t228 = core::mem::transmute::<R<1>, [u32; 8]>(x20_28);
						for j in 0..8 { (t223[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t224[8 + j] as u64) << 32 | t224[j] as u64); (t223[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t225[8 + j] as u64) << 32 | t225[j] as u64); (t223[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t226[8 + j] as u64) << 32 | t226[j] as u64); (t223[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t227[j]); (t223[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t228[j]); }
						let t229: R<2>;
						let t230 = bits(&t222);
						if t230.count_ones() <= 2 {
							let mut t231 = [0u32; 16];
							let mut t232 = t230;
							while t232 != 0 {
								let j = t232.trailing_zeros() as usize;
								t232 &= t232 - 1;
								let t233: *const u8 = ((t223.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
								let t234 = ie35f1c841d0b9f65(l, lid0, splat(u32::MAX), t233);
								let t235: u64 = t234;
								t231[j] = t235 as u32;
								t231[8 + j] = (t235 >> 32) as u32;
							}
							t229 = core::mem::transmute::<[u32; 16], R<2>>(t231);
						} else {
							t229 = if4789d3d0b575e6e(l, lid0, t222, t223.as_ptr() as *const u8, 0u32);
						}
						let t236: R<2>;
						let t237 = bits(&t222);
						if t237.count_ones() <= 2 {
							let t238 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t239 = core::mem::transmute::<R<2>, [u32; 16]>(t229);
							let mut t240 = [0u32; 16];
							let mut t241 = t237;
							while t241 != 0 {
								let j = t241.trailing_zeros() as usize;
								t241 &= t241 - 1;
								let t242 = i1f49ad4760a86899(l, lid0, splat(u32::MAX), (t238[8 + j] as u64) << 32 | t238[j] as u64, (t239[8 + j] as u64) << 32 | t239[j] as u64);
								let t243: u64 = t242;
								t240[j] = t243 as u32;
								t240[8 + j] = (t243 >> 32) as u32;
							}
							t236 = core::mem::transmute::<[u32; 16], R<2>>(t240);
						} else {
							t236 = i08faa7ee0f53be57(l, lid0, t222, x10, t229);
						}
						let t244: R<2>;
						let t245 = bits(&t222);
						if t245.count_ones() <= 2 {
							let t246 = core::mem::transmute::<R<2>, [u32; 16]>(x9);
							let t247 = core::mem::transmute::<R<2>, [u32; 16]>(t236);
							let mut t248 = [0u32; 16];
							let mut t249 = t245;
							while t249 != 0 {
								let j = t249.trailing_zeros() as usize;
								t249 &= t249 - 1;
								let t250 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t246[8 + j] as u64) << 32 | t246[j] as u64, (t247[8 + j] as u64) << 32 | t247[j] as u64);
								let t251: u64 = t250;
								t248[j] = t251 as u32;
								t248[8 + j] = (t251 >> 32) as u32;
							}
							t244 = core::mem::transmute::<[u32; 16], R<2>>(t248);
						} else {
							t244 = ifb0ed58d024ed8fa(l, lid0, t222, x9, t236);
						}
						x9 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t244[r], x9[r])));
						let t252: R<2>;
						let t253 = bits(&t222);
						if t253.count_ones() <= 2 {
							let t254 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t255 = core::mem::transmute::<R<2>, [u32; 16]>(x20_8);
							let mut t256 = [0u32; 16];
							let mut t257 = t253;
							while t257 != 0 {
								let j = t257.trailing_zeros() as usize;
								t257 &= t257 - 1;
								let t258 = i1f49ad4760a86899(l, lid0, splat(u32::MAX), (t254[8 + j] as u64) << 32 | t254[j] as u64, (t255[8 + j] as u64) << 32 | t255[j] as u64);
								let t259: u64 = t258;
								t256[j] = t259 as u32;
								t256[8 + j] = (t259 >> 32) as u32;
							}
							t252 = core::mem::transmute::<[u32; 16], R<2>>(t256);
						} else {
							t252 = i08faa7ee0f53be57(l, lid0, t222, x10, x20_8);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t252[r], x10[r])));
						if x6 {
							let t260: R<1> = R([vandq_u32(x20_24[0], vdupq_n_u32(255))]);
							let t261 = splat(88u32);
							let t262: R<1> = R([vaddq_u32(x8[0], t261[0])]);
							let t263: R<1> = R([vaddq_u32(t262[0], x19[0])]);
							let t264 = words1(t263);
							stj_u8(t222, t260, |j| (x5 as *mut u8).add(t264[j] as usize * 1));
							let t265 = lt64(splat64(4294967295u64), x20_16);
							let mut t266 = Z1;
							let t267: R<1> = R([vandq_u32(t222[0], t265[0])]);
							let t268: R<1> = R([vbicq_u32(t222[0], t265[0])]);
							{
								t266 = R([vbslq_u32(t267[0], t121[0], t266[0])]);
							}
							{
								let t269: R<1> = R([x20_16[0]]);
								t266 = R([vbslq_u32(t268[0], t269[0], t266[0])]);
							}
							let t270 = splat(152u32);
							let t271: R<1> = R([vaddq_u32(x8[0], t270[0])]);
							let t272 = splat(4u32);
							let t273: R<1> = R([vmulq_u32(t272[0], x19[0])]);
							let t274: R<1> = R([vaddq_u32(t271[0], t273[0])]);
							let t275 = words1(t274);
							stj_u32(t222, t266, |j| (x5 as *mut u8).add(t275[j] as usize * 1));
							let t276: R<1> = R([vandq_u32(x19[0], vdupq_n_u32(255))]);
							let t277 = splat(24u32);
							let t278: R<1> = R([vaddq_u32(x8[0], t277[0])]);
							let t279: R<1> = R([vaddq_u32(t278[0], x12[0])]);
							let t280 = words1(t279);
							stj_u8(t222, t276, |j| (x5 as *mut u8).add(t280[j] as usize * 1));
						}
						let t281: R<1> = R([x19[0]]);
						let t282 = shlv64(splat64(1u64), t281);
						let t283 = x11 | t282;
						x11 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t283[r], x11[r])));
						let t284: R<1> = R([x19[0]]);
						let t285 = shlv64(splat64(1u64), t284);
						let t286 = x2 | t285;
						x2 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t286[r], x2[r])));
						let t287 = x12;
						x12 = R([vsubq_u32(x12[0], t222[0])]);
					}
				}
			}
		}
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	if any(&live) {
		if x6 {
			x28 = R([vbslq_u32(live[0], x12[0], x28[0])]);
			x29 = 0u32;
			loop {
				if !(x29 < 64u32) { break; }
				let t288 = shr64(x11, (x29 as u64) as u32);
				let t289 = splat(1u32);
				let t290: R<1> = R([vandq_u32(t288[0], t289[0])]);
				let t291 = eq64(cat_w(t290, Z1), splat64(0u64));
				let t292: R<1> = R([vandq_u32(live[0], t291[0])]);
				{
					let t293 = splat(24u32);
					let t294: R<1> = R([vaddq_u32(x8[0], t293[0])]);
					let t295: R<1> = R([vaddq_u32(t294[0], x28[0])]);
					let t296 = splat((x29 as u8) as u32);
					let t297 = words1(t295);
					stj_u8(t292, t296, |j| (x5 as *mut u8).add(t297[j] as usize * 1));
					let t298 = x28;
					x28 = R([vsubq_u32(x28[0], t292[0])]);
				}
				let t299 = x29;
				x29 = x29.wrapping_add(1u32);
			}
		}
		let t300 = shr64(x9, 16u64 as u32);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t300[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
		(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x12[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
		let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t301[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cache_reindex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82f4f665ae52fb72(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i12904d9fceec0513(l, lid0, live, x0);
	if !(t0) {
		return;
	}
	let t1 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t1);
	x2 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	let t2: u32;
	if ((x1) > (16u32)) {
		t2 = x1;
	} else {
		t2 = 16u32;
	}
	x1 = t2;
	(x0.wrapping_add((x2 as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32);
	x3 = 0u32;
	loop {
		if !(x3 < 4u32) { break; }
		(x0.wrapping_add((x2 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x3) as u64) as usize) as *mut u16).write_unaligned(0u16);
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add((x2.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		(x0.wrapping_add((x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(352usize) as *mut u64).write_unaligned(x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64);
	(x0.wrapping_add(360usize) as *mut u64).write_unaligned(x2 as u64);
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
	x5 = 384u32;
	loop {
		if !(x5 < x2) { break; }
		let mut t5: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() <= 4u32;
		if t5 {
			t5 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		if t5 {
			id6889acb74cad66e(l, lid0, live, x0, x5);
		}
		x5 = icfbf9a2ce19e136f(l, lid0, live, x0, x5);
	}
}

/// `house_hash_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83073f3017bec0aa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x15 = [[0u8; 32]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z1; 3];
	let mut x12 = Z2;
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
		x11 = id6cb6480bc2e3961(l, lid0, live, arg1, arg0, arg2);
		let t11 = idb16c44b2d552bb4(l, lid0, live, x11);
		let t12 = splat(t11);
		let t13: R<1> = R([vcgeq_u32(t0[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(x11 as usize as u64);
			let t16 = Z1;
			let t17 = ida10d64194e4ab8c(l, lid0, live, t15, t0, t16);
			let t18: R<1> = R([t17[0]]);
			let t19 = splat64(arg0 as usize as u64);
			x12 = i46ba30499d95dd4a(l, lid0, live, t19, t18);
			let t20 = addrs_w(x12, live);
			let t21 = splat64(x11 as usize as u64);
			let t22 = splat(1u32);
			let t23 = ida10d64194e4ab8c(l, lid0, live, t21, t0, t22);
			x13 = R([t23[0]]);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(2u32);
			let t26 = ida10d64194e4ab8c(l, lid0, live, t24, t0, t25);
			x14 = R([t26[0]]);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t27[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words1(t29);
			stj_u32(live, t28, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words1(t29);
			stj_u32(live, t31, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words1(t29);
			stj_u32(live, t33, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words1(t29);
			stj_u32(live, t35, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words1(t29);
			stj_u32(live, t37, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words1(t29);
			stj_u32(live, t39, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words1(t29);
			stj_u32(live, t41, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words1(t29);
			stj_u32(live, t43, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46: R<1> = R([vaddq_u32(x14[0], t45[0])]);
			let t47 = splat(63u32);
			let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
			x16 = R([vshlq_u32(t48[0], vdupq_n_s32(-6))]);
			x17 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x17);
				let t51: R<1> = R([vcltq_u32(t50[0], x16[0])]);
				t49 = R([vandq_u32(t49[0], t51[0])]);
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
					let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						i59dc9adfdeb03ac8(l, lid0, t57, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x17);
					}
				} else {
					ieac529df256aa0ed(l, lid0, t49, x15.as_mut_ptr() as *const u8, 0u32, x12, x13, x14, x17);
				}
				let t58: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t59 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = 0u32;
			loop {
				if !(x19 < 8u32) { break; }
				x20 = 0u32;
				loop {
					if !(x20 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<1> = R([vshlq_u32(t61[0], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x20)) & 31) as i32)))]);
					let t63: R<1> = R([vandq_u32(t62[0], vdupq_n_u32(255))]);
					let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x19)).wrapping_add(x20)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
					let t65 = words1(t64);
					stj_u8(live, t63, |j| (x18 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x20;
					x20 = x20.wrapping_add(1u32);
				}
				let t67 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
}

/// `runs_sign`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i831f1dd950df02ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `wave_join_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83241af28b487a18(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
			x15 = i7fab11dbcd5c38d4(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 2u32);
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

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i832571e07e236597(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = i17d75b1609337e35(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `probe_none`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i834f346c3d6670a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 200]; 8] {
	let mut x2 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 200));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(140u64 as usize) as *mut u8).add(t2[j] as usize * 200));
	let t3 = splat(4294967295u32);
	let t4 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(144u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(148u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = Z1;
	let t7 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	let t8 = splat(2u32);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(152u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(156u64 as usize) as *mut u8).add(t10[j] as usize * 200));
	let t11 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(160u64 as usize) as *mut u8).add(t11[j] as usize * 200));
	let t12 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(164u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(168u64 as usize) as *mut u8).add(t13[j] as usize * 200));
	let t14 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(172u64 as usize) as *mut u8).add(t14[j] as usize * 200));
	let t15 = splat64(0u64);
	let t16 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = splat64(0i64 as u64);
	let t19 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t19[j] as usize * 200));
	let t20 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t21[j] as usize * 200));
	let t22 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t23[j] as usize * 200));
	let t24 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t24[j] as usize * 200));
	let t25 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t25[j] as usize * 200));
	let t26 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t26[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}


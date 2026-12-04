//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94c9c8dbe2b963e8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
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
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 200);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i9a821bfbf336214e(l, lid0, t0, x1b, x1i, x2, t6);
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
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 200);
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
				let t67 = i9a821bfbf336214e(l, lid0, t46, x1b, x1i, x2, t66);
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

/// `cache_commit_commit_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94de0586fcc07480(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i952872b5c0e9b2ae(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>) -> R<1> {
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
			let t32 = i7e855806cf55bc18(l, lid0, t28, x0, x1, x8, x9, x10, t31);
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

/// `wv_xvalue`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i953d59ebdf0c2d2a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2 = ida1ddee9d697f8f3(l, lid0, live, a1, a2, 0u32);
	let t3 = splat64(a0 as usize as u64);
	let t4 = splat((a1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned());
	x4 = i374348aecf310442(l, lid0, live, t3, t4, x2);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t3, x4);
	let t6 = splat64(a3 as usize as u64);
	x5 = id5731f759ce68c43(l, lid0, live, t6, t5);
	let t7 = i4e7f85ed6c92bde8(l, lid0, live, t3, x4);
	let t8 = splat(2u32);
	let t9: R<1> = R([vceqq_u32(t7[0], t8[0])]);
	let mut t10 = Z1;
	let t11: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t12: R<1> = R([vbicq_u32(live[0], t9[0])]);
	if any(&t11) {
		let t13: R<1>;
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(40usize), t15[j]);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t13 = i65c44fa4aefaaf28(l, lid0, t11, t6, x0.wrapping_add(40usize), x5);
		}
		t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
	}
	{
		let t19 = splat(4294967295u32);
		t10 = R([vbslq_u32(t12[0], t19[0], t10[0])]);
	}
	x6 = t10;
	let t20 = splat(4294967295u32);
	let t21: R<1> = R([vcneq_u32(x6[0], t20[0])]);
	let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
	if any(&t22) {
		let t23: R<2>;
		let t24 = bits(&t22);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t26 = [0u32; 16];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t25[j]);
				let t29: u64 = t28 as usize as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 16], R<2>>(t26);
		} else {
			let t30 = splat64(a4 as usize as u64);
			t23 = i4f1e80375c560e64(l, lid0, t22, t30, x0.wrapping_add(40usize), x6);
		}
		let t31 = splat(4u32);
		let t32: R<1> = R([vaddq_u32(t31[0], x2[0])]);
		let t33: R<1>;
		let t34 = bits(&t22);
		if t34.count_ones() <= 2 {
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t32);
			let mut t36 = [0u32; 8];
			let mut t37 = t34;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t35[j]);
				t36[j] = t38;
			}
			t33 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			let t39 = splat64(a1 as usize as u64);
			let t40 = splat(a2);
			t33 = i5eb6b67aede8ef98(l, lid0, t22, t39, t40, t32);
		}
		let t41 = ix_on(t22, t33);
		let t42 = ld_u32(a1 as *const u8, t41, 1);
		let t43: R<2>;
		let t44 = bits(&t22);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t42);
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t48 = [0u32; 16];
			let mut t49 = t44;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, t46[j], t47[j]);
				let t51: u64 = t50 as u64;
				t48[j] = t51 as u32;
				t48[8 + j] = (t51 >> 32) as u32;
			}
			t43 = core::mem::transmute::<[u32; 16], R<2>>(t48);
		} else {
			t43 = ida10d64194e4ab8c(l, lid0, t22, t23, t42, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t22[0], t43[r], res[r])));
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		let t52: R<1>;
		let t53 = bits(&live);
		if t53.count_ones() <= 2 {
			let mut t54 = [0u32; 8];
			let mut t55 = t53;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, 2u32);
				t54[j] = t56;
			}
			t52 = core::mem::transmute::<[u32; 8], R<1>>(t54);
		} else {
			let t57 = ida1ddee9d697f8f3(l, lid0, live, a1, a2, 2u32);
			t52 = splat(t57);
		}
		let t58 = ix_on(live, t52);
		x7 = ld_u32(a1 as *const u8, t58, 1);
		let t59: R<1>;
		let t60 = bits(&live);
		if t60.count_ones() <= 2 {
			let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t62 = [0u32; 8];
			let mut t63 = t60;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a0, t61[j]);
				t62[j] = t64;
			}
			t59 = core::mem::transmute::<[u32; 8], R<1>>(t62);
		} else {
			t59 = i4e7f85ed6c92bde8(l, lid0, live, t3, x4);
		}
		let t65: R<1> = R([vceqq_u32(t59[0], t8[0])]);
		let t66: R<1> = R([vandq_u32(live[0], t65[0])]);
		let mut t67: R<1> = t65;
		if any(&t66) {
			let t68: R<1>;
			let t69 = bits(&t66);
			if t69.count_ones() <= 2 {
				let t70 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t71 = [0u32; 8];
				let mut t72 = t69;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), a0, t70[j]);
					t71[j] = if t73 { u32::MAX } else { 0 };
				}
				t68 = core::mem::transmute::<[u32; 8], R<1>>(t71);
			} else {
				t68 = i9b718872bf565273(l, lid0, t66, t3, x4);
			}
			t67 = R([vbslq_u32(t66[0], t68[0], t67[0])]);
		}
		let t74: R<1> = R([vandq_u32(live[0], t67[0])]);
		{
			let t75: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
			x7 = R([vbslq_u32(t74[0], t75[0], x7[0])]);
		}
		let t76 = splat(4u32);
		let t77: R<1> = R([vaddq_u32(t76[0], x2[0])]);
		let t78: R<1>;
		let t79 = bits(&live);
		if t79.count_ones() <= 2 {
			let t80 = core::mem::transmute::<R<1>, [u32; 8]>(t77);
			let mut t81 = [0u32; 8];
			let mut t82 = t79;
			while t82 != 0 {
				let j = t82.trailing_zeros() as usize;
				t82 &= t82 - 1;
				let t83 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t80[j]);
				t81[j] = t83;
			}
			t78 = core::mem::transmute::<[u32; 8], R<1>>(t81);
		} else {
			let t84 = splat64(a1 as usize as u64);
			let t85 = splat(a2);
			t78 = i5eb6b67aede8ef98(l, lid0, live, t84, t85, t77);
		}
		let t86 = ix_on(live, t78);
		x8 = ld_u32(a1 as *const u8, t86, 1);
		let t87: R<1>;
		let t88 = bits(&live);
		if t88.count_ones() <= 2 {
			let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t90 = [0u32; 8];
			let mut t91 = t88;
			while t91 != 0 {
				let j = t91.trailing_zeros() as usize;
				t91 &= t91 - 1;
				let t92 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(40usize), t89[j]);
				t90[j] = t92;
			}
			t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
		} else {
			t87 = ic0c7460702e213f1(l, lid0, live, t6, x0.wrapping_add(40usize), x5);
		}
		x9 = t87;
		let t93 = splat(2147483648u32);
		let t94: R<1> = R([vandq_u32(x8[0], t93[0])]);
		let t95 = Z1;
		let t96: R<1> = R([vcneq_u32(t94[0], t95[0])]);
		let t97: R<1> = R([vcneq_u32(x9[0], t20[0])]);
		let t98: R<1> = R([vandq_u32(t96[0], t97[0])]);
		let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
		if any(&t99) {
			let t100: R<2>;
			let t101 = bits(&t99);
			if t101.count_ones() <= 2 {
				let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t105 = [0u32; 16];
				let mut t106 = t101;
				while t106 != 0 {
					let j = t106.trailing_zeros() as usize;
					t106 &= t106 - 1;
					let t107 = iea292f12d708543b(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t102[j], t103[j], t104[j]);
					let t108: u64 = t107 as u64;
					t105[j] = t108 as u32;
					t105[8 + j] = (t108 >> 32) as u32;
				}
				t100 = core::mem::transmute::<[u32; 16], R<2>>(t105);
			} else {
				let t109 = splat64(a4 as usize as u64);
				t100 = i6148a07b8f20122b(l, lid0, t99, t109, x0.wrapping_add(40usize), x9, x8, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t99[0], t100[r], res[r])));
			live = R([vbicq_u32(live[0], t99[0])]);
		}
		if any(&live) {
			let t110: R<1>;
			let t111 = bits(&live);
			if t111.count_ones() <= 2 {
				let t112 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t113 = [0u32; 8];
				let mut t114 = t111;
				while t114 != 0 {
					let j = t114.trailing_zeros() as usize;
					t114 &= t114 - 1;
					let t115 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a0, t112[j]);
					t113[j] = t115;
				}
				t110 = core::mem::transmute::<[u32; 8], R<1>>(t113);
			} else {
				t110 = i4e7f85ed6c92bde8(l, lid0, live, t3, x4);
			}
			let t116: R<1>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t119 = core::mem::transmute::<R<1>, [u32; 8]>(t110);
				let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t121 = [0u32; 8];
				let mut t122 = t117;
				while t122 != 0 {
					let j = t122.trailing_zeros() as usize;
					t122 &= t122 - 1;
					let t123 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), x0, t118[j], t119[j], t120[j] as i32);
					t121[j] = t123;
				}
				t116 = core::mem::transmute::<[u32; 8], R<1>>(t121);
			} else {
				t116 = ib9a6bf652b358d7a(l, lid0, live, x0, x5, t110, x7);
			}
			x10 = t116;
			let t124 = splat64(a4 as usize as u64);
			let t125 = ia87f49b57cdb5da0(l, lid0, live, t124, t6, x5, x10, x8, x3);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t125[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_args`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95543f0ba08f74f0(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i8eecae6bb3aff9a3(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i6a517830a1071330(l, lid0, t0, &mut (*x0), x7);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = R([vsubq_u32(x6[0], t7[0])]);
			let t10 = sx64(t9);
			let t11 = cat_w(lo(x2), Z1);
			let t12 = cat_w(lo(x7), Z1);
			if3f1a9374d8e26e1(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t11, t8, (-1i32) as i64, t10, t12);
			let mut t13 = t7;
			loop {
				x8 = ic68e8ee68693f4b4(l, lid0, t13, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t14: R<1> = R([vcneq_u32(x8[0], t1[0])]);
				let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
				{
					res = R([vbslq_u32(t15[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t15[0])]);
				}
				t13 = R([vandq_u32(t13[0], live[0])]);
				if any(&t13) {
					let t16 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t13 = R([vandq_u32(t13[0], t16[0])]);
				}
				if !any(&t13) { break; }
			}
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = i76e260b73685eb2f(l, lid0, t17, &mut (*x0), x4, x7);
		x7 = R([vbslq_u32(t17[0], t18[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cd_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95883d5f5c3defea(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `po_drawn`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95897ce18e609cb1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u64, x3: u32) {
	let mut x5: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let [mut x4, mut x6] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	i552d74c646e1f3d0(l, lid0, live, x0, x1);
	let t0 = iota(x3);
	let t1: R<1> = R([t0[0]]);
	let t2 = cat_w(t1, Z1) * splat64(11400714819323198485u64);
	x4 = splat64(x2) ^ t2;
	x5 = 63u32;
	loop {
		if !(x5 >= 1u32) { break; }
		x4 = x4 + splat64(11400714819323198485u64);
		x6 = x4;
		let t3 = shr64(x6, 30u64 as u32);
		let t4 = x6 ^ t3;
		x6 = t4 * splat64(13787848793156543929u64);
		let t5 = shr64(x6, 27u64 as u32);
		let t6 = x6 ^ t5;
		x6 = t6 * splat64(10723151780598845931u64);
		let t7 = shr64(x6, 31u64 as u32);
		x6 = x6 ^ t7;
		let t8: u64 = x5.wrapping_add(1u32) as u64;
		let t9 = splat(t8 as u32);
		let t10 = splat((t8 >> 32) as u32);
		let (mut t11xl, mut t11xh, mut t11yl, mut t11yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t11xl.as_mut_ptr().add(0), x6[0]); vst1q_u32(t11xh.as_mut_ptr().add(0), x6[1]); vst1q_u32(t11yl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t11yh.as_mut_ptr().add(0), t10[0]);
		for j in 0..8 { let q = (((t11xh[j] as u64) << 32 | t11xl[j] as u64) as u64).checked_rem(((t11yh[j] as u64) << 32 | t11yl[j] as u64) as u64).unwrap_or(0) as u64; t11xl[j] = q as u32; t11xh[j] = (q >> 32) as u32; }
		let t12: R<1> = R([vld1q_u32(t11xl.as_ptr().add(0))]);
		let t13: R<1> = R([vld1q_u32(t11xh.as_ptr().add(0))]);
		let t14 = cat_w(t12, t13);
		x7 = R([t14[0]]);
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x1[0], t15[0])]);
		let t17 = splat(x5);
		let t18: R<1> = R([vaddq_u32(t16[0], t17[0])]);
		let t19 = ix_on(live, t18);
		x8 = ld_u8(x0 as *const u8, t19, 1);
		let t20: R<1> = R([vaddq_u32(x1[0], t15[0])]);
		let t21: R<1> = R([vaddq_u32(t20[0], x7[0])]);
		let t22 = ix_on(live, t21);
		let t23 = ld_u8(x0 as *const u8, t22, 1);
		let t24: R<1> = R([vaddq_u32(x1[0], t15[0])]);
		let t25 = splat(x5);
		let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
		let t27 = words1(t26);
		stj_u8(live, t23, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
		let t28: R<1> = R([vaddq_u32(x1[0], t15[0])]);
		let t29: R<1> = R([vaddq_u32(t28[0], x7[0])]);
		let t30 = words1(t29);
		stj_u8(live, x8, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
		let t31 = x5;
		x5 = x5.wrapping_sub(1u32);
	}
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9590188bda3ff516(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8d196ca93409fcc8(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `consolidate_places_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i959539b1a11f39df(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t12 = i78f67fed557d87ff(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
		let t15 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `wv_xvalue`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95b179366310f8a9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = ix_on(live, t2);
	let t6 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t5, 88);
	let t7 = ix_on(live, t2);
	let t8 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t7, 88);
	let t9 = ix_on(live, t2);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 88);
	let t11 = Z1;
	let t12 = i5eb6b67aede8ef98(l, lid0, live, t8, t10, t11);
	let t13: R<1> = R([t12[0]]);
	let t14 = t6 + cat_w(t13, Z1);
	let t15 = lda_u32(t14, live);
	x4 = i374348aecf310442(l, lid0, live, t4, t15, x2);
	let t16 = ix_on(live, t2);
	let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 88);
	let t18 = ix_on(live, t2);
	let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 88);
	let t20 = i7c06c1558ed043dc(l, lid0, live, t19, x4);
	x5 = id5731f759ce68c43(l, lid0, live, t17, t20);
	let t21 = ix_on(live, t2);
	let t22 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t21, 88);
	let t23 = i4e7f85ed6c92bde8(l, lid0, live, t22, x4);
	let t24 = splat(2u32);
	let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
	let mut t26 = Z1;
	let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
	if any(&t27) {
		let t29 = ix_on(t27, t2);
		let t30 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t29, 88);
		let t31: R<1>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t30);
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t35 = [0u32; 8];
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t38 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t37, t34[j]);
				t35[j] = t38;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t35);
		} else {
			t31 = ie2eafda16d6e3230(l, lid0, t27, t30, x0b.wrapping_add(40u64 as usize), x0i, x5);
		}
		t26 = R([vbslq_u32(t27[0], t31[0], t26[0])]);
	}
	{
		let t39 = splat(4294967295u32);
		t26 = R([vbslq_u32(t28[0], t39[0], t26[0])]);
	}
	x6 = t26;
	let t40 = splat(4294967295u32);
	let t41: R<1> = R([vcneq_u32(x6[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
	if any(&t42) {
		let t43 = ix_on(t42, t2);
		let t44 = ld_u64(x0b as *const u8, t43, 88);
		let t45: R<2>;
		let t46 = bits(&t42);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t49 = [0u32; 16];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t52 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t51, t48[j]);
				let t53: u64 = t52 as usize as u64;
				t49[j] = t53 as u32;
				t49[8 + j] = (t53 >> 32) as u32;
			}
			t45 = core::mem::transmute::<[u32; 16], R<2>>(t49);
		} else {
			t45 = i102499986f683236(l, lid0, t42, t44, x0b.wrapping_add(40u64 as usize), x0i, x6);
		}
		let t54 = ix_on(t42, t2);
		let t55 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t54, 88);
		let t56 = ix_on(t42, t2);
		let t57 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t56, 88);
		let t58 = ix_on(t42, t2);
		let t59 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t58, 88);
		let t60 = splat(4u32);
		let t61: R<1> = R([vaddq_u32(t60[0], x2[0])]);
		let t62: R<1>;
		let t63 = bits(&t42);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
			let t65 = core::mem::transmute::<R<1>, [u32; 8]>(t59);
			let t66 = core::mem::transmute::<R<1>, [u32; 8]>(t61);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 8], R<1>>(t67);
		} else {
			t62 = i5eb6b67aede8ef98(l, lid0, t42, t57, t59, t61);
		}
		let t70: R<1> = R([t62[0]]);
		let t71 = t55 + cat_w(t70, Z1);
		let t72 = lda_u32(t71, t42);
		let t73: R<2>;
		let t74 = bits(&t42);
		if t74.count_ones() <= 2 {
			let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
			let t76 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
			let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t78 = [0u32; 16];
			let mut t79 = t74;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], t77[j]);
				let t81: u64 = t80 as u64;
				t78[j] = t81 as u32;
				t78[8 + j] = (t81 >> 32) as u32;
			}
			t73 = core::mem::transmute::<[u32; 16], R<2>>(t78);
		} else {
			t73 = ida10d64194e4ab8c(l, lid0, t42, t45, t72, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t42[0], t73[r], res[r])));
		live = R([vbicq_u32(live[0], t42[0])]);
	}
	if any(&live) {
		let t82 = ix_on(live, t2);
		let t83 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t82, 88);
		let t84 = ix_on(live, t2);
		let t85 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t84, 88);
		let t86 = ix_on(live, t2);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 88);
		let t88: R<1>;
		let t89 = bits(&live);
		if t89.count_ones() <= 2 {
			let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
			let t91 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
			let mut t92 = [0u32; 8];
			let mut t93 = t89;
			while t93 != 0 {
				let j = t93.trailing_zeros() as usize;
				t93 &= t93 - 1;
				let t94 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, t91[j], 2u32);
				t92[j] = t94;
			}
			t88 = core::mem::transmute::<[u32; 8], R<1>>(t92);
		} else {
			t88 = i5eb6b67aede8ef98(l, lid0, live, t85, t87, t24);
		}
		let t95: R<1> = R([t88[0]]);
		let t96 = t83 + cat_w(t95, Z1);
		x7 = lda_u32(t96, live);
		let t97 = ix_on(live, t2);
		let t98 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t97, 88);
		let t99: R<1>;
		let t100 = bits(&live);
		if t100.count_ones() <= 2 {
			let t101 = core::mem::transmute::<R<2>, [u32; 16]>(t98);
			let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t103 = [0u32; 8];
			let mut t104 = t100;
			while t104 != 0 {
				let j = t104.trailing_zeros() as usize;
				t104 &= t104 - 1;
				let t105 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j]);
				t103[j] = t105;
			}
			t99 = core::mem::transmute::<[u32; 8], R<1>>(t103);
		} else {
			t99 = i4e7f85ed6c92bde8(l, lid0, live, t98, x4);
		}
		let t106: R<1> = R([vceqq_u32(t99[0], t24[0])]);
		let t107: R<1> = R([vandq_u32(live[0], t106[0])]);
		let mut t108: R<1> = t106;
		if any(&t107) {
			let t109 = ix_on(t107, t2);
			let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 88);
			let t111: R<1>;
			let t112 = bits(&t107);
			if t112.count_ones() <= 2 {
				let t113 = core::mem::transmute::<R<2>, [u32; 16]>(t110);
				let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t115 = [0u32; 8];
				let mut t116 = t112;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
					t115[j] = if t117 { u32::MAX } else { 0 };
				}
				t111 = core::mem::transmute::<[u32; 8], R<1>>(t115);
			} else {
				t111 = i9b718872bf565273(l, lid0, t107, t110, x4);
			}
			t108 = R([vbslq_u32(t107[0], t111[0], t108[0])]);
		}
		let t118: R<1> = R([vandq_u32(live[0], t108[0])]);
		{
			let t119: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
			x7 = R([vbslq_u32(t118[0], t119[0], x7[0])]);
		}
		let t120 = ix_on(live, t2);
		let t121 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t120, 88);
		let t122 = ix_on(live, t2);
		let t123 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t122, 88);
		let t124 = ix_on(live, t2);
		let t125 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t124, 88);
		let t126 = splat(4u32);
		let t127: R<1> = R([vaddq_u32(t126[0], x2[0])]);
		let t128: R<1>;
		let t129 = bits(&live);
		if t129.count_ones() <= 2 {
			let t130 = core::mem::transmute::<R<2>, [u32; 16]>(t123);
			let t131 = core::mem::transmute::<R<1>, [u32; 8]>(t125);
			let t132 = core::mem::transmute::<R<1>, [u32; 8]>(t127);
			let mut t133 = [0u32; 8];
			let mut t134 = t129;
			while t134 != 0 {
				let j = t134.trailing_zeros() as usize;
				t134 &= t134 - 1;
				let t135 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t130[8 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t131[j], t132[j]);
				t133[j] = t135;
			}
			t128 = core::mem::transmute::<[u32; 8], R<1>>(t133);
		} else {
			t128 = i5eb6b67aede8ef98(l, lid0, live, t123, t125, t127);
		}
		let t136: R<1> = R([t128[0]]);
		let t137 = t121 + cat_w(t136, Z1);
		x8 = lda_u32(t137, live);
		let t138 = ix_on(live, t2);
		let t139 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t138, 88);
		let t140: R<1>;
		let t141 = bits(&live);
		if t141.count_ones() <= 2 {
			let t142 = core::mem::transmute::<R<2>, [u32; 16]>(t139);
			let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t144 = [0u32; 8];
			let mut t145 = t141;
			while t145 != 0 {
				let j = t145.trailing_zeros() as usize;
				t145 &= t145 - 1;
				let t146: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t147 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t142[8 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8, t146, t143[j]);
				t144[j] = t147;
			}
			t140 = core::mem::transmute::<[u32; 8], R<1>>(t144);
		} else {
			t140 = i43f6c8d4c7fa56ef(l, lid0, live, t139, x0b.wrapping_add(40u64 as usize), x0i, x5);
		}
		x9 = t140;
		let t148 = splat(2147483648u32);
		let t149: R<1> = R([vandq_u32(x8[0], t148[0])]);
		let t150: R<1> = R([vcneq_u32(t149[0], t11[0])]);
		let t151: R<1> = R([vcneq_u32(x9[0], t40[0])]);
		let t152: R<1> = R([vandq_u32(t150[0], t151[0])]);
		let t153: R<1> = R([vandq_u32(live[0], t152[0])]);
		if any(&t153) {
			let t154 = ix_on(t153, t2);
			let t155 = ld_u64(x0b as *const u8, t154, 88);
			let t156: R<2>;
			let t157 = bits(&t153);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<2>, [u32; 16]>(t155);
				let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let t160 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let t161 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t162 = [0u32; 16];
				let mut t163 = t157;
				while t163 != 0 {
					let j = t163.trailing_zeros() as usize;
					t163 &= t163 - 1;
					let t164: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t165 = iea292f12d708543b(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t164, t159[j], t160[j], t161[j]);
					let t166: u64 = t165 as u64;
					t162[j] = t166 as u32;
					t162[8 + j] = (t166 >> 32) as u32;
				}
				t156 = core::mem::transmute::<[u32; 16], R<2>>(t162);
			} else {
				t156 = i19506c14fb56cc5f(l, lid0, t153, t155, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t153[0], t156[r], res[r])));
			live = R([vbicq_u32(live[0], t153[0])]);
		}
		if any(&live) {
			let t167 = ix_on(live, t2);
			let t168 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t167, 88);
			let t169: R<1>;
			let t170 = bits(&live);
			if t170.count_ones() <= 2 {
				let t171 = core::mem::transmute::<R<2>, [u32; 16]>(t168);
				let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t173 = [0u32; 8];
				let mut t174 = t170;
				while t174 != 0 {
					let j = t174.trailing_zeros() as usize;
					t174 &= t174 - 1;
					let t175 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t171[8 + j] as u64) << 32 | t171[j] as u64) as usize as *const u8, t172[j]);
					t173[j] = t175;
				}
				t169 = core::mem::transmute::<[u32; 8], R<1>>(t173);
			} else {
				t169 = i4e7f85ed6c92bde8(l, lid0, live, t168, x4);
			}
			let t176: R<1>;
			let t177 = bits(&live);
			if t177.count_ones() <= 2 {
				let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t179 = core::mem::transmute::<R<1>, [u32; 8]>(t169);
				let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t181 = [0u32; 8];
				let mut t182 = t177;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t178[j], t179[j], t180[j] as i32);
					t181[j] = t183;
				}
				t176 = core::mem::transmute::<[u32; 8], R<1>>(t181);
			} else {
				t176 = i5b54aea518ae52a9(l, lid0, live, x0b, x0i, x5, t169, x7);
			}
			x10 = t176;
			let t184 = ix_on(live, t2);
			let t185 = ld_u64(x0b as *const u8, t184, 88);
			let t186 = ix_on(live, t2);
			let t187 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t186, 88);
			let t188 = i7e855806cf55bc18(l, lid0, live, t185, t187, x5, x10, x8, x3);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t188[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_encsum_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95e90061e8d8b053(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib593f34075ff0641(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ibc991c97bc83e3d8(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		id8a2fbdafde59259(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `merge_xpasses_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i965998ad80e108d0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5a94bb9660a7809d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5a94bb9660a7809d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `keys_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i968918f44c0d92e5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 216]; 8] {
	let mut x1 = [[0u8; 216]; 8];
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x11] = [Z1; 6];
	let mut live = k;
	let mut res: [[u8; 216]; 8] = [[0u8; 216]; 8];
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 216));
	x2 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
	let t6 = t5 + splat64(24u64);
	x3 = lda_u32(t6, live);
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(x5);
		let t9: R<1> = R([vcltq_u32(t8[0], x3[0])]);
		t7 = R([vandq_u32(t7[0], t9[0])]);
		if !any(&t7) { break; }
		let mut t10 = Z1;
		let t11 = ix_on(t7, t3);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13: R<1>;
		let t14 = bits(&t7);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 16]>(t12);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x5);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t13 = ib506404988dba191(l, lid0, t7, t12, x5);
		}
		let t19 = splat(8u32);
		let t20: R<1> = R([vcneq_u32(t13[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t7[0], t20[0])]);
		if any(&t21) {
			t10 = R([vorrq_u32(t10[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t7[0], live[0]), t10[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t3);
			let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 40);
			let t25 = ix_on(t22, t1);
			let t26 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t25, 216);
			let t27: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t28: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t29 = cat_w(lo(t27), lo(t28));
			let t30 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t29;
			let t31 = cat_w(lo(t30), hi(t30));
			let t32: R<1> = R([vshlq_n_u32::<5>(t26[0])]);
			let t33: R<1> = R([vshrq_n_u32::<27>(t26[0])]);
			let t34 = cat_w(t32, t33);
			let t35 = t31 + t34;
			let t36: R<1>;
			let t37 = bits(&t22);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t24);
				let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
				let mut t40 = [0u32; 8];
				let mut t41 = t37;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i3b4fe6801cb6dab9(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, x5, ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8);
					t40[j] = t42;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t40);
			} else {
				t36 = i4b513513f7fb3c00(l, lid0, t22, t24, x5, t35);
			}
			x6 = t36;
			x7 = R([vceqq_u32(x6[0], x2[0])]);
			x8 = 0u32;
			let mut t43 = t22;
			loop {
				let t44 = splat(x8);
				let t45: R<1> = R([vcltq_u32(t44[0], x6[0])]);
				let t46: R<1> = R([vandq_u32(t45[0], x7[0])]);
				t43 = R([vandq_u32(t43[0], t46[0])]);
				if !any(&t43) { break; }
				let t47 = ix_on(t43, t1);
				let t48 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t47, 216);
				let t49: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
				let t50: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
				let t51 = cat_w(lo(t49), lo(t50));
				let t52 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t51;
				let t53 = cat_w(lo(t52), hi(t52));
				let t54: R<1> = R([vshlq_n_u32::<5>(t48[0])]);
				let t55: R<1> = R([vshrq_n_u32::<27>(t48[0])]);
				let t56 = cat_w(t54, t55);
				let t57 = t53 + t56;
				let t58 = t57 + splat64((x8 as u64).wrapping_mul(4u64));
				let t59 = lda_u32(t58, t43);
				let t60 = splat(x8);
				let t61: R<1> = R([vceqq_u32(t59[0], t60[0])]);
				x7 = R([vbslq_u32(t43[0], t61[0], x7[0])]);
				let t62: R<1> = R([vandq_u32(t43[0], live[0])]);
				let t63 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t64: R<1> = R([vorrq_u32(x4[0], x7[0])]);
			x4 = R([vbslq_u32(t22[0], t64[0], x4[0])]);
			let t65 = ix_on(t22, t1);
			let t66 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t65, 216);
			let t67: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t68: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t69 = cat_w(lo(t67), lo(t68));
			let t70 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t69;
			let t71 = cat_w(lo(t70), hi(t70));
			let t72: R<1> = R([vshlq_n_u32::<2>(t66[0])]);
			let t73: R<1> = R([vshrq_n_u32::<30>(t66[0])]);
			let t74 = cat_w(t72, t73);
			let t75 = t71 + t74;
			sta_u32(t75, t22, t19);
			let t76 = ix_on(t22, t1);
			let t77 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t76, 216);
			let t78 = t77;
			let t79 = splat(1u32);
			let t80: R<1> = R([vaddq_u32(t77[0], t79[0])]);
			let t81 = words1(t1);
			stj_u32(t22, t80, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 216));
			let t82: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t83: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t84 = cat_w(lo(t82), lo(t83));
			let t85 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t84;
			let t86 = cat_w(lo(t85), hi(t85));
			let t87: R<1> = R([vshlq_n_u32::<2>(t78[0])]);
			let t88: R<1> = R([vshrq_n_u32::<30>(t78[0])]);
			let t89 = cat_w(t87, t88);
			let t90 = t86 + t89;
			sta_u32(t90, t22, x6);
		}
		let t91: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t92 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t93 = splat(8u32);
	let t94: R<1> = R([vcleq_u32(x2[0], t93[0])]);
	let t95: R<1> = R([vmvnq_u32(x4[0])]);
	let t96: R<1> = R([vandq_u32(t94[0], t95[0])]);
	let t97: R<1> = R([vandq_u32(live[0], t96[0])]);
	if any(&t97) {
		x9 = 0u32;
		let mut t98 = t97;
		loop {
			let t99 = splat(x9);
			let t100: R<1> = R([vcltq_u32(t99[0], x2[0])]);
			t98 = R([vandq_u32(t98[0], t100[0])]);
			if !any(&t98) { break; }
			let t101 = ix_on(t98, t1);
			let t102 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t101, 216);
			let t103: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t104: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t105 = cat_w(lo(t103), lo(t104));
			let t106 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t105;
			let t107 = cat_w(lo(t106), hi(t106));
			let t108: R<1> = R([vshlq_n_u32::<5>(t102[0])]);
			let t109: R<1> = R([vshrq_n_u32::<27>(t102[0])]);
			let t110 = cat_w(t108, t109);
			let t111 = t107 + t110;
			let t112 = t111 + splat64((x9 as u64).wrapping_mul(4u64));
			let t113 = splat(x9);
			sta_u32(t112, t98, t113);
			let t114: R<1> = R([vandq_u32(t98[0], live[0])]);
			let t115 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t116 = ix_on(t97, t1);
		let t117 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t116, 216);
		let t118: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
		let t119: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
		let t120 = cat_w(lo(t118), lo(t119));
		let t121 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t120;
		let t122 = cat_w(lo(t121), hi(t121));
		let t123: R<1> = R([vshlq_n_u32::<2>(t117[0])]);
		let t124: R<1> = R([vshrq_n_u32::<30>(t117[0])]);
		let t125 = cat_w(t123, t124);
		let t126 = t122 + t125;
		sta_u32(t126, t97, t93);
		let t127 = ix_on(t97, t1);
		let t128 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t127, 216);
		let t129 = t128;
		let t130 = splat(1u32);
		let t131: R<1> = R([vaddq_u32(t128[0], t130[0])]);
		let t132 = words1(t1);
		stj_u32(t97, t131, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t132[j] as usize * 216));
		let t133: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
		let t134: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
		let t135 = cat_w(lo(t133), lo(t134));
		let t136 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t135;
		let t137 = cat_w(lo(t136), hi(t136));
		let t138: R<1> = R([vshlq_n_u32::<2>(t129[0])]);
		let t139: R<1> = R([vshrq_n_u32::<30>(t129[0])]);
		let t140 = cat_w(t138, t139);
		let t141 = t137 + t140;
		sta_u32(t141, t97, x2);
	}
	let t142 = ix_on(live, t1);
	let t143 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t142, 216);
	let t144 = words1(t1);
	stj_u32(live, t143, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as *mut u8).add(t144[j] as usize * 216));
	x10 = 0u32;
	let mut t145 = live;
	loop {
		let t146 = splat(x10);
		let t147: R<1> = R([vcltq_u32(t146[0], x3[0])]);
		t145 = R([vandq_u32(t145[0], t147[0])]);
		if !any(&t145) { break; }
		let mut t148 = Z1;
		let t149 = ix_on(t145, t3);
		let t150 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t149, 40);
		let t151: R<1>;
		let t152 = bits(&t145);
		if t152.count_ones() <= 2 {
			let t153 = core::mem::transmute::<R<2>, [u32; 16]>(t150);
			let mut t154 = [0u32; 8];
			let mut t155 = t152;
			while t155 != 0 {
				let j = t155.trailing_zeros() as usize;
				t155 &= t155 - 1;
				let t156 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, x10);
				t154[j] = t156;
			}
			t151 = core::mem::transmute::<[u32; 8], R<1>>(t154);
		} else {
			t151 = ib506404988dba191(l, lid0, t145, t150, x10);
		}
		x11 = t151;
		let t157 = splat(1u32);
		let t158: R<1> = R([vandq_u32(x11[0], t157[0])]);
		let t159: R<1> = R([vceqq_u32(t158[0], t0[0])]);
		let t160: R<1> = R([vandq_u32(t145[0], t159[0])]);
		if any(&t160) {
			t148 = R([vorrq_u32(t148[0], t160[0])]);
		}
		let t161: R<1> = R([vbicq_u32(vandq_u32(t145[0], live[0]), t148[0])]);
		if any(&t161) {
			let t162 = ix_on(t161, t1);
			let t163 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t162, 216);
			let t164: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t165: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t166 = cat_w(lo(t164), lo(t165));
			let t167 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t166;
			let t168 = cat_w(lo(t167), hi(t167));
			let t169: R<1> = R([vshlq_n_u32::<2>(t163[0])]);
			let t170: R<1> = R([vshrq_n_u32::<30>(t163[0])]);
			let t171 = cat_w(t169, t170);
			let t172 = t168 + t171;
			sta_u32(t172, t161, x11);
			let t173 = ix_on(t161, t3);
			let t174 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t173, 40);
			let t175 = ix_on(t161, t1);
			let t176 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t175, 216);
			let t177: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t178: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t179 = cat_w(lo(t177), lo(t178));
			let t180 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t179;
			let t181 = cat_w(lo(t180), hi(t180));
			let t182: R<1> = R([vshlq_n_u32::<5>(t176[0])]);
			let t183: R<1> = R([vshrq_n_u32::<27>(t176[0])]);
			let t184 = cat_w(t182, t183);
			let t185 = t181 + t184;
			let t186: R<1>;
			let t187 = bits(&t161);
			if t187.count_ones() <= 2 {
				let t188 = core::mem::transmute::<R<2>, [u32; 16]>(t174);
				let t189 = core::mem::transmute::<R<2>, [u32; 16]>(t185);
				let mut t190 = [0u32; 8];
				let mut t191 = t187;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = i3b4fe6801cb6dab9(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as usize as *const u8, x10, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t186 = core::mem::transmute::<[u32; 8], R<1>>(t190);
			} else {
				t186 = i4b513513f7fb3c00(l, lid0, t161, t174, x10, t185);
			}
			let t193 = ix_on(t161, t1);
			let t194 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t193, 216);
			let t195: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t196: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t197 = cat_w(lo(t195), lo(t196));
			let t198 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t197;
			let t199 = cat_w(lo(t198), hi(t198));
			let t200: R<1> = R([vshlq_n_u32::<2>(t194[0])]);
			let t201: R<1> = R([vshrq_n_u32::<30>(t194[0])]);
			let t202 = cat_w(t200, t201);
			let t203 = t199 + t202;
			sta_u32(t203, t161, t186);
			let t204 = ix_on(t161, t1);
			let t205 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t204, 216);
			let t206 = t205;
			let t207: R<1> = R([vaddq_u32(t205[0], t157[0])]);
			let t208 = words1(t1);
			stj_u32(t161, t207, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t208[j] as usize * 216));
		}
		let t209: R<1> = R([vandq_u32(t145[0], live[0])]);
		let t210 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t211 = words1(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t211[j] as usize * 216));
	x12 = 0u32;
	let mut t212 = live;
	loop {
		let t213 = splat(x12);
		let t214: R<1> = R([vcltq_u32(t213[0], x3[0])]);
		t212 = R([vandq_u32(t212[0], t214[0])]);
		if !any(&t212) { break; }
		let t215 = ix_on(t212, t1);
		let t216 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t215, 216);
		let t217 = ix_on(t212, t3);
		let t218 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t217, 40);
		let t219 = t218 + splat64(12u64);
		let t220 = lda_u32(t219, t212);
		let t221: R<1> = R([vcneq_u32(t220[0], t0[0])]);
		let t222: R<1> = R([vandq_u32(t212[0], t221[0])]);
		let mut t223: R<1> = t221;
		if any(&t222) {
			let t224 = ix_on(t222, t3);
			let t225 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t224, 40);
			let t226: R<1>;
			let t227 = bits(&t222);
			if t227.count_ones() <= 2 {
				let t228 = core::mem::transmute::<R<2>, [u32; 16]>(t225);
				let mut t229 = [0u32; 8];
				let mut t230 = t227;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t228[8 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, x12);
					t229[j] = t231;
				}
				t226 = core::mem::transmute::<[u32; 8], R<1>>(t229);
			} else {
				t226 = ib506404988dba191(l, lid0, t222, t225, x12);
			}
			let t232 = splat(32u32);
			let t233: R<1> = R([vceqq_u32(t226[0], t232[0])]);
			t223 = R([vbslq_u32(t222[0], t233[0], t223[0])]);
		}
		let mut t234 = Z1;
		let t235: R<1> = R([vandq_u32(t212[0], t223[0])]);
		let t236: R<1> = R([vbicq_u32(t212[0], t223[0])]);
		{
			let t237 = splat(1u32);
			t234 = R([vbslq_u32(t235[0], t237[0], t234[0])]);
		}
		{
			t234 = R([vbslq_u32(t236[0], t0[0], t234[0])]);
		}
		let t238: R<1> = R([vaddq_u32(t216[0], t234[0])]);
		let t239 = words1(t1);
		stj_u32(t212, t238, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t239[j] as usize * 216));
		let t240: R<1> = R([vandq_u32(t212[0], live[0])]);
		let t241 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t242 = ix_on(live, t1);
	let t243 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t242, 216);
	let t244 = ix_on(live, t3);
	let t245 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t244, 40);
	let t246 = t245 + splat64(12u64);
	let t247 = lda_u32(t246, live);
	let t248 = splat(3u32);
	let t249: R<1> = R([vceqq_u32(t247[0], t248[0])]);
	let mut t250 = Z1;
	let t251: R<1> = R([vandq_u32(live[0], t249[0])]);
	let t252: R<1> = R([vbicq_u32(live[0], t249[0])]);
	{
		t250 = R([vbslq_u32(t251[0], x2[0], t250[0])]);
	}
	{
		t250 = R([vbslq_u32(t252[0], t0[0], t250[0])]);
	}
	let t253: R<1> = R([vaddq_u32(t243[0], t250[0])]);
	let t254 = words1(t1);
	stj_u32(live, t253, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t254[j] as usize * 216));
	for j in 0..8 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)) as *const [u8; 216]).read_unaligned(); } }
	return res;
}

/// `wv_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96a2df5b35f5a68b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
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
		let t37 = id1dfcf1e31323906(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = id1dfcf1e31323906(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = R([vbslq_u32(t26[0], t39[0], x14[0])]);
		let t40: R<1> = R([vandq_u32(t26[0], live[0])]);
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `runs_claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96a440e2de3aaf62(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = ia580efaaa6ebae1e(l, lid0, live, x0.wrapping_add(336usize), x1);
	let t0 = splat(x1);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = splat(x2);
	let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = splat(x1);
		let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
		let t7 = splat(x2);
		let t8: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t4[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t4[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
		}
		{
			let t12 = splat(x2);
			t9 = R([vbslq_u32(t11[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vsubq_u32(t6[0], t9[0])]);
		let t14 = splat64(x0.wrapping_add(340usize) as usize as u64);
		let t15 = i71bb1b75f391f696(l, lid0, t4, t14, t13);
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fx_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96b5d874534095ab(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = splat(4u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `wv_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96c3fe8efd2f0c40(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3: R<1>;
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t8 = [0u32; 8];
			let mut t9 = t4;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i8ebc453f0db6e1bb(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t3 = i3ebe48fc856acef7(l, lid0, t2, x0, x2, x3);
		}
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t11 = splat(3u32);
		let t12: R<1> = R([vceqq_u32(x1[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			let t15: R<1> = R([vaddq_u32(x3[0], t14[0])]);
			let t16: R<1>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t19 = [0u32; 8];
				let mut t20 = t17;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = ia4c1d4f3cd918378(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8);
					t19[j] = t21;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t19);
			} else {
				t16 = i0b2a266bb5bf8137(l, lid0, t13, x0);
			}
			let t22: R<1> = R([vcltq_u32(t15[0], t16[0])]);
			let mut t23 = Z1;
			let t24: R<1> = R([vandq_u32(t13[0], t22[0])]);
			let t25: R<1> = R([vbicq_u32(t13[0], t22[0])]);
			{
				let t26: R<1> = R([vaddq_u32(x3[0], t14[0])]);
				t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
			}
			{
				let t27 = splat(4294967295u32);
				t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
			}
			res = R([vbslq_u32(t13[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t28 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t28[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `cache_sizes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96e62f9ad7b0f2c5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res: u32 = 0;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i5616f881f1d09f69(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `replaced_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96ec12e8ddf06661(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13 = [[0u8; 200]; 8];
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x8, mut x10, mut x14, mut x15, mut x16, mut x19] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = i1c16358baa90b734(l, lid0, live, t0, t1);
	let t3 = splat(0i32 as u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32));
				t9[j] = t11 as u32;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12 = splat64(x2 as usize as u64);
			t7 = i1c16358baa90b734(l, lid0, live, t12, t1);
		}
		let t13: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t3[0]))]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let mut t15: bool = x1 == 4294967295u32;
			if !t15 {
				t15 = x5 == 0u32;
			}
			if t15 {
				let t16 = Z1;
				res = R([vbslq_u32(t14[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t14[0])]);
			}
			let t17: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t17) {
				x8 = Z1;
				let t18 = splat64(arg0 as usize as u64);
				let t19 = splat(x1);
				let t20 = splat64(x2 as usize as u64);
				let t21 = splat(x5);
				let t22 = i885b89ba934f5045(l, lid0, t17, t18, t19, t20, t1, t21);
				x10 = i740320eb72c95b90(l, lid0, t17, t22.as_ptr() as *const u8, 0u32);
				let mut t23 = t17;
				loop {
					let t24 = splat(4294967295u32);
					let t25: R<1> = R([vcneq_u32(x10[0], t24[0])]);
					t23 = R([vandq_u32(t23[0], t25[0])]);
					if !any(&t23) { break; }
					let t26 = i0583c4d3ca82a96b(l, lid0, t23, arg0, x1, x10, x2, t1, x5);
					let t27: R<1> = R([vandq_u32(t23[0], t26[0])]);
					if any(&t27) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x11 = 0u32;
							loop {
								if !(x11 < x4) { break; }
								let t28: R<1> = R([vaddq_u32(x7[0], x8[0])]);
								let t29 = splat64(arg0 as usize as u64);
								let t30 = splat(x1);
								let t31 = splat(x11);
								let t32 = i726eb9c947aab882(l, lid0, t27, t29, t30, x10, t31);
								let t33 = bits(&t27);
								if t33.count_ones() <= 2 {
									let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
									let t35 = core::mem::transmute::<R<2>, [u32; 16]>(t32);
									let mut t36 = t33;
									while t36 != 0 {
										let j = t36.trailing_zeros() as usize;
										t36 &= t36 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t34[j], x11, ((t35[8 + j] as u64) << 32 | t35[j] as u64) as i64);
									}
								} else {
									let t37 = splat64(x6 as usize as u64);
									let t38 = splat(x11);
									ieada0311f9031904(l, lid0, t27, t37, t28, t38, t32);
								}
								let t39 = x11;
								x11 = x11.wrapping_add(1u32);
							}
							let t40: R<1> = R([vaddq_u32(x7[0], x8[0])]);
							let t41 = splat64(x6 as usize as u64);
							let t42 = splat((-1i32) as u32);
							i1795bd3a2d78c4bf(l, lid0, t27, t41, t40, t42);
						}
						let t43 = x8;
						x8 = R([vsubq_u32(x8[0], t27[0])]);
					}
					let t44: R<1> = R([vandq_u32(t23[0], live[0])]);
					x10 = i740320eb72c95b90(l, lid0, t44, t22.as_ptr() as *const u8, 0u32);
				}
				res = R([vbslq_u32(t17[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
		}
		if any(&live) {
			if ((x1) == (4294967295u32)) {
				if ((x6) != (((0u64) as u64 as usize as *const u8))) {
					x12 = 0u32;
					loop {
						if !(x12 < x4) { break; }
						let t45: R<2>;
						let t46 = bits(&live);
						if t46.count_ones() <= 2 {
							let mut t47 = [0u32; 16];
							let mut t48 = t46;
							while t48 != 0 {
								let j = t48.trailing_zeros() as usize;
								t48 &= t48 - 1;
								let t49 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x12);
								let t50: u64 = t49 as u64;
								t47[j] = t50 as u32;
								t47[8 + j] = (t50 >> 32) as u32;
							}
							t45 = core::mem::transmute::<[u32; 16], R<2>>(t47);
						} else {
							let t51 = splat64(x2 as usize as u64);
							let t52 = splat(x12);
							t45 = ida10d64194e4ab8c(l, lid0, live, t51, t1, t52);
						}
						let t53 = bits(&live);
						if t53.count_ones() <= 2 {
							let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let t55 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
							let mut t56 = t53;
							while t56 != 0 {
								let j = t56.trailing_zeros() as usize;
								t56 &= t56 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t54[j], x12, ((t55[8 + j] as u64) << 32 | t55[j] as u64) as i64);
							}
						} else {
							let t57 = splat64(x6 as usize as u64);
							let t58 = splat(x12);
							ieada0311f9031904(l, lid0, live, t57, x7, t58, t45);
						}
						let t59 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t60 = splat64(x6 as usize as u64);
					let t61 = splat(1i32 as u32);
					i1795bd3a2d78c4bf(l, lid0, live, t60, x7, t61);
				}
				let t62 = splat(1u32);
				res = R([vbslq_u32(live[0], t62[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t63 = splat64(arg0 as usize as u64);
				let t64 = splat(x1);
				let t65 = splat64(x2 as usize as u64);
				let t66 = splat(x5);
				let t67 = i885b89ba934f5045(l, lid0, live, t63, t64, t65, t1, t66);
				let t68 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t68[j] != 0 { core::ptr::copy(((t67.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
				x14 = i740320eb72c95b90(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t69 = live;
				loop {
					let t70 = splat(4294967295u32);
					let t71: R<1> = R([vcneq_u32(x14[0], t70[0])]);
					t69 = R([vandq_u32(t69[0], t71[0])]);
					if !any(&t69) { break; }
					let t72 = i0583c4d3ca82a96b(l, lid0, t69, arg0, x1, x14, x2, t1, x4);
					let t73: R<1> = R([vandq_u32(t69[0], t72[0])]);
					{
						let t74 = Z1;
						res = R([vbslq_u32(t73[0], t74[0], res[0])]);
						live = R([vbicq_u32(live[0], t73[0])]);
					}
					let t75: R<1> = R([vandq_u32(t69[0], live[0])]);
					x14 = i740320eb72c95b90(l, lid0, t75, x13.as_mut_ptr() as *const u8, 0u32);
					t69 = R([vandq_u32(t69[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t76 = splat64(arg0 as usize as u64);
						let t77 = splat(x1);
						let t78 = splat64(x2 as usize as u64);
						let t79 = splat(x5);
						let t80 = i885b89ba934f5045(l, lid0, live, t76, t77, t78, t1, t79);
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(live);
						for j in 0..8 { if t81[j] != 0 { core::ptr::copy(((t80.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
						x16 = i740320eb72c95b90(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t82 = live;
						loop {
							let t83 = splat(4294967295u32);
							let t84: R<1> = R([vcneq_u32(x16[0], t83[0])]);
							t82 = R([vandq_u32(t82[0], t84[0])]);
							if !any(&t82) { break; }
							let t85 = i0583c4d3ca82a96b(l, lid0, t82, arg0, x1, x16, x2, t1, x5);
							let t86: R<1> = R([vandq_u32(t82[0], t85[0])]);
							if any(&t86) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x17 = 0u32;
									loop {
										if !(x17 < x4) { break; }
										let t87: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t88 = splat64(arg0 as usize as u64);
										let t89 = splat(x1);
										let t90 = splat(x17);
										let t91 = i726eb9c947aab882(l, lid0, t86, t88, t89, x16, t90);
										let t92 = bits(&t86);
										if t92.count_ones() <= 2 {
											let t93 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
											let t94 = core::mem::transmute::<R<2>, [u32; 16]>(t91);
											let mut t95 = t92;
											while t95 != 0 {
												let j = t95.trailing_zeros() as usize;
												t95 &= t95 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t93[j], x17, ((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64);
											}
										} else {
											let t96 = splat64(x6 as usize as u64);
											let t97 = splat(x17);
											ieada0311f9031904(l, lid0, t86, t96, t87, t97, t91);
										}
										let t98 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t99: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t100 = splat64(x6 as usize as u64);
									let t101 = splat((-1i32) as u32);
									i1795bd3a2d78c4bf(l, lid0, t86, t100, t99, t101);
								}
								let t102 = x15;
								x15 = R([vsubq_u32(x15[0], t86[0])]);
							}
							let t103: R<1> = R([vandq_u32(t82[0], live[0])]);
							x16 = i740320eb72c95b90(l, lid0, t103, x13.as_mut_ptr() as *const u8, 0u32);
						}
					} else {
						x18 = 0u32;
						let t104: R<1>;
						let t105 = bits(&live);
						if t105.count_ones() <= 2 {
							let mut t106 = [0u32; 8];
							let mut t107 = t105;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = iccbc2e91b7e306fc(l, lid0, splat(u32::MAX), arg0, x1);
								t106[j] = t108;
							}
							t104 = core::mem::transmute::<[u32; 8], R<1>>(t106);
						} else {
							let t109 = iccbc2e91b7e306fc(l, lid0, live, arg0, x1);
							t104 = splat(t109);
						}
						x19 = t104;
						loop {
							let t110 = splat(x18);
							let t111: R<1> = R([vcltq_u32(t110[0], x19[0])]);
							let t112: R<1> = R([vandq_u32(t111[0], live[0])]);
							if !any(&t112) { break; }
							let t113 = ibe49fed8773dc5ad(l, lid0, live, arg0, x1, x18);
							let t114: R<1> = R([vandq_u32(live[0], t113[0])]);
							if any(&t114) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t115: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t116 = i6c77ecc72b3b2191(l, lid0, t114, arg0, x1, x18, x20);
										let t117 = bits(&t114);
										if t117.count_ones() <= 2 {
											let t118 = core::mem::transmute::<R<1>, [u32; 8]>(t115);
											let t119 = core::mem::transmute::<R<2>, [u32; 16]>(t116);
											let mut t120 = t117;
											while t120 != 0 {
												let j = t120.trailing_zeros() as usize;
												t120 &= t120 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t118[j], x20, ((t119[8 + j] as u64) << 32 | t119[j] as u64) as i64);
											}
										} else {
											let t121 = splat64(x6 as usize as u64);
											let t122 = splat(x20);
											ieada0311f9031904(l, lid0, t114, t121, t115, t122, t116);
										}
										let t123 = x20;
										x20 = x20.wrapping_add(1u32);
									}
									let t124: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t125 = splat64(x6 as usize as u64);
									let t126 = splat((-1i32) as u32);
									i1795bd3a2d78c4bf(l, lid0, t114, t125, t124, t126);
								}
								let t127 = x15;
								x15 = R([vsubq_u32(x15[0], t114[0])]);
							}
							let t128 = x18;
							x18 = x18.wrapping_add(1u32);
						}
					}
					if ((x6) != (((0u64) as u64 as usize as *const u8))) {
						x21 = 0u32;
						loop {
							if !(x21 < x4) { break; }
							let t129: R<1> = R([vaddq_u32(x7[0], x15[0])]);
							let t130: R<2>;
							let t131 = bits(&live);
							if t131.count_ones() <= 2 {
								let mut t132 = [0u32; 16];
								let mut t133 = t131;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x21);
									let t135: u64 = t134 as u64;
									t132[j] = t135 as u32;
									t132[8 + j] = (t135 >> 32) as u32;
								}
								t130 = core::mem::transmute::<[u32; 16], R<2>>(t132);
							} else {
								let t136 = splat64(x2 as usize as u64);
								let t137 = splat(x21);
								t130 = ida10d64194e4ab8c(l, lid0, live, t136, t1, t137);
							}
							let t138 = bits(&live);
							if t138.count_ones() <= 2 {
								let t139 = core::mem::transmute::<R<1>, [u32; 8]>(t129);
								let t140 = core::mem::transmute::<R<2>, [u32; 16]>(t130);
								let mut t141 = t138;
								while t141 != 0 {
									let j = t141.trailing_zeros() as usize;
									t141 &= t141 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t139[j], x21, ((t140[8 + j] as u64) << 32 | t140[j] as u64) as i64);
								}
							} else {
								let t142 = splat64(x6 as usize as u64);
								let t143 = splat(x21);
								ieada0311f9031904(l, lid0, live, t142, t129, t143, t130);
							}
							let t144 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						let t145: R<1> = R([vaddq_u32(x7[0], x15[0])]);
						let t146 = splat64(x6 as usize as u64);
						let t147 = splat(1i32 as u32);
						i1795bd3a2d78c4bf(l, lid0, live, t146, t145, t147);
					}
					let t148 = splat(1u32);
					let t149: R<1> = R([vaddq_u32(x15[0], t148[0])]);
					res = R([vbslq_u32(live[0], t149[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `ix_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96f153bdd90fb273(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t1x.as_mut_ptr().add(8 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(8 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<1> = R([vld1q_u32(t1x.as_ptr().add(0))]);
	x7 = R([vmulq_u32(t2[0], x6[0])]);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(8 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(8 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<1> = R([vld1q_u32(t3x.as_ptr().add(0))]);
	x8 = R([vmulq_u32(t4[0], x4[0])]);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x5[0])]);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x1 + cat_w(t8, Z1);
	x9 = lda_u32(t9, live);
	let t10: R<1> = R([vsubq_u32(x5[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t10[0])]);
	let t11: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t12: R<1> = R([vcltq_u32(t11[0], x6[0])]);
	let mut t13 = Z1;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		t13 = R([vbslq_u32(t14[0], x3[0], t13[0])]);
	}
	{
		let t16: R<1> = R([vaddq_u32(x7[0], x6[0])]);
		t13 = R([vbslq_u32(t15[0], t16[0], t13[0])]);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t17 = R([vandq_u32(t17[0], t18[0])]);
		if !any(&t17) { break; }
		let mut t19 = Z1;
		let t20: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t21: R<1> = R([vandq_u32(t17[0], t20[0])]);
		if any(&t21) {
			t19 = R([vorrq_u32(t19[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t19[0])]);
		if any(&t22) {
			x13 = x12;
			let t23: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t24: R<1> = R([vcltq_u32(t23[0], x4[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], x11[0], t25[0])]);
			}
			{
				let t28: R<1> = R([vaddq_u32(x12[0], x4[0])]);
				t25 = R([vbslq_u32(t27[0], t28[0], t25[0])]);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t29 = R([vandq_u32(t29[0], t30[0])]);
				if !any(&t29) { break; }
				let t31: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t31[0], vdupq_n_s32(-1))]);
				let t32: R<1> = R([vmulq_u32(t5[0], x15[0])]);
				let t33: R<1> = R([vaddq_u32(x2[0], t32[0])]);
				let t34: R<1> = R([t33[0]]);
				let t35 = x1 + cat_w(t34, Z1);
				let t36 = lda_u32(t35, t29);
				let t37 = i5e6d90e3415c0d45(l, lid0, t29, x0b, x0i, t36, x9);
				let t38: R<1> = R([vandq_u32(t29[0], t37[0])]);
				{
					let t39 = splat(1u32);
					let t40: R<1> = R([vaddq_u32(x15[0], t39[0])]);
					x13 = R([vbslq_u32(t38[0], t40[0], x13[0])]);
				}
				let t41: R<1> = R([vbicq_u32(t29[0], t37[0])]);
				{
					x14 = R([vbslq_u32(t41[0], x15[0], x14[0])]);
				}
			}
			let t42: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t43: R<1> = R([vaddq_u32(x10[0], t42[0])]);
			x10 = R([vbslq_u32(t22[0], t43[0], x10[0])]);
		}
		let t44: R<1> = R([vandq_u32(t17[0], live[0])]);
		let t45: R<1> = R([vaddq_u32(x12[0], x4[0])]);
		x12 = R([vbslq_u32(t44[0], t45[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96f6fbe08bf2fdeb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 112);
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
		let t16 = i30174e15e87c1303(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 112);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 112);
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

/// `cand_id`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97415307688a2f14(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], x2[0])]);
		res = R([vbslq_u32(t2[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = R([vsubq_u32(x2[0], t5[0])]);
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = R([vandq_u32(t6[0], t8[0])]);
			if !any(&t6) { break; }
			let t9 = iccf92246b536d40a(l, lid0, t6, arg0, x3);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 8];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
			} else {
				let t15 = ib1c631c7e82f2595(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t17: R<1> = R([vandq_u32(t6[0], t16[0])]);
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = ia6ab2687d6015bc9(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20: R<1> = R([vcltq_u32(x6[0], t19[0])]);
				let mut t21 = Z1;
				let t22: R<1> = R([vandq_u32(t17[0], t20[0])]);
				let t23: R<1> = R([vbicq_u32(t17[0], t20[0])]);
				{
					t21 = R([vbslq_u32(t22[0], x6[0], t21[0])]);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
				}
				res = R([vbslq_u32(t17[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			let t25: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t25) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_rel_key_mix`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9746db4fcee249a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64(11400714819323198485u64);
	x9 = shr64(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `k0_pass_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97822a9bc9a1ee1c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<2>; 25] = [Z2; 25];
	let mut x28 = [[0u8; 136]; 8];
	let mut x29: [R<1>; 8] = [Z1; 8];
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
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z1; 8];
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
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	x19 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x18);
	x20 = 4294967295u32;
	x21 = 0u32;
	loop {
		if !(x21 < x19) { break; }
		x22 = x9.wrapping_add(x21);
		let t15 = iota(x22);
		let t16 = splat(x19);
		let t17: R<1> = R([vcltq_u32(t15[0], t16[0])]);
		let mut t18: R<1> = t17;
		if any(&t17) {
			let t19: R<1>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 8];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
					t21[j] = t23;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				let t24 = ifaeaa7447b81b56f(l, lid0, t17, x18);
				t19 = splat(t24);
			}
			let t25: R<1> = R([vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t26: R<1> = R([vaddq_u32(t19[0], t25[0])]);
			let t27 = ix_on(t17, t26);
			let t28 = ld_u32(x15 as *const u8, t27, 1);
			let t29 = splat(4294967295u32);
			let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
			t18 = R([vbslq_u32(t17[0], t30[0], t18[0])]);
		}
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(t18[0])]);
		{
			t31 = R([vbslq_u32(t18[0], t15[0], t31[0])]);
		}
		{
			let t33 = splat(4294967295u32);
			t31 = R([vbslq_u32(t32[0], t33[0], t31[0])]);
		}
		x23 = i6bb0a54df7032608(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t34: u32;
		if ((x23) < (x20)) {
			t34 = x23;
		} else {
			t34 = x20;
		}
		x20 = t34;
		x21 = x21.wrapping_add(x10);
	}
	if ((x20) != (4294967295u32)) {
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
			return;
		} else {
			let t35 = iota(x9);
			let t36 = Z1;
			let t37: R<1> = R([vcneq_u32(t35[0], t36[0])]);
			let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
			{
				live = R([vbicq_u32(live[0], t38[0])]);
			}
			if any(&live) {
				x26 = splat(4294967295u32);
				let t39 = splat(x20);
				x27 = idc9d8d950bb73c84(l, lid0, live, arg0, arg1, arg2, t39, &mut x24, &mut x25);
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t40[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
				let t41 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t41[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
				let t42 = iota(0u32);
				let t43 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t43[j] as usize * 136));
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t44[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
				let t45 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t45[j] as usize * 136));
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t46[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
				let t47 = splat64(0u64);
				let t48 = words1(t42);
				stj_u64(live, t47, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t48[j] as usize * 136));
				let t49 = splat(if 0i32 != 0 { 1 } else { 0 });
				let t50 = words1(t42);
				stj_u8(live, t49, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t50[j] as usize * 136));
				let t51 = splat(0i32 as u32);
				let t52 = words1(t42);
				stj_u32(live, t51, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t52[j] as usize * 136));
				let t53 = x28.as_mut_ptr() as *const u8;
				let t54 = ica1eed809d8faad8(l, lid0, live, &mut x24, t53, 0u32, x27, &mut x26);
				let t55 = bits(&live);
				if t55 != 0 {
				    let j = 31 - t55.leading_zeros() as usize;
				    (x15.wrapping_add(328usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t54)[j]);
				}
				let t56 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
				let t57 = bits(&live);
				if t57 != 0 { let j = 31 - t57.leading_zeros() as usize; (x15.wrapping_add(320usize) as *mut u64).write_unaligned((t56[j] as usize).wrapping_mul(1) as u64); }
				let t58 = bits(&live);
				if t58 != 0 {
				    let j = 31 - t58.leading_zeros() as usize;
				    (x15.wrapping_add(332usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x25)[j]);
				}
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x24[21]);
				let t60 = bits(&live);
				if t60 != 0 { let j = 31 - t60.leading_zeros() as usize; (x15.wrapping_add(344usize) as *mut i64).write_unaligned(((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64); }
				(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32);
				return;
			}
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 8u32) { break; }
			let t61 = (x30 as u64).wrapping_mul(4u64) as usize / 4;
			let t62 = Z1;
			x29[t61] = R([vbslq_u32(live[0], t62[0], x29[t61][0])]);
			let t63 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			if !(x31 < x19) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 8u32) { break; }
				let t64 = iota(x32);
				let t65 = splat(x19);
				let t66: R<1> = R([vcltq_u32(t64[0], t65[0])]);
				let mut t67 = Z1;
				let t68: R<1> = R([vandq_u32(live[0], t66[0])]);
				let t69: R<1> = R([vbicq_u32(live[0], t66[0])]);
				if any(&t68) {
					let t70: R<1>;
					let t71 = bits(&t68);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 8];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
							t72[j] = t74;
						}
						t70 = core::mem::transmute::<[u32; 8], R<1>>(t72);
					} else {
						let t75 = ifaeaa7447b81b56f(l, lid0, t68, x18);
						t70 = splat(t75);
					}
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t77: R<1> = R([vaddq_u32(t70[0], t76[0])]);
					let t78 = ix_on(t68, t77);
					let t79 = ld_u32(x15 as *const u8, t78, 1);
					t67 = R([vbslq_u32(t68[0], t79[0], t67[0])]);
				}
				{
					let t80 = Z1;
					t67 = R([vbslq_u32(t69[0], t80[0], t67[0])]);
				}
				x34 = t67;
				let t81 = ib959f363e7329cc2(l, lid0, live, x34, x9, x10, arg8);
				let t82 = iota(0u32);
				let t83 = ix_on(live, t82);
				x35_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t83, 8);
				let t84 = ix_on(live, t82);
				x35_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t84, 8);
				let t85 = splat(x19);
				let t86: R<1> = R([vcltq_u32(t64[0], t85[0])]);
				let t87: R<1> = R([vandq_u32(live[0], t86[0])]);
				{
					let t88 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t89: R<1> = R([vaddq_u32(x29[t88][0], x35_0[0])]);
					let t90: R<1>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let mut t92 = [0u32; 8];
						let mut t93 = t91;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
							t92[j] = t94;
						}
						t90 = core::mem::transmute::<[u32; 8], R<1>>(t92);
					} else {
						let t95 = ifaeaa7447b81b56f(l, lid0, t87, x18);
						t90 = splat(t95);
					}
					let t96: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t97: R<1> = R([vaddq_u32(t90[0], t96[0])]);
					let t98 = words1(t97);
					stj_u32(t87, t89, |j| (x15 as *mut u8).add(t98[j] as usize * 1));
				}
				let t99 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
				let t100: R<1> = R([vaddq_u32(x29[t99][0], x35_4[0])]);
				x29[t99] = R([vbslq_u32(live[0], t100[0], x29[t99][0])]);
				let t101 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t102 = iota(x9);
		let t103 = Z1;
		let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
		let t105: R<1> = R([vandq_u32(live[0], t104[0])]);
		{
			x36 = t103;
			x37 = 0u32;
			loop {
				if !(x37 < 8u32) { break; }
				let t106 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
				let t107: R<1> = R([vceqq_u32(x29[t106][0], t103[0])]);
				let mut t108 = Z1;
				let t109: R<1> = R([vandq_u32(t105[0], t107[0])]);
				let t110: R<1> = R([vbicq_u32(t105[0], t107[0])]);
				{
					t108 = R([vbslq_u32(t109[0], t103[0], t108[0])]);
				}
				if any(&t110) {
					let t111: R<2>;
					let t112 = bits(&t110);
					let mut t113 = [0u32; 16];
					let mut t114 = t112;
					while t114 != 0 {
						let j = t114.trailing_zeros() as usize;
						t114 &= t114 - 1;
						let t115: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t116 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t115);
						let t117: u64 = t116 as usize as u64;
						t113[j] = t117 as u32;
						t113[8 + j] = (t117 >> 32) as u32;
					}
					t111 = core::mem::transmute::<[u32; 16], R<2>>(t113);
					let t118 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t119 = i5e3ec8b09dba24e5(l, lid0, t110, t111, x29[t118]);
					t108 = R([vbslq_u32(t110[0], t119[0], t108[0])]);
				}
				x38 = t108;
				let t120 = bits(&t105);
				if t120 != 0 {
				    let j = 31 - t120.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x38)[j]);
				}
				let t121 = splat(4294967295u32);
				let t122: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t123 = Z1;
				let t124: R<1> = R([vandq_u32(t105[0], t122[0])]);
				let t125: R<1> = R([vbicq_u32(t105[0], t122[0])]);
				{
					t123 = R([vbslq_u32(t124[0], t121[0], t123[0])]);
				}
				{
					let t126 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t127: R<1> = R([vaddq_u32(x38[0], x29[t126][0])]);
					t123 = R([vbslq_u32(t125[0], t127[0], t123[0])]);
				}
				let t128 = bits(&t105);
				if t128 != 0 {
				    let j = 31 - t128.leading_zeros() as usize;
				    (x15.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t123)[j]);
				}
				let t129: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t130 = Z1;
				let t131: R<1> = R([vandq_u32(t105[0], t129[0])]);
				let t132: R<1> = R([vbicq_u32(t105[0], t129[0])]);
				{
					t130 = R([vbslq_u32(t131[0], t103[0], t130[0])]);
				}
				{
					let t133 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					t130 = R([vbslq_u32(t132[0], x29[t133][0], t130[0])]);
				}
				x36 = R([vaddq_u32(x36[0], t130[0])]);
				let t134 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
			let t136 = bits(&t105);
			if t136 != 0 { let j = 31 - t136.leading_zeros() as usize; (x15.wrapping_add(336usize) as *mut u64).write_unaligned((t135[j] as usize).wrapping_mul(1) as u64); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		x39 = x9;
		let mut t137 = live;
		loop {
			let t138 = iota(x39);
			let t139 = splat(x19);
			let t140: R<1> = R([vcltq_u32(t138[0], t139[0])]);
			t137 = R([vandq_u32(t137[0], t140[0])]);
			if !any(&t137) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 8u32) { break; }
				let t141: R<1>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142: R<1>;
					let t143 = bits(&t137);
					if t143.count_ones() <= 2 {
						let mut t144 = [0u32; 8];
						let mut t145 = t143;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
							t144[j] = t146;
						}
						t142 = core::mem::transmute::<[u32; 8], R<1>>(t144);
					} else {
						let t147 = ifaeaa7447b81b56f(l, lid0, t137, x18);
						t142 = splat(t147);
					}
					let t148: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t149: R<1> = R([vaddq_u32(t142[0], t148[0])]);
					let t150 = ix_on(t137, t149);
					let t151 = ld_u32(x15 as *const u8, t150, 1);
					let t152 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = R([vaddq_u32(t152[0], t151[0])]);
				}
				let t153: R<1>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 8];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
						t155[j] = t157;
					}
					t153 = core::mem::transmute::<[u32; 8], R<1>>(t155);
				} else {
					let t158 = ifaeaa7447b81b56f(l, lid0, t137, x18);
					t153 = splat(t158);
				}
				let t159: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t160: R<1> = R([vaddq_u32(t153[0], t159[0])]);
				let t161 = words1(t160);
				stj_u32(t137, t141, |j| (x15 as *mut u8).add(t161[j] as usize * 1));
				let t162 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t163: R<1> = R([vandq_u32(t137[0], live[0])]);
			x39 = x39.wrapping_add(x10);
		}
	}
}


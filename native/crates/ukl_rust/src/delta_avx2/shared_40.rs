//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5260a8b9d41cc80(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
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
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i40203ab05b57a920(l, lid0, t0, x1b, x1i, x2, t6);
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
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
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
				let t67 = i40203ab05b57a920(l, lid0, t46, x1b, x1i, x2, t66);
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

/// `consolidate_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib561f31ac89c0197(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `same_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib56b09cbb317ad20(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = shr64(x1, (4u32.wrapping_mul(x5) as u64) as u32);
		let t4: R<1> = R([t3[0]]);
		let t5 = splat(15u32);
		x6 = R([vandq_u32(t4[0], t5[0])]);
		let t6 = i4dd560d257a0a1c8(l, lid0, t0, x0b, x0i, x3, x6);
		let t7 = i4dd560d257a0a1c8(l, lid0, t0, x0b, x0i, x4, x6);
		let t8 = ne64(t6, t7);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t11: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t12 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib56d9c7a0af815c3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i6ef436b29395fdf9(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5fea8c4dcf8344b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 32], x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = ia4865ab136a1e33a(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib64a245cad0a4117(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7: R<2> = R([t6[0], t6[0]]);
		let t8 = x1 & t7;
		let t9 = splat64(x0 as usize as u64) + t8;
		sta_u64(t9, t6, x2);
	}
	let t10: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			idc328a181d061374(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `rr_sym_value`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6ac208a007de605(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = ie94bf0d23aeb4259(l, lid0, live, x0, x1);
	let t3 = t2 + splat64(4u64);
	let t4 = t1 + t3;
	res = lda_u32(t4, live);
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6bcd47123af6601(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = ied1403fe4c287308(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `semi_change_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6dea6191f6242a9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `drop_parts_drop_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6ee823ea687e502(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic7b9d6ba740827b6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic7b9d6ba740827b6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_vlen`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib74f182592f6f703(l: &Launch, lid0: u32, k: R<1>, mut x0: u64) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		if !(x0 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = x0.wrapping_shr(7u64 as u32);
	}
	res = x1;
	return res;
}

/// `phase_bloom_clear`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib772f7f6ddff1bdd(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
	let mut live = splat(u32::MAX);
	let t0 = i05d2dbd38ed457a9(l, lid0, splat(u32::MAX), (x2.wrapping_add(220usize) as *const u32).read_unaligned());
	let t1 = ib4adb661bec0d8ed(l, lid0, splat(u32::MAX), x1, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), t0, x3);
	(x1.wrapping_add((t1 as u64) as usize) as *mut u64).write_unaligned(0u64);
}

/// `change_rows_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib77afdb687ff451a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `cache_is_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7b587036c326bc3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: *const u8) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2: R<1> = R([vcneq_u32(t1[0], x2[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = splat(4u32);
		let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
		let t7 = ix_on(t3, t6);
		let t8 = ld_u32(x0 as *const u8, t7, 1);
		let t9 = splat(x3);
		let t10: R<1> = R([vcneq_u32(t8[0], t9[0])]);
		t4 = R([vbslq_u32(t3[0], t10[0], t4[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(if x5 < x3 { u32::MAX } else { 0 });
			t13 = R([vandq_u32(t13[0], t14[0])]);
			if !any(&t13) { break; }
			let t15: R<1>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t16;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = iedeb92724043aa38(l, lid0, splat(u32::MAX), x0, t17[j], x5);
					t18[j] = t20;
				}
				t15 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				t15 = i76a13cc84f2dae8f(l, lid0, t13, x0, x1, x5);
			}
			let t21 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22: R<1> = R([vcneq_u32(t15[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(t13[0], t22[0])]);
			{
				let t24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t23[0], t24[0], res[0])]);
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			let t25: R<1> = R([vandq_u32(t13[0], live[0])]);
			let t26 = x5;
			x5 = x5.wrapping_add(1u32);
			t13 = R([vandq_u32(t13[0], live[0])]);
		}
		if any(&live) {
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7c24f594b631e17(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `po_qmul`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib808d7228f9513aa(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u64) -> u64 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	let mut t0: bool = x0 <= 4294967295u64;
	if t0 {
		t0 = x1 <= 4294967295u64;
	}
	if t0 {
		res = x0.wrapping_mul(x1).wrapping_shr(16u64 as u32);
		return res;
	}
	let t1: u64;
	if ((x0) >= (x1)) {
		t1 = x0;
	} else {
		t1 = x1;
	}
	x2 = t1;
	let t2: u64;
	if ((x0) >= (x1)) {
		t2 = x1;
	} else {
		t2 = x0;
	}
	x3 = t2;
	res = i656208bb0ca58c3e(l, lid0, live, x2.wrapping_shr(16u64 as u32), x3);
	return res;
}

/// `consolidate_places_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib80d1010011fb88f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z1;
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
		let t11 = ifbbe90139f8bcd0b(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = i869658fcd4733343(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 48);
		let t28 = idb0608be361c9111(l, lid0, live, t27);
		let t29 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vcltq_u32(t0[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		if any(&t32) {
			let t33 = id5ea74a56baa53b1(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i498c3b971eade73b(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35: R<1> = R([vcltq_u32(t0[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		if any(&t36) {
			id40574cdfde0ec24(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43: R<1> = R([vaddq_u32(t39[0], t42[0])]);
		let t44 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45: R<1> = R([vmulq_u32(t43[0], t44[0])]);
		let t46: R<1> = R([vcltq_u32(t0[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48 = id5ea74a56baa53b1(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			ic59d194876c7ff52(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = id5ea74a56baa53b1(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 312);
		let t55 = splat(1u32);
		let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
		let t57: R<1> = R([vmulq_u32(t51[0], t56[0])]);
		let t58: R<1> = R([vcltq_u32(t0[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		if any(&t59) {
			let t60 = id5ea74a56baa53b1(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ie8b46ff15853b96b(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				ia36d6e0ceda626d0(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `cache_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib83edc942ac5f293(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: *const u8) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = i20fdf11b68c7cc01(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = R([vandq_u32(t0[0], t1[0])]);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x6[0])]);
		let t6 = splat(x5);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x7[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			let t12 = splat(4294967295u32);
			res = R([vbslq_u32(t11[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t13: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t13) {
			let t14: R<1>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i811c2976aac694ba(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				t14 = ib7b587036c326bc3(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21: R<1> = R([vandq_u32(t13[0], t14[0])]);
			{
				res = R([vbslq_u32(t21[0], x7[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
		}
		let t22: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t23 = splat(1u32);
		let t24: R<1> = R([vaddq_u32(x6[0], t23[0])]);
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = R([vandq_u32(t24[0], t25[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `bi_kept`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib872db620df98777(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i5557fd38ef0dfb5f(l, lid0, live, t0, t1, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = i5557fd38ef0dfb5f(l, lid0, t3, t5, t6, x2);
		t4 = R([vbslq_u32(t3[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `delta_instance`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib87c6892dfcb26ac(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = t0.wrapping_add(3u64.wrapping_mul(4u64) as usize);
	if ((x2) >= ((x3.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x4 = 0u32;
	loop {
		if !((x3.wrapping_add((x4.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() <= x2) { break; }
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `consolidate_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib881b6adb647fd35(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t23 = i6c657faeab41b8e6(l, lid0, arg0, t19, t20, x3, t21, t22);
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
								let t41 = ie4271d779e47ac9e(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ie4271d779e47ac9e(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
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

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8a67d8293fcd8b9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut [R<1>; 16], x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = x6 as usize;
		let t1 = splat(255u32);
		let t2: R<1> = R([vandq_u32((*x3)[t0][0], t1[0])]);
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
		let t5 = Z1;
		let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
		let t7 = words1(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = x6 as usize;
		let t9 = splat(65540u32);
		let t10: R<1> = R([vceqq_u32((*x3)[t8][0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(4u32);
		let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
		let t20 = words1(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = words1(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26: R<1> = R([vaddq_u32(x1[0], t25[0])]);
	let t27 = splat(x4);
	let t28 = words1(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30: R<1> = R([vaddq_u32(x1[0], t29[0])]);
	let t31 = splat(x4);
	i2fda202160dbcb07(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `wave_source_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8ac136404b55f68(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `atoms_append`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8b40942641df213(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> u32 {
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
	x6 = i891915d49d37c703(l, lid0, live, x1);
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
		let t12 = i3f6fd0a92e38e31c(l, lid0, t11, x1, &mut x10, &mut x11);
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

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8c1577fa9db923f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia15e57508cc34329(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `ic_line`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8e16e74bc527b71(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64) -> i64 {
	let mut x2: u64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x2 = (x0 as u64).wrapping_mul((x1 as u32) as u64);
	x3 = (x0 as i64).wrapping_mul(x1.wrapping_shr(32i64 as u32));
	res = (x3 as u64).wrapping_shl(16u64 as u32).wrapping_add(x2.wrapping_shr(16u64 as u32)) as i64;
	return res;
}

/// `wv_refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8e5a06b888390a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = idf5b6583818d6bfe(l, lid0, live, x0.wrapping_add(324usize), 0u32, x2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `parts_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8f6ffb1bfcd4b89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `chains_names_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8ff27fd109c0e5d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib91e3d2e2f228e55(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	let t3 = i6822bfd85dc4834e(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 200));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23: R<1> = R([vbicq_u32(live[0], t22[0])]);
	let mut t24: R<1> = t22;
	if any(&t23) {
		let t25 = ix_on(t23, t0);
		let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
		let mut t30: R<1> = t28;
		if any(&t29) {
			let t31 = ix_on(t29, t0);
			let t32 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t31, 200);
			let t33 = splat(4294967295u32);
			let t34: R<1> = R([vceqq_u32(t32[0], t33[0])]);
			t30 = R([vbslq_u32(t29[0], t34[0], t30[0])]);
		}
		t24 = R([vbslq_u32(t23[0], t30[0], t24[0])]);
	}
	let t35: R<1> = R([vandq_u32(live[0], t24[0])]);
	{
		live = R([vbicq_u32(live[0], t35[0])]);
	}
	if any(&live) {
		let t36 = ix_on(live, t6);
		let t37 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t36, 80);
		let t38: R<1> = R([vtstq_u32(t37[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		if any(&t39) {
			let t40 = ix_on(t39, t0);
			let t41 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t40, 200);
			let t42 = Z1;
			let t43: R<1> = R([vceqq_u32(t41[0], t42[0])]);
			let t44: R<1> = R([vandq_u32(t39[0], t43[0])]);
			{
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			let t45: R<1> = R([vandq_u32(t39[0], live[0])]);
			if any(&t45) {
				let t46: R<1>;
				let t47 = bits(&t45);
				if t47.count_ones() <= 2 {
					let mut t48 = [0u32; 8];
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t48[j] = t50;
					}
					t46 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					let t51: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t52: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = splat64(x0b as usize as u64) + t53;
					let t55 = cat_w(lo(t54), hi(t54));
					t46 = i046cb95311d890c8(l, lid0, t45, t55, t42);
				}
				let t56 = splat(16u32);
				let t57: R<1> = R([vcltq_u32(t46[0], t56[0])]);
				let mut t58 = Z2;
				let t59: R<1> = R([vandq_u32(t45[0], t57[0])]);
				let t60: R<1> = R([vbicq_u32(t45[0], t57[0])]);
				if any(&t59) {
					let t61 = ix_on(t59, t6);
					let t62 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t61, 80);
					let t63: R<1>;
					let t64 = bits(&t59);
					if t64.count_ones() <= 2 {
						let mut t65 = [0u32; 8];
						let mut t66 = t64;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t65[j] = t67;
						}
						t63 = core::mem::transmute::<[u32; 8], R<1>>(t65);
					} else {
						let t68: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t69: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = splat64(x0b as usize as u64) + t70;
						let t72 = cat_w(lo(t71), hi(t71));
						t63 = i046cb95311d890c8(l, lid0, t59, t72, t42);
					}
					let t73 = splat(8u32);
					let t74: R<1> = R([vmulq_u32(t73[0], t63[0])]);
					let t75 = splat(648u32);
					let t76: R<1> = R([vaddq_u32(t75[0], t74[0])]);
					let t77: R<1> = R([t76[0]]);
					let t78 = t62 + cat_w(t77, Z1);
					let t79 = lda_u64(t78, t59);
					t58 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t79[r], t58[r])));
				}
				{
					let t80 = splat64(0u64);
					t58 = R(core::array::from_fn(|r| vbslq_u32(t60[0], t80[r], t58[r])));
				}
				x3 = t58;
				let t81 = eq64(x3, splat64(0u64));
				let t82: R<1> = R([vandq_u32(t45[0], t81[0])]);
				{
					live = R([vbicq_u32(live[0], t82[0])]);
				}
				let t83: R<1> = R([vandq_u32(t45[0], live[0])]);
				if any(&t83) {
					let t84 = ix_on(t83, t6);
					let t85 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t84, 80);
					let t86 = t85 + splat64(632u64);
					x4 = lda_u32(t86, t83);
					let t87 = splat(3u32);
					let t88 = words1(t0);
					stj_u32(t83, t87, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t88[j] as usize * 200));
					let t89: R<2>;
					let t90 = bits(&t83);
					if t90.count_ones() <= 2 {
						let t91 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
						let t92 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t93 = [0u32; 16];
						let mut t94 = t90;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t91[8 + j] as u64) << 32 | t91[j] as u64, t92[j]);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[8 + j] = (t96 >> 32) as u32;
						}
						t89 = core::mem::transmute::<[u32; 16], R<2>>(t93);
					} else {
						t89 = i37f75ddbc29308b4(l, lid0, t83, x3, x4);
					}
					let t97 = words1(t0);
					stj_u64(t83, t89, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t97[j] as usize * 200));
					let t98 = ix_on(t83, t6);
					let t99 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t98, 80);
					let t100: R<2>;
					let t101 = bits(&t83);
					if t101.count_ones() <= 2 {
						let mut t102 = [0u32; 16];
						let mut t103 = t101;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t105: u64 = t104 as u64;
							t102[j] = t105 as u32;
							t102[8 + j] = (t105 >> 32) as u32;
						}
						t100 = core::mem::transmute::<[u32; 16], R<2>>(t102);
					} else {
						let t106: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t107: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t108 = cat_w(lo(t106), lo(t107));
						let t109 = splat64(x0b as usize as u64) + t108;
						let t110 = cat_w(lo(t109), hi(t109));
						t100 = ib450a0b110bca58b(l, lid0, t83, t110, 0u32);
					}
					let t111: R<1>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
						let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as i64, t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 8], R<1>>(t115);
					} else {
						t111 = i3e5aa0d5c66006d2(l, lid0, t83, t100, x4);
					}
					let t118 = splat(4u32);
					let t119: R<1> = R([vmulq_u32(t118[0], t111[0])]);
					let t120: R<1> = R([t119[0]]);
					let t121 = x3 + cat_w(t120, Z1);
					let t122 = t99 + t121;
					let t123 = lda_u32(t122, t83);
					let t124 = words1(t0);
					stj_u32(t83, t123, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t124[j] as usize * 200));
					let t125 = words1(t0);
					stj_u32(t83, t42, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t125[j] as usize * 200));
					live = R([vbicq_u32(live[0], t83[0])]);
				}
			}
		}
		if any(&live) {
			let t126 = ix_on(live, t0);
			let t127 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t126, 200);
			let t128 = Z1;
			let t129: R<1> = R([vcneq_u32(t127[0], t128[0])]);
			let t130: R<1> = R([vandq_u32(live[0], t129[0])]);
			let mut t131: R<1> = t129;
			if any(&t130) {
				let t132: R<1>;
				let t133 = bits(&t130);
				if t133.count_ones() <= 2 {
					let t134 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t135 = [0u32; 8];
					let mut t136 = t133;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t134[j]);
						t135[j] = if t137 { u32::MAX } else { 0 };
					}
					t132 = core::mem::transmute::<[u32; 8], R<1>>(t135);
				} else {
					t132 = i9b9ba94d3f9c3003(l, lid0, t130, x0b, x0i, x1);
				}
				let t138: R<1> = R([vmvnq_u32(t132[0])]);
				t131 = R([vbslq_u32(t130[0], t138[0], t131[0])]);
			}
			let t139: R<1> = R([vandq_u32(live[0], t131[0])]);
			if any(&t139) {
				let t140 = ix_on(t139, t0);
				let t141 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t140, 200);
				let t142 = words1(t0);
				stj_u32(t139, t141, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t142[j] as usize * 200));
				live = R([vbicq_u32(live[0], t139[0])]);
			}
			if any(&live) {
				let t143 = i854ce8e43c2e5790(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t144: R<1> = R([vandq_u32(live[0], t143[0])]);
				{
					live = R([vbicq_u32(live[0], t144[0])]);
				}
				if any(&live) {
					let t145 = ix_on(live, t0);
					let t146 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t145, 200);
					let t147: R<1> = R([vceqq_u32(t146[0], t128[0])]);
					let t148: R<1> = R([vandq_u32(live[0], t147[0])]);
					{
						live = R([vbicq_u32(live[0], t148[0])]);
					}
					if any(&live) {
						x5 = t128;
						let mut t149 = live;
						loop {
							let t150 = ix_on(t149, t0);
							let t151 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t150, 200);
							let t152: R<1> = R([vcltq_u32(x5[0], t151[0])]);
							let t153: R<1> = R([vandq_u32(t149[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t155, 80);
								let t157: R<1> = R([vcltq_u32(x5[0], t156[0])]);
								t154 = R([vbslq_u32(t153[0], t157[0], t154[0])]);
							}
							let t158: R<1> = R([vandq_u32(t149[0], t154[0])]);
							let mut t159: R<1> = t154;
							if any(&t158) {
								let t160 = ix_on(t158, t6);
								let t161 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t160, 80);
								let t162: R<1> = R([x5[0]]);
								let t163 = t161 + cat_w(t162, Z1);
								let t164 = lda_u8(t163, t158);
								let t165: R<1>;
								let t166 = bits(&t158);
								if t166.count_ones() <= 2 {
									let t167 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
									let mut t168 = [0u32; 8];
									let mut t169 = t166;
									while t169 != 0 {
										let j = t169.trailing_zeros() as usize;
										t169 &= t169 - 1;
										let t170 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t167[j]);
										t168[j] = t170;
									}
									t165 = core::mem::transmute::<[u32; 8], R<1>>(t168);
								} else {
									let t171: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t172: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t173 = cat_w(lo(t171), lo(t172));
									let t174 = splat64(x0b as usize as u64) + t173;
									let t175 = cat_w(lo(t174), hi(t174));
									t165 = i046cb95311d890c8(l, lid0, t158, t175, x5);
								}
								let t176: R<1> = R([vceqq_u32(t164[0], t165[0])]);
								t159 = R([vbslq_u32(t158[0], t176[0], t159[0])]);
							}
							t149 = R([vandq_u32(t149[0], t159[0])]);
							if !any(&t149) { break; }
							let t177 = x5;
							x5 = R([vsubq_u32(x5[0], t149[0])]);
						}
						x6 = 0u32;
						let mut t178 = live;
						loop {
							let mut t179 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t180 = ix_on(t178, t0);
								let t181 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t180, 200);
								t179 = R([vcltq_u32(x5[0], t181[0])]);
							}
							t178 = R([vandq_u32(t178[0], t179[0])]);
							if !any(&t178) { break; }
							let mut t182 = Z1;
							let mut t183 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t184 = ix_on(t178, t0);
								let t185 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t184, 200);
								let t186 = splat(1u32);
								t183 = R([vceqq_u32(t185[0], t186[0])]);
							}
							let t187: R<1> = R([vandq_u32(t178[0], t183[0])]);
							let mut t188: R<1> = t183;
							if any(&t187) {
								let t189 = ix_on(t187, t6);
								let t190 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t189, 80);
								let t191 = ne64(t190, splat64(0u64));
								t188 = R([vbslq_u32(t187[0], t191[0], t188[0])]);
							}
							let t192: R<1> = R([vandq_u32(t178[0], t188[0])]);
							let mut t193: R<1> = t188;
							if any(&t192) {
								let t194 = ix_on(t192, t6);
								let t195 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t194, 80);
								let t196: R<1> = R([vcneq_u32(t195[0], t16[0])]);
								t193 = R([vbslq_u32(t192[0], t196[0], t193[0])]);
							}
							let t197: R<1> = R([vandq_u32(t178[0], t193[0])]);
							if any(&t197) {
								let t198 = ix_on(t197, t6);
								let t199 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t198, 80);
								let t200: R<1>;
								let t201 = bits(&t197);
								if t201.count_ones() <= 2 {
									let mut t202 = [0u32; 8];
									let mut t203 = t201;
									while t203 != 0 {
										let j = t203.trailing_zeros() as usize;
										t203 &= t203 - 1;
										let t204 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t202[j] = t204;
									}
									t200 = core::mem::transmute::<[u32; 8], R<1>>(t202);
								} else {
									let t205: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t206: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t207 = cat_w(lo(t205), lo(t206));
									let t208 = splat64(x0b as usize as u64) + t207;
									let t209 = cat_w(lo(t208), hi(t208));
									t200 = i046cb95311d890c8(l, lid0, t197, t209, t128);
								}
								let t210: R<2>;
								let t211 = bits(&t197);
								if t211.count_ones() <= 2 {
									let t212 = core::mem::transmute::<R<2>, [u32; 16]>(t199);
									let t213 = core::mem::transmute::<R<1>, [u32; 8]>(t200);
									let mut t214 = [0u32; 16];
									let mut t215 = t211;
									while t215 != 0 {
										let j = t215.trailing_zeros() as usize;
										t215 &= t215 - 1;
										let t216 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t212[8 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8, t213[j]);
										let t217: u64 = t216 as usize as u64;
										t214[j] = t217 as u32;
										t214[8 + j] = (t217 >> 32) as u32;
									}
									t210 = core::mem::transmute::<[u32; 16], R<2>>(t214);
								} else {
									t210 = i041a820f3f3153ad(l, lid0, t197, t199, t200);
								}
								x7 = t210;
								let t218 = addrs_w(x7, t197);
								let t219 = ne64(x7, splat64(0u64));
								let t220: R<1> = R([vandq_u32(t197[0], t219[0])]);
								if any(&t220) {
									let t221: R<2>;
									let t222 = bits(&t220);
									if t222.count_ones() <= 2 {
										let mut t223 = [0u32; 16];
										let mut t224 = t222;
										while t224 != 0 {
											let j = t224.trailing_zeros() as usize;
											t224 &= t224 - 1;
											let t225 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t226: u64 = t225 as u64;
											t223[j] = t226 as u32;
											t223[8 + j] = (t226 >> 32) as u32;
										}
										t221 = core::mem::transmute::<[u32; 16], R<2>>(t223);
									} else {
										let t227: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
										let t228: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
										let t229 = cat_w(lo(t227), lo(t228));
										let t230 = splat64(x0b as usize as u64) + t229;
										let t231 = cat_w(lo(t230), hi(t230));
										t221 = ib450a0b110bca58b(l, lid0, t220, t231, 0u32);
									}
									let t232 = i76916c19f6a6947e(l, lid0, t220, x7, t221);
									let t233 = ix_on(t220, t6);
									let t234 = ld_u32((t232.as_ptr() as *const u8) as *const u8, t233, 8);
									x8_0 = R([vbslq_u32(t220[0], t234[0], x8_0[0])]);
									let t235 = ix_on(t220, t6);
									let t236 = ld_u32((t232.as_ptr() as *const u8).wrapping_add(4) as *const u8, t235, 8);
									x8_4 = R([vbslq_u32(t220[0], t236[0], x8_4[0])]);
									let t237 = splat(5u32);
									let t238 = words1(t0);
									stj_u32(t220, t237, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t238[j] as usize * 200));
									let t239 = x7 + splat64(136u64);
									let t240: [usize; 8] = core::array::from_fn(|j| t218[j].wrapping_add(136u64 as u64 as usize));
									let t241 = ix_on(t220, t6);
									let t242 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t241, 80);
									let t243 = t239 - t242;
									let t244: u64 = 1i64 as u64;
									let t245 = splat(t244 as u32);
									let t246 = splat((t244 >> 32) as u32);
									let (mut t247xl, mut t247xh, mut t247yl, mut t247yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t247xl.as_mut_ptr().add(0), t243[0]); vst1q_u32(t247xh.as_mut_ptr().add(0), t243[1]); vst1q_u32(t247yl.as_mut_ptr().add(0), t245[0]); vst1q_u32(t247yh.as_mut_ptr().add(0), t246[0]);
									for j in 0..8 { let q = (((t247xh[j] as u64) << 32 | t247xl[j] as u64) as i64).checked_div(((t247yh[j] as u64) << 32 | t247yl[j] as u64) as i64).unwrap_or(0) as u64; t247xl[j] = q as u32; t247xh[j] = (q >> 32) as u32; }
									let t248: R<1> = R([vld1q_u32(t247xl.as_ptr().add(0))]);
									let t249: R<1> = R([vld1q_u32(t247xh.as_ptr().add(0))]);
									let t250 = cat_w(t248, t249);
									let t251: R<1> = R([t250[0]]);
									let t252 = words1(t0);
									stj_u32(t220, t251, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t252[j] as usize * 200));
									let t253 = words1(t0);
									stj_u32(t220, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t253[j] as usize * 200));
									let t254 = words1(t0);
									stj_u32(t220, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t254[j] as usize * 200));
									live = R([vbicq_u32(live[0], t220[0])]);
								}
							}
							let t255: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t182[0])]);
							if any(&t255) {
								x9 = 0u32;
								let t256: R<1>;
								let t257 = bits(&t255);
								if t257.count_ones() <= 2 {
									let mut t258 = [0u32; 8];
									let mut t259 = t257;
									while t259 != 0 {
										let j = t259.trailing_zeros() as usize;
										t259 &= t259 - 1;
										let t260: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t261 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t260);
										t258[j] = t261;
									}
									t256 = core::mem::transmute::<[u32; 8], R<1>>(t258);
								} else {
									t256 = i1d154bedb7f4de09(l, lid0, t255, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t256;
								let mut t262 = t255;
								loop {
									let t263 = splat(x9);
									let t264: R<1> = R([vcltq_u32(t263[0], x10[0])]);
									t262 = R([vandq_u32(t262[0], t264[0])]);
									if !any(&t262) { break; }
									let mut t265 = Z1;
									let t266: R<2>;
									let t267 = bits(&t262);
									if t267.count_ones() <= 2 {
										let mut t268 = [0u32; 16];
										let mut t269 = t267;
										while t269 != 0 {
											let j = t269.trailing_zeros() as usize;
											t269 &= t269 - 1;
											let t270: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t271 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t270, x9);
											let t272: u64 = t271 as usize as u64;
											t268[j] = t272 as u32;
											t268[8 + j] = (t272 >> 32) as u32;
										}
										t266 = core::mem::transmute::<[u32; 16], R<2>>(t268);
									} else {
										t266 = i8c672693af5a6bcf(l, lid0, t262, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t266;
									let t273 = addrs_w(x11, t262);
									let t274 = x11 + splat64(0u64);
									let t275: [usize; 8] = core::array::from_fn(|j| t273[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t275[j] as *const u8) as *const u8);
									let t276 = x11 + splat64(4u64);
									let t277: [usize; 8] = core::array::from_fn(|j| t273[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t277[j] as *const u8) as *const u8);
									let t278: R<1>;
									if ((x6) == (0u32)) {
										let t279: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t280: R<1> = R([vandq_u32(t262[0], t279[0])]);
										let mut t281: R<1> = t279;
										if any(&t280) {
											let t282 = ix_on(t280, t0);
											let t283 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t282, 200);
											let t284: R<1> = R([vcgeq_u32(x12[0], t283[0])]);
											t281 = R([vbslq_u32(t280[0], t284[0], t281[0])]);
										}
										t278 = R([vshrq_n_u32::<31>(t281[0])]);
									} else {
										let t285: R<1> = R([vceqq_u32(x13[0], t128[0])]);
										let t286: R<1> = R([vandq_u32(t262[0], t285[0])]);
										let mut t287: R<1> = t285;
										if any(&t286) {
											let t288 = ix_on(t286, t0);
											let t289 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t288, 200);
											let t290: R<1> = R([vceqq_u32(x12[0], t289[0])]);
											t287 = R([vbslq_u32(t286[0], t290[0], t287[0])]);
										}
										t278 = R([vshrq_n_u32::<31>(t287[0])]);
									}
									x14 = R([vtstq_u32(t278[0], t278[0])]);
									x15 = 0u32;
									let mut t291 = t262;
									loop {
										let t292 = ix_on(t291, t0);
										let t293 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t292, 200);
										let t294 = splat(x15);
										let t295: R<1> = R([vcltq_u32(t294[0], t293[0])]);
										let t296: R<1> = R([vandq_u32(t295[0], x14[0])]);
										t291 = R([vandq_u32(t291[0], t296[0])]);
										if !any(&t291) { break; }
										let t297: R<1>;
										let t298 = bits(&t291);
										if t298.count_ones() <= 2 {
											let t299 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
											let mut t300 = [0u32; 8];
											let mut t301 = t298;
											while t301 != 0 {
												let j = t301.trailing_zeros() as usize;
												t301 &= t301 - 1;
												let t302 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t299[8 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, x15);
												t300[j] = t302;
											}
											t297 = core::mem::transmute::<[u32; 8], R<1>>(t300);
										} else {
											let t303 = splat(x15);
											t297 = i71630803d8011a34(l, lid0, t291, x11, t303);
										}
										let t304: R<1>;
										let t305 = bits(&t291);
										if t305.count_ones() <= 2 {
											let mut t306 = [0u32; 8];
											let mut t307 = t305;
											while t307 != 0 {
												let j = t307.trailing_zeros() as usize;
												t307 &= t307 - 1;
												let t308 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t306[j] = t308;
											}
											t304 = core::mem::transmute::<[u32; 8], R<1>>(t306);
										} else {
											let t309: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t310: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t311 = cat_w(lo(t309), lo(t310));
											let t312 = splat64(x0b as usize as u64) + t311;
											let t313 = cat_w(lo(t312), hi(t312));
											let t314 = splat(x15);
											t304 = i046cb95311d890c8(l, lid0, t291, t313, t314);
										}
										let t315: R<1> = R([vceqq_u32(t297[0], t304[0])]);
										x14 = R([vbslq_u32(t291[0], t315[0], x14[0])]);
										let t316: R<1> = R([vandq_u32(t291[0], live[0])]);
										let t317 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t318: R<1> = R([vmvnq_u32(x14[0])]);
									let t319: R<1> = R([vandq_u32(t262[0], t318[0])]);
									if any(&t319) {
										t265 = R([vorrq_u32(t265[0], t319[0])]);
									}
									let t320: R<1> = R([vbicq_u32(vandq_u32(t262[0], live[0]), t265[0])]);
									if any(&t320) {
										if ((x6) == (0u32)) {
											let t321 = splat(4u32);
											let t322 = words1(t0);
											stj_u32(t320, t321, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t322[j] as usize * 200));
											let t323: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t324: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t325 = cat_w(lo(t323), lo(t324));
											let t326 = splat64(x0b as usize as u64) + t325;
											let t327 = cat_w(lo(t326), hi(t326));
											idc1b34ac8222b51c(l, lid0, t320, t327, x11);
											live = R([vbicq_u32(live[0], t320[0])]);
										}
										let t328: R<1> = R([vbicq_u32(vandq_u32(t320[0], live[0]), t265[0])]);
										if any(&t328) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t329 = t328;
											loop {
												let t330 = ix_on(t329, t0);
												let t331 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t330, 200);
												let t332 = splat(x17);
												let t333: R<1> = R([vcltq_u32(t332[0], t331[0])]);
												t329 = R([vandq_u32(t329[0], t333[0])]);
												if !any(&t329) { break; }
												let t334 = ix_on(t329, t6);
												let t335 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t334, 80);
												let t336: R<2>;
												let t337 = bits(&t329);
												if t337.count_ones() <= 2 {
													let mut t338 = [0u32; 16];
													let mut t339 = t337;
													while t339 != 0 {
														let j = t339.trailing_zeros() as usize;
														t339 &= t339 - 1;
														let t340 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t341: u64 = t340 as u64;
														t338[j] = t341 as u32;
														t338[8 + j] = (t341 >> 32) as u32;
													}
													t336 = core::mem::transmute::<[u32; 16], R<2>>(t338);
												} else {
													let t342: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
													let t343: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
													let t344 = cat_w(lo(t342), lo(t343));
													let t345 = splat64(x0b as usize as u64) + t344;
													let t346 = cat_w(lo(t345), hi(t345));
													t336 = ib450a0b110bca58b(l, lid0, t329, t346, x17);
												}
												let t347: R<2>;
												let t348 = bits(&t329);
												if t348.count_ones() <= 2 {
													let t349 = core::mem::transmute::<R<2>, [u32; 16]>(t335);
													let t350 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
													let t351 = core::mem::transmute::<R<2>, [u32; 16]>(t336);
													let mut t352 = [0u32; 16];
													let mut t353 = t348;
													while t353 != 0 {
														let j = t353.trailing_zeros() as usize;
														t353 &= t353 - 1;
														let t354 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t349[8 + j] as u64) << 32 | t349[j] as u64) as usize as *const u8, 0u32, (t350[8 + j] as u64) << 32 | t350[j] as u64, (t351[8 + j] as u64) << 32 | t351[j] as u64);
														let t355: u64 = t354;
														t352[j] = t355 as u32;
														t352[8 + j] = (t355 >> 32) as u32;
													}
													t347 = core::mem::transmute::<[u32; 16], R<2>>(t352);
												} else {
													t347 = i9746db4fcee249a6(l, lid0, t329, t335, 0u32, x16, t336);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t329[0], t347[r], x16[r])));
												let t356: R<1> = R([vandq_u32(t329[0], live[0])]);
												let t357 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t358 = ix_on(t328, t6);
											let t359 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t358, 80);
											let t360: R<2>;
											let t361 = bits(&t328);
											if t361.count_ones() <= 2 {
												let t362 = core::mem::transmute::<R<2>, [u32; 16]>(t359);
												let t363 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
												let mut t364 = [0u32; 16];
												let mut t365 = t361;
												while t365 != 0 {
													let j = t365.trailing_zeros() as usize;
													t365 &= t365 - 1;
													let t366 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t362[8 + j] as u64) << 32 | t362[j] as u64) as usize as *const u8, 0u32, x9, (t363[8 + j] as u64) << 32 | t363[j] as u64);
													let t367: u64 = t366;
													t364[j] = t367 as u32;
													t364[8 + j] = (t367 >> 32) as u32;
												}
												t360 = core::mem::transmute::<[u32; 16], R<2>>(t364);
											} else {
												t360 = ic27d7adb93d375ca(l, lid0, t328, t359, 0u32, x9, x16);
											}
											x18 = t360;
											let t368 = splat(1u32);
											let t369 = words1(t0);
											stj_u32(t328, t368, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t369[j] as usize * 200));
											let t370 = splat(x9);
											let t371 = words1(t0);
											stj_u32(t328, t370, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t371[j] as usize * 200));
											let t372 = shr64(x18, 32u64 as u32);
											let t373: R<1> = R([t372[0]]);
											let t374 = words1(t0);
											stj_u32(t328, t373, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t374[j] as usize * 200));
											let t375 = ix_on(t328, t0);
											let t376 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t375, 200);
											let t377: R<1> = R([x18[0]]);
											let t378: R<1> = R([vaddq_u32(t376[0], t377[0])]);
											let t379 = words1(t0);
											stj_u32(t328, t378, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t379[j] as usize * 200));
											live = R([vbicq_u32(live[0], t328[0])]);
										}
									}
									let t380: R<1> = R([vandq_u32(t262[0], live[0])]);
									let t381 = x9;
									x9 = x9.wrapping_add(1u32);
									t262 = R([vandq_u32(t262[0], live[0])]);
								}
							}
							let t382: R<1> = R([vandq_u32(t178[0], live[0])]);
							let t383 = x6;
							x6 = x6.wrapping_add(1u32);
							t178 = R([vandq_u32(t178[0], live[0])]);
						}
						if any(&live) {
							let t384: R<1> = R([vceqq_u32(x5[0], t128[0])]);
							let t385: R<1> = R([vandq_u32(live[0], t384[0])]);
							{
								live = R([vbicq_u32(live[0], t385[0])]);
							}
							if any(&live) {
								let t386 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t386, 80);
								let t387 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t387, 80);
								let mut t388 = live;
								loop {
									let t389: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t388 = R([vandq_u32(t388[0], t389[0])]);
									if !any(&t388) { break; }
									let t390: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t390[0], vdupq_n_s32(-1))]);
									let t391: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t392: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t393 = cat_w(lo(t391), lo(t392));
									let t394 = splat64(x0b as usize as u64) + t393;
									let t395 = cat_w(lo(t394), hi(t394));
									let t396 = i485640264fbfc78d(l, lid0, t388, t395, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t397 = splat(0i32 as u32);
									let t398: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t396[0]), vreinterpretq_s32_u32(t397[0]))]);
									let t399: R<1> = R([vandq_u32(t388[0], t398[0])]);
									{
										let t400 = splat(1u32);
										let t401: R<1> = R([vaddq_u32(x21[0], t400[0])]);
										x19 = R([vbslq_u32(t399[0], t401[0], x19[0])]);
									}
									let t402: R<1> = R([vbicq_u32(t388[0], t398[0])]);
									{
										x20 = R([vbslq_u32(t402[0], x21[0], x20[0])]);
									}
								}
								let t403 = words1(t0);
								stj_u32(live, t128, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t403[j] as usize * 200));
								let t404 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t404[j] as usize * 200));
								let t405 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t405[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}

/// `wv_up`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib927e19b631d6c14(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2 = splat(7u32);
	let t3: R<1> = R([vceqq_u32(x0[0], t2[0])]);
	res = R([vorrq_u32(t1[0], t3[0])]);
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9484c2bb8693485(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = i7c06605db28e5d24(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i84ae757f3a7328b8(l, lid0, live, x0);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t7 = bits(&live);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t9 = bits(&live);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t11 = bits(&live);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12 = i435eafb5f81714af(l, lid0, live, x2);
		let t13 = bits(&live);
		if t13 != 0 {
		    let j = 31 - t13.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t12)[j]);
		}
		let t14 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		let t15 = i50a5c4af9858619e(l, lid0, live, x0, t14);
		let t16 = bits(&live);
		if t16 != 0 {
		    let j = 31 - t16.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t15)[j]);
		}
		let t17 = ifffd04008e69d207(l, lid0, live, x2);
		let t18 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
		let t20 = bits(&live);
		if t20 != 0 {
		    let j = 31 - t20.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t19)[j]);
		}
		let t21 = x2 + splat64(344u64);
		let t22: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
		let t24 = bits(&live);
		if t24 != 0 {
		    let j = 31 - t24.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t23)[j]);
		}
		let t25 = x2 + splat64(348u64);
		let t26: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t27 = ldj_u32(|j| (t26[j] as *const u8) as *const u8);
		let t28 = bits(&live);
		if t28 != 0 {
		    let j = 31 - t28.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t27)[j]);
		}
		let t29 = x2 + splat64(344u64);
		let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t31 = t29 + splat64(48u64);
		let t32: [usize; 8] = core::array::from_fn(|j| t30[j].wrapping_add(48u64 as u64 as usize));
		let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
		let t34 = bits(&live);
		if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t33[8 + j] as u64) << 32 | t33[j] as u64) as u64 as usize as *const u8); }
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	let t35 = x2 + splat64(336u64);
	let t36: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38 = x2 + t37;
	let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
	let t40 = bits(&live);
	if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8); }
	let t41 = x2 + splat64(344u64);
	let t42: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t43 = ldj_u64(|j| (t42[j] as *const u8) as *const u8);
	let t44 = x2 + t43;
	let t45 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
	let t46 = bits(&live);
	if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t45[8 + j] as u64) << 32 | t45[j] as u64) as u64 as usize as *const u8); }
	let t47 = x2 + splat64(352u64);
	let t48: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
	let t50 = x2 + t49;
	let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t50);
	let t52 = bits(&live);
	if t52 != 0 { let j = 31 - t52.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t51[8 + j] as u64) << 32 | t51[j] as u64) as u64 as usize as *const u8); }
	let t53 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t53);
	let t54 = x2 + splat64(444u64);
	let t55: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
	let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
	let t57 = bits(&live);
	if t57 != 0 {
	    let j = 31 - t57.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t56)[j]);
	}
	let mut t58 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
	if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
		let t59 = x2 + splat64(392u64);
		let t60: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t61 = ldj_u64(|j| (t60[j] as *const u8) as *const u8);
		t58 = ne64(t61, splat64(0u64));
	}
	let mut t62 = Z2;
	let t63: R<1> = R([vandq_u32(live[0], t58[0])]);
	let t64: R<1> = R([vbicq_u32(live[0], t58[0])]);
	{
		let t65 = x2 + splat64(392u64);
		let t66: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t67 = ldj_u64(|j| (t66[j] as *const u8) as *const u8);
		let t68 = x2 + t67;
		t62 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t68[r], t62[r])));
	}
	{
		let t69 = splat64(0u64);
		t62 = R(core::array::from_fn(|r| vbslq_u32(t64[0], t69[r], t62[r])));
	}
	let t70 = core::mem::transmute::<R<2>, [u32; 16]>(t62);
	let t71 = bits(&live);
	if t71 != 0 { let j = 31 - t71.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8); }
	let t72 = if39b3c31646052eb(l, lid0, live, x2);
	let t73 = bits(&live);
	if t73 != 0 {
	    let j = 31 - t73.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t72)[j]);
	}
	let t74: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t74 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t74 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t74);
	let t75 = x2 + splat64(432u64);
	let t76: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = bits(&live);
	if t78 != 0 {
	    let j = 31 - t78.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t77)[j]);
	}
	let t79 = x2 + splat64(436u64);
	let t80: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
	let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
	let t82 = bits(&live);
	if t82 != 0 {
	    let j = 31 - t82.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t81)[j]);
	}
	let t83 = x2 + splat64(432u64);
	let t84: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t85 = t83 + splat64(48u64);
	let t86: [usize; 8] = core::array::from_fn(|j| t84[j].wrapping_add(48u64 as u64 as usize));
	let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
	let t88 = bits(&live);
	if t88 != 0 { let j = 31 - t88.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t87[8 + j] as u64) << 32 | t87[j] as u64) as u64 as usize as *const u8); }
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `ukl_tg_exclusive_sum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib959f363e7329cc2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z1;
		let t0 = iota(x4);
		x9 = if7de10d30ee36032(l, lid0, live, x0, t0, &mut x8);
		x7_0 = R([vsubq_u32(x9[0], x0[0])]);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 8];
		let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x7_0);
		let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x7_4);
		for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = idcc264b50ac979e0(l, lid0, live, x0, t4);
	let t5 = splat(7u32);
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x10)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	if ((x6) <= (8u32)) {
		let t9 = splat(x6);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		if any(&t12) {
			let mut t14: R<1>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z1;
				let t19 = words1(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t20 = Z1;
			t11 = R([vbslq_u32(t13[0], t20[0], t11[0])]);
		}
		x11 = t11;
		x12 = idcc264b50ac979e0(l, lid0, live, x11, t4);
		let t21: R<1> = R([vsubq_u32(x12[0], x11[0])]);
		let t22 = splat(x5);
		let t23 = idb2b372f05ad580c(l, lid0, live, t21, t22);
		let t24: R<1> = R([vaddq_u32(t23[0], x10[0])]);
		x7_0 = R([vsubq_u32(t24[0], x0[0])]);
		x7_4 = idb2b372f05ad580c(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31: R<1> = R([vaddq_u32(t30[0], x10[0])]);
		x7_0 = R([vsubq_u32(t31[0], x0[0])]);
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i20df2760bcb5ce2d(l, lid0, live);
	let mut t32 = [[0u8; 8]; 8];
	let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x7_0);
	let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x7_4);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `house_hash_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib969cad30dabc045(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = id6cb6480bc2e3961(l, lid0, live, x1, arg0, x2);
	res = idb16c44b2d552bb4(l, lid0, live, t0);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib995ceabe724d2e0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i4f52d341ecedc41c(l, lid0, live, x0, x1, x2);
	let t1 = i89cb8ce54b744ad9(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba4b1aab4d86ce52(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = i69b7e33750a67faf(l, lid0, live, x0.wrapping_add(8usize), x1);
	let t0: i64;
	if ((x2) == (0u32)) {
		t0 = x3;
	} else {
		let t1 = i69b7e33750a67faf(l, lid0, live, x0.wrapping_add(72usize), x1);
		t0 = ((x3 as u64).wrapping_shl((x2 as u64) as u32) | (t1 as u64)) as i64;
	}
	res = t0;
	return res;
}

/// `ch_lower_fn`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba62014ca1eff46f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: &mut R<1>, x8: &mut R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x26: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x32, mut x33, mut x34] = [Z1; 21];
	let [mut x9, mut x10, mut x11, mut x31] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x9 = i06075312dc75a2e4(l, lid0, live, x0, x6);
	x10 = i42f483990c06e008(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(5u32);
	x11 = ie26c776c012e6ba3(l, lid0, live, t0, t1, x6, t2);
	x12 = ia5d3aec5dfe2a5db(l, lid0, live, x0, x4, x5, x9, x10);
	let t3 = splat(4294967295u32);
	x15 = t3;
	let t4 = ideae9293810efeb0(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x12, &mut x13, &mut x14);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = splat64(x1 as usize as u64);
		let t9 = iac435d1ad89fea18(l, lid0, t6, t8, x11, x12, x13, x14, &mut x15);
		t5 = R([vbslq_u32(t6[0], t9[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x16 = t5;
	let t10: R<1> = R([vceqq_u32(x16[0], t3[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	if any(&t11) {
		let t12 = Z1;
		let t13: R<1> = R([vceqq_u32(x12[0], t12[0])]);
		let mut t14 = Z1;
		let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
		let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
		{
			t14 = R([vbslq_u32(t15[0], t12[0], t14[0])]);
		}
		{
			let t17 = splat(1u32);
			let t18: R<1> = R([vsubq_u32(x12[0], t17[0])]);
			t14 = R([vbslq_u32(t16[0], t18[0], t14[0])]);
		}
		let t19: R<1>;
		let t20 = bits(&t11);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t23 = [0u32; 8];
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i19885422937d9c6c(l, lid0, splat(u32::MAX), x1, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64, t22[j]);
				t23[j] = t25;
			}
			t19 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			let t26 = splat64(x1 as usize as u64);
			t19 = ia89142a399515d06(l, lid0, t11, t26, x11, t14);
		}
		let t27: R<1> = R([vceqq_u32(t19[0], t3[0])]);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t11[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t11[0], t27[0])]);
		{
			let t31 = splat(10u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			let t32 = splat(11u32);
			t28 = R([vbslq_u32(t30[0], t32[0], t28[0])]);
		}
		res = R([vbslq_u32(t11[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t33 = splat(1u32);
		x17 = R([vsubq_u32(x12[0], t33[0])]);
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i2ff0bb08fdfb6826(l, lid0, splat(u32::MAX), x1, t36[j]);
				t37[j] = if t39 { u32::MAX } else { 0 };
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
		} else {
			let t40 = splat64(x1 as usize as u64);
			t34 = if8216ae3a36ffdfc(l, lid0, live, t40, x15);
		}
		x18 = t34;
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
			let mut t44 = [0u32; 8];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i4c5607e976bd8cb0(l, lid0, splat(u32::MAX), x1, t43[j]);
				t44[j] = t46;
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t44);
		} else {
			t41 = i8325e7d25dbae902(l, lid0, live, x1, x15);
		}
		x19 = t41;
		x20 = x17;
		x21 = splat(528u32);
		x22 = x17;
		let t47 = Z1;
		let t48: R<1> = R([vcneq_u32(x16[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
		{
			let t50: R<1> = R([vaddq_u32(t33[0], x16[0])]);
			let t51: R<1>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let t54 = core::mem::transmute::<R<1>, [u32; 8]>(t50);
				let mut t55 = [0u32; 8];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i0497aa5f31fe3e14(l, lid0, splat(u32::MAX), x1, t53[j], t54[j]);
					t55[j] = t57;
				}
				t51 = core::mem::transmute::<[u32; 8], R<1>>(t55);
			} else {
				let t58 = splat64(x1 as usize as u64);
				t51 = ifd3afb788f5e3f41(l, lid0, t49, t58, x15, t50);
			}
			x23 = t51;
			let t59: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
			let t60 = splat(255u32);
			let t61: R<1> = R([vandq_u32(t59[0], t60[0])]);
			x19 = R([vbslq_u32(t49[0], t61[0], x19[0])]);
			let t62: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t63 = splat(15u32);
			let t64: R<1> = R([vandq_u32(t62[0], t63[0])]);
			x20 = R([vbslq_u32(t49[0], t64[0], x20[0])]);
			let t65: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((20u32 & 31) as i32)))]);
			x21 = R([vbslq_u32(t49[0], t65[0], x21[0])]);
			let t66: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))]);
			let t67: R<1> = R([vandq_u32(t66[0], t63[0])]);
			let t68: R<1>;
			let t69 = bits(&t49);
			if t69.count_ones() <= 2 {
				let t70 = core::mem::transmute::<R<1>, [u32; 8]>(t67);
				let t71 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
				let mut t72 = [0u32; 8];
				let mut t73 = t69;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), t70[j], t71[j] != 0);
					t72[j] = t74;
				}
				t68 = core::mem::transmute::<[u32; 8], R<1>>(t72);
			} else {
				t68 = i64bf722434a89e9e(l, lid0, t49, t67, x18);
			}
			x22 = R([vbslq_u32(t49[0], t68[0], x22[0])]);
		}
		let t75 = splat(4u32);
		let t76: R<1> = R([vmulq_u32(t75[0], x3[0])]);
		let t77: R<1> = R([vaddq_u32(x2[0], t76[0])]);
		let t78 = splat(9u32);
		let t79 = words1(t77);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80: R<1> = R([x11[0]]);
		let t81: R<1> = R([vaddq_u32(x3[0], t33[0])]);
		let t82: R<1> = R([vmulq_u32(t75[0], t81[0])]);
		let t83: R<1> = R([vaddq_u32(x2[0], t82[0])]);
		let t84 = words1(t83);
		stj_u32(live, t80, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85: R<1> = R([vaddq_u32(x20[0], t33[0])]);
		let t86 = splat(2u32);
		let t87: R<1> = R([vaddq_u32(x3[0], t86[0])]);
		let t88: R<1> = R([vmulq_u32(t75[0], t87[0])]);
		let t89: R<1> = R([vaddq_u32(x2[0], t88[0])]);
		let t90 = words1(t89);
		stj_u32(live, t85, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(3u32);
		let t92: R<1> = R([vaddq_u32(x3[0], t91[0])]);
		let t93: R<1> = R([vmulq_u32(t75[0], t92[0])]);
		let t94: R<1> = R([vaddq_u32(x2[0], t93[0])]);
		let t95 = words1(t94);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		let t96: R<1> = R([x9[0]]);
		let t97: R<1> = R([vaddq_u32(x3[0], t75[0])]);
		let t98: R<1> = R([vmulq_u32(t75[0], t97[0])]);
		let t99: R<1> = R([vaddq_u32(x2[0], t98[0])]);
		let t100 = words1(t99);
		stj_u32(live, t96, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101: R<1> = R([x10[0]]);
		let t102: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		let t103: R<1> = R([vmulq_u32(t75[0], t102[0])]);
		let t104: R<1> = R([vaddq_u32(x2[0], t103[0])]);
		let t105 = words1(t104);
		stj_u32(live, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let t106 = splat(6u32);
		let t107: R<1> = R([vaddq_u32(x3[0], t106[0])]);
		let t108: R<1> = R([vmulq_u32(t75[0], t107[0])]);
		let t109: R<1> = R([vaddq_u32(x2[0], t108[0])]);
		let t110 = words1(t109);
		stj_u32(live, t3, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
		let t111 = splat(7u32);
		let t112: R<1> = R([vaddq_u32(x3[0], t111[0])]);
		let t113: R<1> = R([vmulq_u32(t75[0], t112[0])]);
		let t114: R<1> = R([vaddq_u32(x2[0], t113[0])]);
		let t115 = words1(t114);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
		x24 = t3;
		x25 = t47;
		x26 = 0u32;
		let mut t116 = live;
		loop {
			let t117 = splat(x26);
			let t118: R<1> = R([vcleq_u32(t117[0], x20[0])]);
			t116 = R([vandq_u32(t116[0], t118[0])]);
			if !any(&t116) { break; }
			let t119 = splat(8u32);
			let t120: R<1> = R([vaddq_u32(x3[0], t119[0])]);
			let t121 = splat(4u32.wrapping_mul(x26));
			x27 = R([vaddq_u32(t120[0], t121[0])]);
			let t122: R<1> = R([vmulq_u32(t75[0], x27[0])]);
			let t123: R<1> = R([vaddq_u32(x2[0], t122[0])]);
			let t124 = words1(t123);
			stj_u32(t116, t47, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(x26);
			let t126: R<1> = R([vceqq_u32(t125[0], x20[0])]);
			let mut t127 = Z1;
			let t128: R<1> = R([vandq_u32(t116[0], t126[0])]);
			let t129: R<1> = R([vbicq_u32(t116[0], t126[0])]);
			{
				t127 = R([vbslq_u32(t128[0], t3[0], t127[0])]);
			}
			{
				let t130: R<1> = R([vshlq_u32(x21[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x26) & 31) as i32)))]);
				let t131 = splat(15u32);
				let t132: R<1> = R([vandq_u32(t130[0], t131[0])]);
				t127 = R([vbslq_u32(t129[0], t132[0], t127[0])]);
			}
			x28 = t127;
			x29 = t111;
			x30 = t47;
			let t133 = splat64(0i64 as u64);
			x31 = t133;
			let t134 = splat(15u32);
			let t135: R<1> = R([vcneq_u32(x28[0], t134[0])]);
			let t136: R<1> = R([vandq_u32(t116[0], t135[0])]);
			if any(&t136) {
				let t137 = splat(x26);
				let t138: R<1> = R([vceqq_u32(t137[0], x20[0])]);
				let mut t139 = Z1;
				let t140: R<1> = R([vandq_u32(t136[0], t138[0])]);
				let t141: R<1> = R([vbicq_u32(t136[0], t138[0])]);
				{
					t139 = R([vbslq_u32(t140[0], x22[0], t139[0])]);
				}
				if any(&t141) {
					let t142 = splat(14u32);
					let t143: R<1> = R([vceqq_u32(x28[0], t142[0])]);
					let mut t144 = Z1;
					let t145: R<1> = R([vandq_u32(t141[0], t143[0])]);
					let t146: R<1> = R([vbicq_u32(t141[0], t143[0])]);
					{
						t144 = R([vbslq_u32(t145[0], x17[0], t144[0])]);
					}
					if any(&t146) {
						let t147: R<1>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
							let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
							let mut t151 = [0u32; 8];
							let mut t152 = t148;
							while t152 != 0 {
								let j = t152.trailing_zeros() as usize;
								t152 &= t152 - 1;
								let t153 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), t149[j], t150[j] != 0);
								t151[j] = t153;
							}
							t147 = core::mem::transmute::<[u32; 8], R<1>>(t151);
						} else {
							t147 = i64bf722434a89e9e(l, lid0, t146, x28, x18);
						}
						t144 = R([vbslq_u32(t146[0], t147[0], t144[0])]);
					}
					t139 = R([vbslq_u32(t141[0], t144[0], t139[0])]);
				}
				x32 = t139;
				let t154 = splat64(x1 as usize as u64);
				x33 = i0175418bf2e0ec54(l, lid0, t136, x0, t154, x4, x5, x6, x32);
				let t155: R<1> = R([vceqq_u32(x33[0], t3[0])]);
				let mut t156 = Z1;
				let t157: R<1> = R([vandq_u32(t136[0], t155[0])]);
				let t158: R<1> = R([vbicq_u32(t136[0], t155[0])]);
				{
					t156 = R([vbslq_u32(t157[0], t47[0], t156[0])]);
				}
				if any(&t158) {
					let t159 = cat_w(lo(x33), Z1);
					let t160 = i4b76c1719a32b096(l, lid0, t158, x0, x4, t159, &mut x31);
					t156 = R([vbslq_u32(t158[0], t160[0], t156[0])]);
				}
				x29 = R([vbslq_u32(t136[0], t156[0], x29[0])]);
				let t161: R<1> = R([vceqq_u32(x33[0], t3[0])]);
				let t162: R<1> = R([vandq_u32(t136[0], t161[0])]);
				{
					x31 = R(core::array::from_fn(|r| vbslq_u32(t162[0], t133[r], x31[r])));
				}
			}
			let t163: R<1> = R([vceqq_u32(x29[0], t33[0])]);
			let t164: R<1> = R([vandq_u32(t116[0], t163[0])]);
			if any(&t164) {
				let t165: R<1>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
					let t169 = core::mem::transmute::<R<2>, [u32; 16]>(x31);
					let mut t170 = [0u32; 8];
					let mut t171 = t166;
					while t171 != 0 {
						let j = t171.trailing_zeros() as usize;
						t171 &= t171 - 1;
						let t172 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t167[j], t168[j], ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
						t170[j] = t172;
					}
					t165 = core::mem::transmute::<[u32; 8], R<1>>(t170);
				} else {
					t165 = i942dc814623c258a(l, lid0, t164, x1, x2, x27, x31);
				}
				x34 = t165;
				let t173: R<1> = R([vcneq_u32(x34[0], t3[0])]);
				let t174: R<1> = R([vandq_u32(t164[0], t173[0])]);
				if any(&t174) {
					x29 = R([vbslq_u32(t174[0], t86[0], x29[0])]);
					let t175: R<1> = R([vaddq_u32(x34[0], t33[0])]);
					let t176: R<1> = R([vmulq_u32(t75[0], t175[0])]);
					let t177: R<1> = R([vaddq_u32(x2[0], t176[0])]);
					let t178 = ix_on(t174, t177);
					let t179 = ld_u32(x1 as *const u8, t178, 1);
					x30 = R([vbslq_u32(t174[0], t179[0], x30[0])]);
				}
				let t180: R<1> = R([vbicq_u32(t164[0], t173[0])]);
				if any(&t180) {
					let t181 = splat(x26);
					let t182: R<1> = R([vceqq_u32(t181[0], x20[0])]);
					let t183: R<1> = R([vandq_u32(t180[0], t182[0])]);
					if any(&t183) {
						x24 = R([vbslq_u32(t183[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0], x24[0])]);
						let t184: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0], t33[0])]);
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t183[0], t184[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
						let t185: R<1>;
						let t186 = bits(&t183);
						if t186.count_ones() <= 2 {
							let t187 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
							let mut t188 = [0u32; 8];
							let mut t189 = t186;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t187[j], 253u32, 0u32);
								t188[j] = t190;
							}
							t185 = core::mem::transmute::<[u32; 8], R<1>>(t188);
						} else {
							let t191 = splat(253u32);
							t185 = i935f4daf2796e405(l, lid0, t183, x24, t191, t47);
						}
						x30 = R([vbslq_u32(t183[0], t185[0], x30[0])]);
					}
					let t192: R<1> = R([vbicq_u32(t180[0], t182[0])]);
					{
						let t193 = splat(11u32);
						res = R([vbslq_u32(t192[0], t193[0], res[0])]);
						live = R([vbicq_u32(live[0], t192[0])]);
					}
				}
			}
			let t194: R<1> = R([vbicq_u32(t116[0], t163[0])]);
			if any(&t194) {
				let t195: R<1> = R([vceqq_u32(x29[0], t106[0])]);
				let t196: R<1> = R([vandq_u32(t194[0], t195[0])]);
				if any(&t196) {
					let t197 = splat(x26);
					let t198: R<1> = R([vcneq_u32(t197[0], x20[0])]);
					let t199: R<1> = R([vandq_u32(t196[0], t198[0])]);
					{
						let t200 = splat(11u32);
						res = R([vbslq_u32(t199[0], t200[0], res[0])]);
						live = R([vbicq_u32(live[0], t199[0])]);
					}
				}
				let t201: R<1> = R([vbicq_u32(t194[0], t195[0])]);
				if any(&t201) {
					let t202: R<1> = R([vceqq_u32(x29[0], t47[0])]);
					let t203: R<1> = R([vandq_u32(t201[0], t202[0])]);
					{
						res = R([vbslq_u32(t203[0], t119[0], res[0])]);
						live = R([vbicq_u32(live[0], t203[0])]);
					}
				}
			}
			let t204: R<1> = R([vandq_u32(t116[0], live[0])]);
			if any(&t204) {
				let t205: R<1> = R([vceqq_u32(x29[0], t86[0])]);
				let t206: R<1> = R([vceqq_u32(x29[0], t75[0])]);
				let t207: R<1> = R([vorrq_u32(t205[0], t206[0])]);
				let t208: R<1> = R([vceqq_u32(x29[0], t2[0])]);
				let t209: R<1> = R([vorrq_u32(t207[0], t208[0])]);
				let t210: R<1> = R([vceqq_u32(x29[0], t111[0])]);
				let t211: R<1> = R([vorrq_u32(t209[0], t210[0])]);
				let t212: R<1> = R([vandq_u32(t204[0], t211[0])]);
				{
					let t213 = splat(1u32.wrapping_shl(x26 as u32));
					let t214: R<1> = R([vorrq_u32(x25[0], t213[0])]);
					x25 = R([vbslq_u32(t212[0], t214[0], x25[0])]);
				}
				let t215: R<1> = R([vmulq_u32(t75[0], x27[0])]);
				let t216: R<1> = R([vaddq_u32(x2[0], t215[0])]);
				let t217 = words1(t216);
				stj_u32(t204, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218: R<1> = R([vaddq_u32(x27[0], t33[0])]);
				let t219: R<1> = R([vmulq_u32(t75[0], t218[0])]);
				let t220: R<1> = R([vaddq_u32(x2[0], t219[0])]);
				let t221 = words1(t220);
				stj_u32(t204, x30, |j| (x1 as *mut u8).add(t221[j] as usize * 1));
				let t222: R<1> = R([x31[0]]);
				let t223: R<1> = R([vaddq_u32(x27[0], t86[0])]);
				let t224: R<1> = R([vmulq_u32(t75[0], t223[0])]);
				let t225: R<1> = R([vaddq_u32(x2[0], t224[0])]);
				let t226 = words1(t225);
				stj_u32(t204, t222, |j| (x1 as *mut u8).add(t226[j] as usize * 1));
				let t227 = shr64(x31, 32u64 as u32);
				let t228: R<1> = R([t227[0]]);
				let t229: R<1> = R([vaddq_u32(x27[0], t91[0])]);
				let t230: R<1> = R([vmulq_u32(t75[0], t229[0])]);
				let t231: R<1> = R([vaddq_u32(x2[0], t230[0])]);
				let t232 = words1(t231);
				stj_u32(t204, t228, |j| (x1 as *mut u8).add(t232[j] as usize * 1));
			}
			let t233: R<1> = R([vandq_u32(t116[0], live[0])]);
			let t234 = x26;
			x26 = x26.wrapping_add(1u32);
			t116 = R([vandq_u32(t116[0], live[0])]);
		}
		if any(&live) {
			let t235: R<1> = R([vaddq_u32(x3[0], t106[0])]);
			let t236: R<1> = R([vmulq_u32(t75[0], t235[0])]);
			let t237: R<1> = R([vaddq_u32(x2[0], t236[0])]);
			let t238 = words1(t237);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
			let t239: R<1> = R([vaddq_u32(x3[0], t111[0])]);
			let t240: R<1> = R([vmulq_u32(t75[0], t239[0])]);
			let t241: R<1> = R([vaddq_u32(x2[0], t240[0])]);
			let t242 = words1(t241);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
			let t243 = splat(8u32);
			let t244: R<1> = R([vaddq_u32(x3[0], t243[0])]);
			let t245: R<1> = R([vaddq_u32(x20[0], t33[0])]);
			let t246: R<1> = R([vmulq_u32(t75[0], t245[0])]);
			let t247: R<1> = R([vaddq_u32(t244[0], t246[0])]);
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t247[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
			res = R([vbslq_u32(live[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_xknown`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba64bcb0fbfef3e6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ifc74e0efb45e3bd0(l, lid0, live, x1, x2);
	x4 = (a0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
	if ((x4) == (1u32)) {
		let t0 = i2f40d1b7ade6a9fb(l, lid0, live, x0, x2);
		let t1 = splat(4294967295u32);
		res = R([vcneq_u32(t0[0], t1[0])]);
		return res;
	}
	let mut t2: bool = x4 == 2u32;
	if t2 {
		t2 = ((a0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == a1;
	}
	if t2 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = id042711a209e12bd(l, lid0, live, a0, x3);
	res = splat(if t3 { u32::MAX } else { 0 });
	return res;
}

/// `side_a`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba981afb3b278e7a(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}


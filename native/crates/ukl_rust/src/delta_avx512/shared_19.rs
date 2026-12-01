//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_docs_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie55d67374e825252(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4e4e09772ec9ec45(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4e4e09772ec9ec45(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5836b0f444c7309(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = i1577789e8f86daa7(l, lid0, live, x3b, x3i, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1: R<1> = R([vcneq_u32(x6[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = i9ac2535081f3d6b0(l, lid0, t0, x0, x6);
		let t3 = i202b0e13923014f7(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		let t6: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_lang_name`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie607bbebe758a2a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 24]; 16] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z1;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1: R<1> = R([vcgtq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], t6[0])]);
		let t9 = splat(x4);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = R([vbslq_u32(t3[0], t12[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], t0[0], t2[0])]);
	}
	let t13 = splat(x5);
	x6_8 = R([vaddq_u32(t13[0], t2[0])]);
	let t14 = splat(4u32);
	let t15: R<1> = R([vmulq_u32(t14[0], x1[0])]);
	let t16 = splat(x4);
	let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = R([vaddq_u32(t20[0], t19[0])]);
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 16];
	let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x6_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x6_12);
	for j in 0..16 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..16 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie645b4b6c0345c91(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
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
					let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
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
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 24);
			let t24: R<1> = R([vcltq_u32(x4[0], t23[0])]);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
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
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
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
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47: R<1>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
			let mut t52 = [0u32; 16];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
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
		let t59 = ld_u64(x0b as *const u8, t58, 24);
		let t60: R<1>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t65 = [0u32; 16];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = core::mem::transmute::<[u32; 16], R<1>>(t65);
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
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 24);
			let t80: R<1> = R([vcltq_u32(t77[0], t79[0])]);
			let t81: R<1> = R([vandq_u32(t75[0], t80[0])]);
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 24);
			let t84: R<1> = R([x5[0]]);
			let t85 = t83 + cat_w(t84, Z1);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([vandq_u32(t81[0], t88[0])]);
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 24);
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
				let t101 = ld_u64(x0b as *const u8, t100, 24);
				let t102 = splat(2u32);
				let t103: R<1> = R([vaddq_u32(x5[0], t102[0])]);
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 24);
				let t106: R<1>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<2>, [u32; 32]>(t101);
					let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
					let t110 = core::mem::transmute::<R<1>, [u32; 16]>(t105);
					let mut t111 = [0u32; 16];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t108[16 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = core::mem::transmute::<[u32; 16], R<1>>(t111);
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
					let t119 = ld_u64(x0b as *const u8, t118, 24);
					let t120: R<1> = R([vaddq_u32(x5[0], t102[0])]);
					let t121: R<1>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<2>, [u32; 32]>(t119);
						let t124 = core::mem::transmute::<R<1>, [u32; 16]>(t120);
						let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t126 = [0u32; 16];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t123[16 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = core::mem::transmute::<[u32; 16], R<1>>(t126);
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
					let t142 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t143 = [0u32; 16];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = core::mem::transmute::<[u32; 16], R<1>>(t143);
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

/// `text_it`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie66b65b1283b46b7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 40] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut x1_16: u32 = 0;
	let mut x1_20: u32 = 0;
	let mut x1_24: u32 = 0;
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x1_0 = (x0 as *const u32).read_unaligned();
	x1_4 = (x0.wrapping_add(4) as *const u32).read_unaligned();
	x1_8 = (x0.wrapping_add(8) as *const u32).read_unaligned();
	x1_12 = (x0.wrapping_add(12) as *const u32).read_unaligned();
	x1_16 = (x0.wrapping_add(16) as *const u32).read_unaligned();
	x1_20 = (x0.wrapping_add(20) as *const u32).read_unaligned();
	x1_24 = a0;
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t0 = [0u8; 40];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x1_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36);
	res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6d18cbf1fdf66ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i59910934b130bc4e(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], t0[0])]);
	let t3 = splat(336u32);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6f843f63a090f81(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x2.wrapping_add(16usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t0 = (t1.wrapping_add(360usize) as *const u64).read_unaligned() < 2u64;
	}
	if t0 {
		res = 0u32;
		return res;
	}
	let t2 = i770c2eec7078d30e(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i44d0312f3f0ca9ca(l, lid0, live, t3, (t2.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = if9cb0dc09e4ef856(l, lid0, live, t4.as_ptr());
	let t6: u32;
	if t5 {
		t6 = 0u32;
	} else {
		let t7 = i31094903b6b44f74(l, lid0, live, t4.as_ptr());
		let t8: u32 = ((t4.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t9 = i3587e9efd9ca59e9(l, lid0, live, t8, t7);
		let t10 = i7c59c0dbdd9200f0(l, lid0, live, t2.as_ptr());
		let t11 = ibb398414e703c345(l, lid0, live, t4.as_ptr());
		t6 = i3587e9efd9ca59e9(l, lid0, live, t9, (t10.as_ptr() as *const u32).read_unaligned().wrapping_mul(t11));
	}
	res = t6;
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie70256970ca01312(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if5c15a5f41bac35a(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7045dc41e6e605c(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i0811a12302195364(l, lid0, splat(u32::MAX), x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	ia24cedc4624d8b5a(l, lid0, splat(u32::MAX), x0);
	x3 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie713fe6cb41d6eb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie753be31fd6aa15a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = i19b9ecba5ac7d49b(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x2[0], t0[0])]);
	let t2 = splat(24u32);
	let t3: R<1> = R([vaddq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0 as *const u8, t4, 1);
	let t6 = splat(8u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t1[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		t9 = R([vbslq_u32(t10[0], x2[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t0[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `phase_ranges`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie768023e0a86af06(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z1;
	x4 = t0;
	x5 = iota(x3);
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= (x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x4);
				t8[j] = x4_j as u32;
				x4 = regs1(t8);
				let mut t9 = words1(x5);
				t9[j] = x5_j as u32;
				x5 = regs1(t9);
				let mut t10 = words1(x6);
				t10[j] = x6_j as u32;
				x6 = regs1(t10);
			}
			break;
		}
		let t11 = ix_on(t1, x4);
		let t12 = x2.wrapping_add(12usize) as *const u32;
		let mut t13 = Z1;
		let t14 = words1(t11);
		t13 = ldj_u32(|j| t12.add(t14[j] as usize) as *const u8);
		let t15: R<1> = R([vcgeq_u32(x5[0], t13[0])]);
		t1 = R([vandq_u32(t1[0], t15[0])]);
		if !any(&t1) { break; }
		let t16 = ix_on(t1, x4);
		let t17 = x2.wrapping_add(12usize) as *const u32;
		let mut t18 = Z1;
		let t19 = words1(t16);
		t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
		let t20 = ix_on(t1, x4);
		let t21 = x2.wrapping_add(24usize) as *const u32;
		let mut t22 = Z1;
		let t23 = words1(t20);
		t22 = ldj_u32(|j| t21.add(t23[j] as usize) as *const u8);
		let t24: R<1> = R([vmulq_u32(t18[0], t22[0])]);
		let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		x6 = R([vbslq_u32(t1[0], t25[0], x6[0])]);
		let t26 = ix_on(t1, x4);
		let t27 = x2.wrapping_add(12usize) as *const u32;
		let mut t28 = Z1;
		let t29 = words1(t26);
		t28 = ldj_u32(|j| t27.add(t29[j] as usize) as *const u8);
		let t30: R<1> = R([vsubq_u32(x5[0], t28[0])]);
		x5 = R([vbslq_u32(t1[0], t30[0], x5[0])]);
		let t31 = x4;
		x4 = R([vsubq_u32(x4[0], t1[0])]);
	}
	let t32 = ix_on(live, x4);
	let t33 = x2.wrapping_add(24usize) as *const u32;
	let mut t34 = Z1;
	let t35 = words1(t32);
	t34 = ldj_u32(|j| t33.add(t35[j] as usize) as *const u8);
	let t36: R<1> = R([vmulq_u32(x5[0], t34[0])]);
	x6 = R([vaddq_u32(x6[0], t36[0])]);
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t37 = live;
	loop {
		let t38 = bits(&t37);
		if t38.count_ones() <= 2 {
			let mut t39 = t38;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut x4_j: u32 = t40[j];
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut x6_j: u32 = t41[j];
				let t42 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
				let mut x7_j: i64 = ((t42[16 + j] as u64) << 32 | t42[j] as u64) as i64;
				let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
				let mut x8_j: i64 = ((t43[16 + j] as u64) << 32 | t43[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
				let mut x10_j: i64 = ((t44[16 + j] as u64) << 32 | t44[j] as u64) as i64;
				let t45 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut x11_j: i64 = ((t45[16 + j] as u64) << 32 | t45[j] as u64) as i64;
				loop {
					if !(x9_j < (x2.wrapping_add(24usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
					x10_j = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t46: i64;
					if ((x10_j) < (x7_j)) {
						t46 = x10_j;
					} else {
						t46 = x7_j;
					}
					x7_j = t46;
					let t47: i64;
					if ((x11_j) > (x8_j)) {
						t47 = x11_j;
					} else {
						t47 = x8_j;
					}
					x8_j = t47;
					let t48 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t49 = words2(x7);
				t49[j] = x7_j as u32;
				t49[16 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs2(t49);
				let mut t50 = words2(x8);
				t50[j] = x8_j as u32;
				t50[16 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs2(t50);
				let mut t51 = words2(x10);
				t51[j] = x10_j as u32;
				t51[16 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs2(t51);
				let mut t52 = words2(x11);
				t52[j] = x11_j as u32;
				t52[16 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs2(t52);
			}
			break;
		}
		let t53 = ix_on(t37, x4);
		let t54 = x2.wrapping_add(24usize) as *const u32;
		let mut t55 = Z1;
		let t56 = words1(t53);
		t55 = ldj_u32(|j| t54.add(t56[j] as usize) as *const u8);
		let t57 = splat(x9);
		let t58: R<1> = R([vcltq_u32(t57[0], t55[0])]);
		t37 = R([vandq_u32(t37[0], t58[0])]);
		if !any(&t37) { break; }
		let t59 = splat(x9);
		let t60: R<1> = R([vaddq_u32(x6[0], t59[0])]);
		let t61 = splat(16u32);
		let t62: R<1> = R([vmulq_u32(t61[0], t60[0])]);
		let t63 = splat(a1);
		let t64: R<1> = R([vaddq_u32(t63[0], t62[0])]);
		let t65 = ix_on(t37, t64);
		x10 = ld_u64(a0 as *const u8, t65, 1);
		let t66 = splat(x9);
		let t67: R<1> = R([vaddq_u32(x6[0], t66[0])]);
		let t68: R<1> = R([vmulq_u32(t61[0], t67[0])]);
		let t69: R<1> = R([vaddq_u32(t63[0], t68[0])]);
		let t70 = splat(8u32);
		let t71: R<1> = R([vaddq_u32(t69[0], t70[0])]);
		let t72 = ix_on(t37, t71);
		x11 = ld_u64(a0 as *const u8, t72, 1);
		let t73 = lt64s(x10, x7);
		let mut t74 = Z2;
		let t75: R<1> = R([vandq_u32(t37[0], t73[0])]);
		let t76: R<1> = R([vbicq_u32(t37[0], t73[0])]);
		{
			t74 = R(core::array::from_fn(|r| vbslq_u32(t75[0], x10[r], t74[r])));
		}
		{
			t74 = R(core::array::from_fn(|r| vbslq_u32(t76[0], x7[r], t74[r])));
		}
		x7 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t74[r], x7[r])));
		let t77 = lt64s(x8, x11);
		let mut t78 = Z2;
		let t79: R<1> = R([vandq_u32(t37[0], t77[0])]);
		let t80: R<1> = R([vbicq_u32(t37[0], t77[0])]);
		{
			t78 = R(core::array::from_fn(|r| vbslq_u32(t79[0], x11[r], t78[r])));
		}
		{
			t78 = R(core::array::from_fn(|r| vbslq_u32(t80[0], x8[r], t78[r])));
		}
		x8 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t78[r], x8[r])));
		let t81: R<1> = R([vandq_u32(t37[0], live[0])]);
		let t82 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t83 = ix_on(live, x4);
	let t84 = x2 as *const u32;
	let mut t85 = Z1;
	let t86 = words1(t83);
	t85 = ldj_u32(|j| t84.add(t86[j] as usize) as *const u8);
	let t87 = splat(120u32);
	let t88: R<1> = R([vaddq_u32(t85[0], t87[0])]);
	x12 = ife8caae31023a113(l, lid0, live, x0, t88, 8u32);
	let t89 = splat(16u32);
	let t90: R<1> = R([vmulq_u32(t89[0], x5[0])]);
	let t91: R<1> = R([vaddq_u32(x12[0], t90[0])]);
	let t92 = words1(t91);
	stj_u64(live, x7, |j| (x0 as *mut u8).add(t92[j] as usize * 1));
	let t93: R<1> = R([vmulq_u32(t89[0], x5[0])]);
	let t94: R<1> = R([vaddq_u32(x12[0], t93[0])]);
	let t95 = splat(8u32);
	let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
	let t97 = words1(t96);
	stj_u64(live, x8, |j| (x0 as *mut u8).add(t97[j] as usize * 1));
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7b0a19cc4546f6b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibec2856a1e328437(l, lid0, live, x0, x1, 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `text_hex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie82998d9b2da8f8a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x1 < x2;
	if t0 {
		t0 = ((x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as i32) == 43i32;
	}
	if t0 {
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	if ((x1) == (x2)) {
		res = 4294967295u32;
		return res;
	}
	x3 = 0u64;
	't2: loop {
		if !(x1 < x2) { break; }
		x4 = (x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t3: u32;
		if (((x4).wrapping_sub(48u32)) < (10u32)) {
			t3 = x4.wrapping_sub(48u32);
		} else {
			let t4: u32;
			if (((((x4) | (32u32))).wrapping_sub(97u32)) < (6u32)) {
				t4 = (x4 | 32u32).wrapping_sub(97u32).wrapping_add(10u32);
			} else {
				t4 = 16u32;
			}
			t3 = t4;
		}
		x5 = t3;
		if ((x5) == (16u32)) {
			res = 4294967295u32;
			return res;
		}
		x3 = x3.wrapping_mul(16u64).wrapping_add(x5 as u64);
		if ((x3) > (4294967295u64)) {
			res = 4294967295u32;
			return res;
		}
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	res = x3 as u32;
	return res;
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8a881b8ff706423(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i44f9aaa37e5201d4(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `cache_open_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8b9bdb68e9147d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `runs_set`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8cfb02f572f0a47(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) {
	let mut x4: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		(x0.wrapping_add(x4.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *mut i64).write_unaligned(x3);
	} else {
		(x0.wrapping_add(x4.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x3 as i32);
	}
}

/// `merge_places_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8eaf909ffc53ddd(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x2.wrapping_add(16usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t0 = (t1.wrapping_add(360usize) as *const u64).read_unaligned() < 2u64;
	}
	if t0 {
		res = 0u32;
		return res;
	}
	let t2 = i770c2eec7078d30e(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i44d0312f3f0ca9ca(l, lid0, live, t3, (t2.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = if9cb0dc09e4ef856(l, lid0, live, t4.as_ptr());
	let t6: u32;
	if t5 {
		t6 = 0u32;
	} else {
		let t7 = i31094903b6b44f74(l, lid0, live, t4.as_ptr());
		let t8 = i7c59c0dbdd9200f0(l, lid0, live, t2.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t4.as_ptr());
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t7, (t8.as_ptr() as *const u32).read_unaligned().wrapping_mul(t9));
		let t11 = i7c59c0dbdd9200f0(l, lid0, live, t2.as_ptr());
		let t12 = if5998b2119306dbb(l, lid0, live, t2.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(196usize) as *const u32).read_unaligned().wrapping_add(1u32));
		t6 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
	}
	res = t6;
	return res;
}

/// `rows_init`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie91df85af503c493(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut R<1>, x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2: R<1> = R([vandq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t0].0[0], t1[0])]);
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
		let t5 = Z1;
		let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
		let t7 = words1(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10: R<1> = R([vceqq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t8].0[0], t9[0])]);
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
	ie9bd61efa50485c8(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `probe_key_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie91e58d4079f111c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		x5 = ic01a4979ed398529(l, lid0, t0, x1b, x1i, x2, t3);
		let t4 = iota(x0i);
		let t5 = ix_on(t0, t4);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 136);
		let t7 = ix_on(t0, t4);
		let t8 = ld_u32(x0b.wrapping_add(120u64 as usize) as *const u8, t7, 136);
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(t8);
			let mut t13 = [0u32; 32];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			let t17 = splat(x4);
			t9 = ida10d64194e4ab8c(l, lid0, t0, t6, t8, t17);
		}
		x6 = t9;
		let t18 = ne64(x5, x6);
		let t19: R<1> = R([vandq_u32(t0[0], t18[0])]);
		{
			let t20 = lt64s(x5, x6);
			let mut t21 = Z1;
			let t22: R<1> = R([vandq_u32(t19[0], t20[0])]);
			let t23: R<1> = R([vbicq_u32(t19[0], t20[0])]);
			{
				let t24 = splat((-1i32) as u32);
				t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
			}
			{
				let t25 = splat(1i32 as u32);
				t21 = R([vbslq_u32(t23[0], t25[0], t21[0])]);
			}
			res = R([vbslq_u32(t19[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t27 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t28 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie94bf0d23aeb4259(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(328u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	res = cat_w(lo(t3), Z1);
	return res;
}

/// `scan_marked`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie95a475b318d255a(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, mut x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if ((x3) < ((x2).wrapping_add(2u32))) {
		res = 1i32 != 0;
		return res;
	}
	x3 = x3.wrapping_sub(x2.wrapping_add(2u32));
	let t0 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, x3.checked_div(2u32).unwrap_or(0));
	x4 = (x1.wrapping_add(((t0 as u32).wrapping_add(4u32.wrapping_mul(x3.checked_rem(2u32).unwrap_or(0))) as u64) as usize) as *const u32).read_unaligned();
	let t1: i32;
	if (((x3).checked_rem(2u32).unwrap_or(0)) == (1u32)) {
		t1 = (x4 == 4294967295u32) as i32;
	} else {
		let mut t2: bool = x4 == 4294967295u32;
		if !t2 {
			t2 = x4 == 4294967294u32;
		}
		t1 = t2 as i32;
	}
	res = t1 != 0;
	return res;
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9aa264a917e5573(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>) {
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
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t12[16 + j] as u64) << 32 | t12[j] as u64, (t13[16 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			i7fb008987893e92e(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `consolidate_segments_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9b131d725908e4b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i770c2eec7078d30e(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i121ff4c0830c9081(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x10);
	}
}

/// `span_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9bd61efa50485c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>, x4: u32) {
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	x5 = cat_w(lo(t1), Z1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat(0i32 as u32);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t8, Z1) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[1]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		for j in 0..16 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<1> = R([vld1q_u32(t13xl.as_ptr().add(0))]);
		let t15: R<1> = R([vld1q_u32(t13xh.as_ptr().add(0))]);
		let t16 = cat_w(t14, t15);
		let t17: R<1> = R([t16[0]]);
		t4 = R([vbslq_u32(t6[0], t17[0], t4[0])]);
	}
	let t18 = words1(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20: R<1> = R([vaddq_u32(x1[0], t19[0])]);
	let t21 = words1(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `l9_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9fefdaa31291212(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = (x0 as *const u32).read_unaligned();
	} else {
		let t1: u32;
		if ((x1) == (1u32)) {
			t1 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
		} else {
			let t2: u32;
			if ((x1) == (2u32)) {
				t2 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
			} else {
				let t3: u32;
				if ((x1) == (3u32)) {
					t3 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
				} else {
					let t4: u32;
					if ((x1) == (4u32)) {
						t4 = (x0.wrapping_add(64usize) as *const u32).read_unaligned();
					} else {
						t4 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
					}
					t3 = t4;
				}
				t2 = t3;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea07281bbdc2c071(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i15de683cc84de852(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i9ac2535081f3d6b0(l, lid0, live, t1, t0);
	res = if7c5b6ccb6735adb(l, lid0, live, t2.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `sk_clear`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `sk_vput`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1ff49f07fdfdc2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, mut x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<1> = R([t2[0]]);
		let t4: R<1> = R([vandq_u32(t3[0], vdupq_n_u32(255))]);
		let t5 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t6 = words1(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = shr64(x2, 7u64 as u32);
		x2 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t8[r], x2[r])));
	}
	let t9: R<1> = R([x2[0]]);
	let t10: R<1> = R([vandq_u32(t9[0], vdupq_n_u32(255))]);
	let t11 = splat(1u32);
	let t12: R<1> = R([vaddq_u32(x1[0], t11[0])]);
	let t13 = x1;
	x1 = t12;
	let t14 = words1(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `ord_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea833c3bf6a27219(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [u8; 128] {
	let mut x5 = [0u8; 128];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 128] = [0u8; 128];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	x4 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t0 = i401d7a93a3995089(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 64); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x3_8);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t1: u32;
		if ((x6) < (x3_8)) {
			t1 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t1 = 0u32;
		}
		((x5.as_mut_ptr() as *const u8).wrapping_add(64usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	((x5.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x3_12);
	let t3 = i62312bc9f1c3a77f(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut bool).write_unaligned(t3 != 4294967295u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub(((x5.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const u32).read_unaligned()));
	((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	((x5.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(384u32.wrapping_add((x4.wrapping_add(352usize) as *const u64).read_unaligned() as u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(32u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)));
	((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned())));
	((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned().wrapping_add(16u32));
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 128]).read_unaligned();
	return res;
}

/// `semi_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaaca60a344f0f07(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<1>, x4: &mut R<1>) -> R<1> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z1; 4];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iba981afb3b278e7a(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i4ecaf2ebb6448d25(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat(x5_0);
	x8 = id7815ba89715c143(l, lid0, live, arg0, t2, x3);
	let t3 = splat(x5_4);
	x9 = id7815ba89715c143(l, lid0, live, arg0, t3, x3);
	let t4: R<1> = R([vmvnq_u32(x9[0])]);
	let t5: R<1> = R([vandq_u32(x8[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t6[0], t7[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
		let mut t8 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t9 = splat(x5_0);
			let t10 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t11 = idb9fac867a814b20(l, lid0, t6, arg0, t9, x3, t10);
			let t12 = icb8a3304d48e45c8(l, lid0, t6, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t11);
			let t13: R<1> = R([vshrq_n_u32::<31>(t12[0])]);
			let t14 = splat((x7 as i32) as u32);
			t8 = R([vcneq_u32(t13[0], t14[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t6[0], t8[0])]);
		let t17: R<1> = R([vbicq_u32(t6[0], t8[0])]);
		{
			let t18 = splat((-1i32) as u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		res = R([vbslq_u32(t6[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t20: R<1> = R([vmvnq_u32(x8[0])]);
		let t21: R<1> = R([vandq_u32(x9[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t22[0], t23[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t24 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t25 = splat(x5_4);
				let t26 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t27 = idb9fac867a814b20(l, lid0, t22, arg0, t25, x3, t26);
				let t28 = icb8a3304d48e45c8(l, lid0, t22, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t27);
				let t29: R<1> = R([vshrq_n_u32::<31>(t28[0])]);
				let t30 = splat((x7 as i32) as u32);
				t24 = R([vcneq_u32(t29[0], t30[0])]);
			}
			let mut t31 = Z1;
			let t32: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t33: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				let t34 = splat(1i32 as u32);
				t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
			}
			{
				let t35 = splat(0i32 as u32);
				t31 = R([vbslq_u32(t33[0], t35[0], t31[0])]);
			}
			res = R([vbslq_u32(t22[0], t31[0], res[0])]);
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		if any(&live) {
			let t36: R<1> = R([vmvnq_u32(x8[0])]);
			let t37 = splat(if !x2 { u32::MAX } else { 0 });
			let t38: R<1> = R([vorrq_u32(t36[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
			{
				let t40 = splat(0i32 as u32);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			if any(&live) {
				let t41 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t41[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				let t42 = splat(x5_4);
				let t43 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = idb9fac867a814b20(l, lid0, live, arg0, t42, x3, t43);
				x11 = icb8a3304d48e45c8(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = icb8a3304d48e45c8(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t44: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
				let t45: R<1> = R([vshrq_n_u32::<31>(x11[0])]);
				let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
				{
					let t48 = splat(0i32 as u32);
					res = R([vbslq_u32(t47[0], t48[0], res[0])]);
					live = R([vbicq_u32(live[0], t47[0])]);
				}
				if any(&live) {
					let t49: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
					let t50 = splat((x7 as i32) as u32);
					let t51: R<1> = R([vcneq_u32(t49[0], t50[0])]);
					let mut t52 = Z1;
					let t53: R<1> = R([vandq_u32(live[0], t51[0])]);
					let t54: R<1> = R([vbicq_u32(live[0], t51[0])]);
					{
						let t55 = splat(1i32 as u32);
						t52 = R([vbslq_u32(t53[0], t55[0], t52[0])]);
					}
					{
						let t56 = splat((-1i32) as u32);
						t52 = R([vbslq_u32(t54[0], t56[0], t52[0])]);
					}
					res = R([vbslq_u32(live[0], t52[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `anti_rows_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieabcdca3551f4959(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i9aca9e86a27df0bb(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i166f9d11f642cd44(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `sha_block`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieac529df256aa0ed(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<1>; 64] = [Z1; 64];
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z1; 18];
	let mut live = k;
	if !any(&live) { return; }
	if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
	((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1116352408u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(1899447441u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(3049323471u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3921009573u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(961987163u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(1508970993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2453635748u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2870763221u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(3624381080u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u32).write_unaligned(310598401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u32).write_unaligned(607225278u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(44) as *mut u32).write_unaligned(1426881987u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u32).write_unaligned(1925078388u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(52) as *mut u32).write_unaligned(2162078206u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u32).write_unaligned(2614888103u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(60) as *mut u32).write_unaligned(3248222580u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u32).write_unaligned(3835390401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(68) as *mut u32).write_unaligned(4022224774u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u32).write_unaligned(264347078u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(76) as *mut u32).write_unaligned(604807628u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(80) as *mut u32).write_unaligned(770255983u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(84) as *mut u32).write_unaligned(1249150122u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(88) as *mut u32).write_unaligned(1555081692u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92) as *mut u32).write_unaligned(1996064986u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(96) as *mut u32).write_unaligned(2554220882u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(100) as *mut u32).write_unaligned(2821834349u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(104) as *mut u32).write_unaligned(2952996808u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108) as *mut u32).write_unaligned(3210313671u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(112) as *mut u32).write_unaligned(3336571891u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(116) as *mut u32).write_unaligned(3584528711u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120) as *mut u32).write_unaligned(113926993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(124) as *mut u32).write_unaligned(338241895u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u32).write_unaligned(666307205u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u32).write_unaligned(773529912u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136) as *mut u32).write_unaligned(1294757372u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(140) as *mut u32).write_unaligned(1396182291u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u32).write_unaligned(1695183700u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u32).write_unaligned(1986661051u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(152) as *mut u32).write_unaligned(2177026350u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(156) as *mut u32).write_unaligned(2456956037u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(160) as *mut u32).write_unaligned(2730485921u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(164) as *mut u32).write_unaligned(2820302411u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(168) as *mut u32).write_unaligned(3259730800u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(172) as *mut u32).write_unaligned(3345764771u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(176) as *mut u32).write_unaligned(3516065817u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(180) as *mut u32).write_unaligned(3600352804u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(184) as *mut u32).write_unaligned(4094571909u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(188) as *mut u32).write_unaligned(275423344u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(192) as *mut u32).write_unaligned(430227734u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(196) as *mut u32).write_unaligned(506948616u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(200) as *mut u32).write_unaligned(659060556u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(204) as *mut u32).write_unaligned(883997877u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(208) as *mut u32).write_unaligned(958139571u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(212) as *mut u32).write_unaligned(1322822218u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(216) as *mut u32).write_unaligned(1537002063u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(220) as *mut u32).write_unaligned(1747873779u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(224) as *mut u32).write_unaligned(1955562222u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(228) as *mut u32).write_unaligned(2024104815u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(232) as *mut u32).write_unaligned(2227730452u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(236) as *mut u32).write_unaligned(2361852424u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(240) as *mut u32).write_unaligned(2428436474u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(244) as *mut u32).write_unaligned(2756734187u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(248) as *mut u32).write_unaligned(3204031479u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(252) as *mut u32).write_unaligned(3329325298u32);
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		let t0 = Z1;
		x8 = t0;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			let t1 = splat(x10);
			let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			{
				let t4 = splat(x10);
				let t5: R<1> = R([vaddq_u32(x2[0], t4[0])]);
				let t6: R<1> = R([t5[0]]);
				let t7 = x1 + cat_w(t6, Z1);
				let t8 = lda_u8(t7, t3);
				x11 = R([vbslq_u32(t3[0], t8[0], x11[0])]);
			}
			let t9: R<1> = R([vbicq_u32(live[0], t2[0])]);
			{
				let t10 = splat(x10);
				let t11: R<1> = R([vceqq_u32(t10[0], x3[0])]);
				let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
				{
					let t13 = splat(128u32);
					x11 = R([vbslq_u32(t12[0], t13[0], x11[0])]);
				}
				let t14: R<1> = R([vbicq_u32(t9[0], t11[0])]);
				{
					x11 = R([vbslq_u32(t14[0], t0[0], x11[0])]);
				}
			}
			let t15: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32((8u32 & 31) as i32))]);
			x8 = R([vorrq_u32(t15[0], x11[0])]);
			let t16 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t17 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t17] = R([vbslq_u32(live[0], x8[0], x6[t17][0])]);
		let t18 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t19 = splat(9u32);
	let t20: R<1> = R([vaddq_u32(x3[0], t19[0])]);
	let t21 = splat(63u32);
	let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
	x12 = R([vshlq_u32(t22[0], vdupq_n_s32(-6))]);
	let t23 = splat(x4.wrapping_add(1u32));
	let t24: R<1> = R([vceqq_u32(t23[0], x12[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	{
		let t26: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((29u32 & 31) as i32)))]);
		let t27 = 14u64.wrapping_mul(4u64) as usize / 4;
		x6[t27] = R([vbslq_u32(t25[0], t26[0], x6[t27][0])]);
		let t28: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((3u32 & 31) as i32))]);
		let t29 = 15u64.wrapping_mul(4u64) as usize / 4;
		x6[t29] = R([vbslq_u32(t25[0], t28[0], x6[t29][0])]);
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t30 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t31 = i3e781e8730a8d263(l, lid0, live, x6[t30], 7u32);
		let t32 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t33 = i3e781e8730a8d263(l, lid0, live, x6[t32], 18u32);
		let t34: R<1> = R([veorq_u32(t31[0], t33[0])]);
		let t35 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t36: R<1> = R([vshlq_u32(x6[t35][0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
		x14 = R([veorq_u32(t34[0], t36[0])]);
		let t37 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t38 = i3e781e8730a8d263(l, lid0, live, x6[t37], 17u32);
		let t39 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t40 = i3e781e8730a8d263(l, lid0, live, x6[t39], 19u32);
		let t41: R<1> = R([veorq_u32(t38[0], t40[0])]);
		let t42 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t43: R<1> = R([vshlq_u32(x6[t42][0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
		x15 = R([veorq_u32(t41[0], t43[0])]);
		let t44 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t45: R<1> = R([vaddq_u32(x6[t44][0], x14[0])]);
		let t46 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t47: R<1> = R([vaddq_u32(t45[0], x6[t46][0])]);
		let t48: R<1> = R([vaddq_u32(t47[0], x15[0])]);
		let t49 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t49] = R([vbslq_u32(live[0], t48[0], x6[t49][0])]);
		let t50 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	let t51 = iota(x0i);
	let t52 = ix_on(live, t51);
	x16 = ld_u32(x0b.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t52, 32);
	let t53 = ix_on(live, t51);
	x17 = ld_u32(x0b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t53, 32);
	let t54 = ix_on(live, t51);
	x18 = ld_u32(x0b.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t54, 32);
	let t55 = ix_on(live, t51);
	x19 = ld_u32(x0b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u8, t55, 32);
	let t56 = ix_on(live, t51);
	x20 = ld_u32(x0b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u8, t56, 32);
	let t57 = ix_on(live, t51);
	x21 = ld_u32(x0b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u8, t57, 32);
	let t58 = ix_on(live, t51);
	x22 = ld_u32(x0b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u8, t58, 32);
	let t59 = ix_on(live, t51);
	x23 = ld_u32(x0b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u8, t59, 32);
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t60 = i3e781e8730a8d263(l, lid0, live, x20, 6u32);
		let t61 = i3e781e8730a8d263(l, lid0, live, x20, 11u32);
		let t62: R<1> = R([veorq_u32(t60[0], t61[0])]);
		let t63 = i3e781e8730a8d263(l, lid0, live, x20, 25u32);
		x25 = R([veorq_u32(t62[0], t63[0])]);
		let t64: R<1> = R([vandq_u32(x20[0], x21[0])]);
		let t65: R<1> = R([vmvnq_u32(x20[0])]);
		let t66: R<1> = R([vandq_u32(t65[0], x22[0])]);
		x26 = R([veorq_u32(t64[0], t66[0])]);
		let t67: R<1> = R([vaddq_u32(x23[0], x25[0])]);
		let t68: R<1> = R([vaddq_u32(t67[0], x26[0])]);
		let t69 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t70: R<1> = R([vaddq_u32(t68[0], t69[0])]);
		let t71 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = R([vaddq_u32(t70[0], x6[t71][0])]);
		let t72 = i3e781e8730a8d263(l, lid0, live, x16, 2u32);
		let t73 = i3e781e8730a8d263(l, lid0, live, x16, 13u32);
		let t74: R<1> = R([veorq_u32(t72[0], t73[0])]);
		let t75 = i3e781e8730a8d263(l, lid0, live, x16, 22u32);
		x28 = R([veorq_u32(t74[0], t75[0])]);
		let t76: R<1> = R([vandq_u32(x16[0], x17[0])]);
		let t77: R<1> = R([vandq_u32(x16[0], x18[0])]);
		let t78: R<1> = R([veorq_u32(t76[0], t77[0])]);
		let t79: R<1> = R([vandq_u32(x17[0], x18[0])]);
		x29 = R([veorq_u32(t78[0], t79[0])]);
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = R([vaddq_u32(x19[0], x27[0])]);
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t80: R<1> = R([vaddq_u32(x27[0], x28[0])]);
		x16 = R([vaddq_u32(t80[0], x29[0])]);
		let t81 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t82 = ix_on(live, t51);
	let t83 = ld_u32(x0b.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t82, 32);
	let t84: R<1> = R([vaddq_u32(t83[0], x16[0])]);
	let t85 = words1(t51);
	stj_u32(live, t84, |j| (x0b.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t85[j] as usize * 32));
	let t86 = ix_on(live, t51);
	let t87 = ld_u32(x0b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t86, 32);
	let t88: R<1> = R([vaddq_u32(t87[0], x17[0])]);
	let t89 = words1(t51);
	stj_u32(live, t88, |j| (x0b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t89[j] as usize * 32));
	let t90 = ix_on(live, t51);
	let t91 = ld_u32(x0b.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t90, 32);
	let t92: R<1> = R([vaddq_u32(t91[0], x18[0])]);
	let t93 = words1(t51);
	stj_u32(live, t92, |j| (x0b.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t93[j] as usize * 32));
	let t94 = ix_on(live, t51);
	let t95 = ld_u32(x0b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u8, t94, 32);
	let t96: R<1> = R([vaddq_u32(t95[0], x19[0])]);
	let t97 = words1(t51);
	stj_u32(live, t96, |j| (x0b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 32));
	let t98 = ix_on(live, t51);
	let t99 = ld_u32(x0b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u8, t98, 32);
	let t100: R<1> = R([vaddq_u32(t99[0], x20[0])]);
	let t101 = words1(t51);
	stj_u32(live, t100, |j| (x0b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u8).add(t101[j] as usize * 32));
	let t102 = ix_on(live, t51);
	let t103 = ld_u32(x0b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u8, t102, 32);
	let t104: R<1> = R([vaddq_u32(t103[0], x21[0])]);
	let t105 = words1(t51);
	stj_u32(live, t104, |j| (x0b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u8).add(t105[j] as usize * 32));
	let t106 = ix_on(live, t51);
	let t107 = ld_u32(x0b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u8, t106, 32);
	let t108: R<1> = R([vaddq_u32(t107[0], x22[0])]);
	let t109 = words1(t51);
	stj_u32(live, t108, |j| (x0b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u8).add(t109[j] as usize * 32));
	let t110 = ix_on(live, t51);
	let t111 = ld_u32(x0b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u8, t110, 32);
	let t112: R<1> = R([vaddq_u32(t111[0], x23[0])]);
	let t113 = words1(t51);
	stj_u32(live, t112, |j| (x0b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u8).add(t113[j] as usize * 32));
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb1b7bd2b85dd855(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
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
					let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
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
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 32);
			let t24: R<1> = R([vcltq_u32(x4[0], t23[0])]);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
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
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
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
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
		let t47: R<1>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
			let mut t52 = [0u32; 16];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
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
		let t59 = ld_u64(x0b as *const u8, t58, 32);
		let t60: R<1>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t65 = [0u32; 16];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = core::mem::transmute::<[u32; 16], R<1>>(t65);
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
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 32);
			let t80: R<1> = R([vcltq_u32(t77[0], t79[0])]);
			let t81: R<1> = R([vandq_u32(t75[0], t80[0])]);
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 32);
			let t84: R<1> = R([x5[0]]);
			let t85 = t83 + cat_w(t84, Z1);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([vandq_u32(t81[0], t88[0])]);
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 32);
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
				let t101 = ld_u64(x0b as *const u8, t100, 32);
				let t102 = splat(2u32);
				let t103: R<1> = R([vaddq_u32(x5[0], t102[0])]);
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 32);
				let t106: R<1>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<2>, [u32; 32]>(t101);
					let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
					let t110 = core::mem::transmute::<R<1>, [u32; 16]>(t105);
					let mut t111 = [0u32; 16];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t108[16 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = core::mem::transmute::<[u32; 16], R<1>>(t111);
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
					let t119 = ld_u64(x0b as *const u8, t118, 32);
					let t120: R<1> = R([vaddq_u32(x5[0], t102[0])]);
					let t121: R<1>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<2>, [u32; 32]>(t119);
						let t124 = core::mem::transmute::<R<1>, [u32; 16]>(t120);
						let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t126 = [0u32; 16];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t123[16 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = core::mem::transmute::<[u32; 16], R<1>>(t126);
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
					let t142 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t143 = [0u32; 16];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = core::mem::transmute::<[u32; 16], R<1>>(t143);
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

/// `ix_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb8575eeb76f7424(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = x2 & (!63u32);
	let t0: u32;
	if (((x3).wrapping_add(64u32)) < (x1)) {
		t0 = x3.wrapping_add(64u32);
	} else {
		t0 = x1;
	}
	x4 = t0;
	x5 = x3;
	x6 = x3;
	loop {
		if !(x6 < x4) { break; }
		let mut t1: bool = x6 != x2;
		if t1 {
			t1 = i332ef09b66d5407e(l, lid0, splat(u32::MAX), x0, x6, x2);
		}
		let t2: u32;
		if t1 {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		x5 = x5.wrapping_add(t2);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `k0_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied24b0b9d516a7a7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i8617aed69e46bb67(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = ix_on(t8, t0);
		let t10 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t9, 200);
		let t11: R<2>;
		let t12 = bits(&t8);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 32];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i01c0be4ab55ad97d(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t11 = i2a12c2a15bb67c8c(l, lid0, t8, x0b, x0i, x2);
		}
		let t18 = bits(&t8);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t10);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t21 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 3u32, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64, ((t20[j] as usize).wrapping_mul(1) as u64) as i64, ((t21[16 + j] as u64) << 32 | t21[j] as u64) as i64, 0i64, 0i64, 0i64);
			}
		} else {
			let t23 = cat_w(lo(x2), Z1);
			let t24 = splat64(0i64 as u64);
			i0f063624a8c4b0a8(l, lid0, t8, x1b, x1i, 3u32, t10, t23, t11, 0i64, t24, t24);
		}
	}
	let t25: R<1> = R([vbicq_u32(live[0], t7[0])]);
	if any(&t25) {
		let t26 = splat(46u32);
		let t27: R<1> = R([vceqq_u32(x4[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t25[0], t27[0])]);
		if any(&t28) {
			let t29: R<1>;
			let t30 = bits(&t28);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t30;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i40f955b307b7a8d6(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t31[j]);
					t32[j] = t34;
				}
				t29 = core::mem::transmute::<[u32; 16], R<1>>(t32);
			} else {
				t29 = iaf6848a1e441dbbb(l, lid0, t28, x0b, x0i, x2);
			}
			let t35 = Z1;
			let t36: R<1> = R([vceqq_u32(t29[0], t35[0])]);
			let t37: R<1> = R([vandq_u32(t28[0], t36[0])]);
			if any(&t37) {
				let mut t38 = t37;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					res = R([vbslq_u32(t38[0], t35[0], res[0])]);
					live = R([vbicq_u32(live[0], t38[0])]);
					t38 = R([vandq_u32(t38[0], live[0])]);
					if any(&t38) {
						let t39 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t38 = R([vandq_u32(t38[0], t39[0])]);
					}
					if !any(&t38) { break; }
				}
			}
			let t40: R<1> = R([vandq_u32(t28[0], live[0])]);
			if any(&t40) {
				let t41 = ix_on(t40, t0);
				let t42 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t41, 200);
				let t43: R<1>;
				let t44 = bits(&t40);
				if t44.count_ones() <= 2 {
					let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t46 = [0u32; 16];
					let mut t47 = t44;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = i40f955b307b7a8d6(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t45[j]);
						t46[j] = t48;
					}
					t43 = core::mem::transmute::<[u32; 16], R<1>>(t46);
				} else {
					t43 = iaf6848a1e441dbbb(l, lid0, t40, x0b, x0i, x2);
				}
				let t49 = bits(&t40);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
					let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
					let mut t53 = t49;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 4u32, ((t50[16 + j] as u64) << 32 | t50[j] as u64) as i64, ((t51[j] as usize).wrapping_mul(1) as u64) as i64, ((t52[j] as usize).wrapping_mul(1) as u64) as i64, 0i64, 0i64, 0i64);
					}
				} else {
					let t54 = cat_w(lo(x2), Z1);
					let t55 = cat_w(lo(t43), Z1);
					let t56 = splat64(0i64 as u64);
					i0f063624a8c4b0a8(l, lid0, t40, x1b, x1i, 4u32, t42, t54, t55, 0i64, t56, t56);
				}
			}
		}
		let t57: R<1> = R([vbicq_u32(t25[0], t27[0])]);
		if any(&t57) {
			let t58 = splat(44u32);
			let t59: R<1> = R([vceqq_u32(x4[0], t58[0])]);
			let t60: R<1> = R([vandq_u32(t57[0], t59[0])]);
			if any(&t60) {
				let t61 = i5df2e7fc04ace834(l, lid0, t60, x0b, x0i, x2, &mut x5);
				let t62: R<1> = R([vmvnq_u32(t61[0])]);
				let t63: R<1> = R([vandq_u32(t60[0], t62[0])]);
				if any(&t63) {
					let mut t64 = t63;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t64[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t65 = splat(1u32);
						res = R([vbslq_u32(t64[0], t65[0], res[0])]);
						live = R([vbicq_u32(live[0], t64[0])]);
						t64 = R([vandq_u32(t64[0], live[0])]);
						if any(&t64) {
							let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t64 = R([vandq_u32(t64[0], t66[0])]);
						}
						if !any(&t64) { break; }
					}
				}
				let t67: R<1> = R([vandq_u32(t60[0], live[0])]);
				if any(&t67) {
					let t68 = ix_on(t67, t0);
					let t69 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t68, 200);
					let t70 = bits(&t67);
					if t70.count_ones() <= 2 {
						let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
						let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let t73 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
						let mut t74 = t70;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 5u32, ((t71[16 + j] as u64) << 32 | t71[j] as u64) as i64, ((t72[j] as usize).wrapping_mul(1) as u64) as i64, ((t73[16 + j] as u64) << 32 | t73[j] as u64) as i64, 0i64, 0i64, 0i64);
						}
					} else {
						let t75 = cat_w(lo(x2), Z1);
						let t76 = splat64(0i64 as u64);
						i0f063624a8c4b0a8(l, lid0, t67, x1b, x1i, 5u32, t69, t75, x5, 0i64, t76, t76);
					}
				}
			}
			let t77: R<1> = R([vbicq_u32(t57[0], t59[0])]);
			if any(&t77) {
				let t78 = splat(43u32);
				let t79: R<1> = R([vceqq_u32(x4[0], t78[0])]);
				let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t81, 200);
					let t83 = bits(&t80);
					if t83.count_ones() <= 2 {
						let t84 = core::mem::transmute::<R<2>, [u32; 32]>(t82);
						let t85 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t86 = t83;
						while t86 != 0 {
							let j = t86.trailing_zeros() as usize;
							t86 &= t86 - 1;
							id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 6u32, ((t84[16 + j] as u64) << 32 | t84[j] as u64) as i64, ((t85[j] as usize).wrapping_mul(1) as u64) as i64, 0i64, 0i64, 0i64, 0i64);
						}
					} else {
						let t87 = cat_w(lo(x2), Z1);
						let t88 = splat64(0i64 as u64);
						i0f063624a8c4b0a8(l, lid0, t80, x1b, x1i, 6u32, t82, t87, t88, 0i64, t88, t88);
					}
				}
				let t89: R<1> = R([vbicq_u32(t77[0], t79[0])]);
				if any(&t89) {
					let mut t90 = t89;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t90[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t91 = splat(2u32);
						res = R([vbslq_u32(t90[0], t91[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
						t90 = R([vandq_u32(t90[0], live[0])]);
						if any(&t90) {
							let t92 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t90 = R([vandq_u32(t90[0], t92[0])]);
						}
						if !any(&t90) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t93 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t93[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_sort_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied48224a11c59d7f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x3;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `ord_passes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedb8ce0982f937db(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedb9bd91130b73e9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: *const u8) -> [[u8; 168]; 16] {
	let mut x7 = [[0u8; 168]; 16];
	let mut live = k;
	let mut res: [[u8; 168]; 16] = [[0u8; 168]; 16];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words1(t1);
	stj_u64(live, x5, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = splat64(x6 as usize as u64);
	let t7 = words1(t1);
	stj_u64(live, t6, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 168));
	let t8 = ix_on(live, t1);
	let t9 = ld_u64((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t8, 168);
	i9ff34fe92a98e1b5(l, lid0, live, t9, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
	for j in 0..16 { { res[j] = (((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `docs_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb8262966b3b5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb92724043aa38(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `clif_t_hop`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee3a3e14b9716773(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vaddq_u32(x2[0], x3[0])]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	let t3 = i1ffe33dbef75b232(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = idac1e0f63776b4cc(l, lid0, live, t3, t5);
	let t7: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	res = i1ffe33dbef75b232(l, lid0, live, t6, t7);
	return res;
}

/// `k0_pass_place_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee4141e619e8a1aa(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, x2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0: u32;
	if (((x6.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		t0 = 0u32;
	} else {
		t0 = i6874341529fc457a(l, lid0, live, x6, x9);
	}
	res = t0;
	return res;
}

/// `by_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief49af31383296f1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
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
		let t2: u32 = (x0.wrapping_add(64usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i6d9e1a7d5fd23740(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(64usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i6d9e1a7d5fd23740(l, lid0, t0, x0, x2, t5);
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

/// `state_layers`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if060c06a1cc980c9(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = x1;
	loop {
		let mut t0: bool = x4 != 4294967295u32;
		if t0 {
			t0 = x3 < 65u32;
		}
		if !t0 { break; }
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
		let t2 = i401d7a93a3995089(l, lid0, splat(u32::MAX), arg0, x4);
		if true { core::ptr::copy(t2.as_ptr(), x2.wrapping_add((t1 as u64).wrapping_mul(64u64) as usize) as *mut u8, 64); }
		x4 = (x2.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(64u64) as usize).wrapping_add(40usize) as *const u32).read_unaligned();
	}
	res = x3;
	return res;
}

/// `phase_ranges`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if06b8ef10f4b7d90(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut x10: i64 = 0;
	let mut x11: i64 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = 0u32;
	x5 = x3;
	x6 = 0u32;
	loop {
		if !(x5 >= (x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x6 = x6.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		x5 = x5.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = x6.wrapping_add(x5.wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	x7 = 9223372036854775807i64;
	x8 = (-9223372036854775807i64).wrapping_sub(1i64);
	x9 = 0u32;
	loop {
		if !(x9 < (x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x10 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))) as u64) as usize) as *const i64).read_unaligned();
		x11 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		let t1: i64;
		if ((x10) < (x7)) {
			t1 = x10;
		} else {
			t1 = x7;
		}
		x7 = t1;
		let t2: i64;
		if ((x11) > (x8)) {
			t2 = x11;
		} else {
			t2 = x8;
		}
		x8 = t2;
		let t3 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t4: u32 = (x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(120u32);
	x12 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t4, 8u32);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)) as u64) as usize) as *mut i64).write_unaligned(x7);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(x8);
}

/// `merge_places_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if073a37f2fa186c4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie8eaf909ffc53ddd(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8eaf909ffc53ddd(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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


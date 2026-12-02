//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `semi_change_semi_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeb8435f87b7e78f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id2ecb3c4445ceaac(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id2ecb3c4445ceaac(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaee5656c67a2d849(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	icab140079632206c(l, lid0, live, x0, x1, x2);
}

/// `consolidate_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef16daa9028bc44(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z1; 2];
	let mut x12_0 = Z2;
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
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 40);
		i5486a958fb096564(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `phase_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeff9aafc8e252e3(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z1; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = t1 + cat_w(t5, Z1);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = t7 + cat_w(t11, Z1);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t13, 40);
		let t15 = iota(x10);
		let t16: R<1> = R([vcltq_u32(t15[0], t14[0])]);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t19[0], t16[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vmvnq_u32(t20[0])]);
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t24 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, t20);
			t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = R([vbslq_u32(t22[0], t32[0], t21[0])]);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		let mut t35 = Z1;
		let t36: R<1> = R([vmvnq_u32(t34[0])]);
		{
			let t37 = splat(1u32);
			t35 = R([vbslq_u32(t34[0], t37[0], t35[0])]);
		}
		{
			let t38 = Z1;
			t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
		}
		let t39 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
		let mut t42 = Z1;
		let t43: R<1> = R([vmvnq_u32(t41[0])]);
		{
			let t44 = splat(1u32);
			t42 = R([vbslq_u32(t41[0], t44[0], t42[0])]);
		}
		{
			let t45 = Z1;
			t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
		}
		let t46 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		if any(&t47) {
			x14 = R([vaddq_u32(x7[0], x12_0[0])]);
			x15 = R([vaddq_u32(x8[0], x13_0[0])]);
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<1>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(t53);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t55);
				let mut t61 = [0u32; 8];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				t56 = i869658fcd4733343(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t65: R<1> = R([vaddq_u32(t56[0], t64[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = t49 + cat_w(t66, Z1);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t74: R<1> = R([vaddq_u32(t71[0], t73[0])]);
			let t75: R<1> = R([t74[0]]);
			let t76 = t69 + cat_w(t75, Z1);
			sta_u32(t76, t47, x16);
			let t77: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let mut t78 = Z1;
			let t79: R<1> = R([vandq_u32(t47[0], t77[0])]);
			let t80: R<1> = R([vbicq_u32(t47[0], t77[0])]);
			{
				let t81 = splat(1u32);
				t78 = R([vbslq_u32(t79[0], t81[0], t78[0])]);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = R([vbslq_u32(t80[0], t82[0], t78[0])]);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([t88[0]]);
			let t90 = t84 + cat_w(t89, Z1);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
			let t97: R<1> = R([t96[0]]);
			let t98 = t92 + cat_w(t97, Z1);
			sta_u32(t98, t47, x15);
			let t99: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t100 = ix_on(t47, t13);
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
			let t102 = t101 + splat64(12u64);
			let t103 = lda_u32(t102, t47);
			let t104 = Z1;
			let t105: R<1> = R([vcneq_u32(t103[0], t104[0])]);
			let t106: R<1> = R([vandq_u32(t99[0], t105[0])]);
			let t107: R<1> = R([vandq_u32(t47[0], t106[0])]);
			if any(&t107) {
				let t108 = ix_on(t107, t0);
				let t109 = ld_u64(x1b as *const u8, t108, 64);
				let t110 = ix_on(t107, t0);
				let t111 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t110, 64);
				let t112: R<1> = R([vmulq_u32(t72[0], x15[0])]);
				let t113: R<1> = R([vaddq_u32(t111[0], t112[0])]);
				let t114: R<1> = R([t113[0]]);
				let t115 = t109 + cat_w(t114, Z1);
				sta_u32(t115, t107, x16);
			}
			let t116: R<1> = R([vbicq_u32(t47[0], t106[0])]);
			if any(&t116) {
				let t117: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
				let t118: R<1> = R([vandq_u32(t116[0], t117[0])]);
				if any(&t118) {
					x17 = 0u32;
					let t119: R<1>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 8];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
							t121[j] = t123;
						}
						t119 = core::mem::transmute::<[u32; 8], R<1>>(t121);
					} else {
						t119 = i19ec44f86206fddd(l, lid0, t118, x0b, x0i);
					}
					x18 = t119;
					let mut t124 = t118;
					loop {
						let t125 = splat(x17);
						let t126: R<1> = R([vcltq_u32(t125[0], x18[0])]);
						t124 = R([vandq_u32(t124[0], t126[0])]);
						if !any(&t124) { break; }
						let t127: R<1>;
						let t128 = bits(&t124);
						if t128.count_ones() <= 2 {
							let mut t129 = [0u32; 8];
							let mut t130 = t128;
							while t130 != 0 {
								let j = t130.trailing_zeros() as usize;
								t130 &= t130 - 1;
								let t131 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x2);
								t129[j] = t131;
							}
							t127 = core::mem::transmute::<[u32; 8], R<1>>(t129);
						} else {
							let t132 = i5d1e6755a9f85b05(l, lid0, t124, x2);
							t127 = splat(t132);
						}
						let t133 = splat(x17);
						let t134 = i293ef0e0d0148e6a(l, lid0, t124, x0b, x0i, x16, t133);
						i1e669210fcfff2be(l, lid0, t124, x2, t127, x15, x17, t134);
						let t135: R<1> = R([vandq_u32(t124[0], live[0])]);
						let t136 = x17;
						x17 = x17.wrapping_add(1u32);
					}
				}
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x8 = R([vaddq_u32(x8[0], x13_4[0])]);
		x9 = x9.wrapping_add(x5);
	}
}

/// `clif_rel_key_mix`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf83e601bf64e9f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7.wrapping_mul(11400714819323198485u64);
	x9 = x8.wrapping_shr(29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `consolidate_pscan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf916c6234e6346d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = i8529fe52b165be2c(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	ic652fa61e81613c7(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	idec5723a36beba07(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `n_out`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafa774092d0910a3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `runs_set`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb49baa218721ba(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32, x3: R<2>) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z1;
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x1[0])]);
		let t8: R<1> = R([t7[0]]);
		let t9 = x4 + cat_w(t8, Z1);
		let t10 = x0 + t9;
		sta_u64(t10, t5, x3);
	}
	let t11: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t12: R<1> = R([x3[0]]);
		let t13 = splat(4u32);
		let t14: R<1> = R([vmulq_u32(t13[0], x1[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = x4 + cat_w(t15, Z1);
		let t17 = x0 + t16;
		sta_u32(t17, t11, t12);
	}
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafd2418960552b15(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i65225fd7f82dc69b(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `consolidate_ranges_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaffee68bc693d8b4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = i19ec44f86206fddd(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = splat(8u32);
		let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vcltq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ia66e7d43388637c2(l, lid0, t24, t11.as_ptr() as *const u8, 0u32, x13);
			let t26 = bits(&t24);
			if t26.count_ones() <= 2 {
				let mut t27 = t26;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t29: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112));
					if06b8ef10f4b7d90(l, lid0, x13, t28, t29, x10.wrapping_add(j as u32));
				}
			} else {
				i8628cea1664101a3(l, lid0, t24, x13, t19.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x10);
			}
		}
		let t30 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t13);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 216);
		let t33 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t34 = ix_on(live, t13);
		let t35 = ld_u32((t33.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t34, 216);
		let t36: R<1> = R([vaddq_u32(t32[0], t35[0])]);
		let t37 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t38: R<1> = R([vmulq_u32(t36[0], t37[0])]);
		let t39: R<1> = R([vcltq_u32(t0[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		if any(&t40) {
			let t41 = id7d19b2a821f1be8(l, lid0, t40, t11.as_ptr() as *const u8, 0u32, x13);
			let t42 = ix_on(t40, t13);
			let t43 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t42, 64);
			let t44 = ix_on(t40, t13);
			let t45 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t44, 104);
			let t46 = ix_on(t40, t13);
			let t47 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t46, 104);
			let t48: R<1>;
			let t49 = bits(&t40);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
				let mut t53 = [0u32; 8];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, 32u32, t51[j], t52[j]);
					t53[j] = t55;
				}
				t48 = core::mem::transmute::<[u32; 8], R<1>>(t53);
			} else {
				t48 = i869658fcd4733343(l, lid0, t40, t43, 32u32, t45, t47);
			}
			if84dc0c5cf27d1e0(l, lid0, t40, x13, t19.as_ptr() as *const u8, 0u32, t41.as_ptr() as *const u8, 0u32, t48, x10);
		}
	}
}

/// `merge_sketch_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib00171c1d22ef8ea(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia07175662836e525(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia07175662836e525(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_term`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0360fdc4e1853a7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
	x4 = i1ff73be4a28cb66a(l, lid0, live, a0, a1, x1, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vcneq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = splat64(a0 as usize as u64);
		let t5 = splat(a1);
		let t6 = splat(2u32);
		let t7 = ie66e47c31f67939d(l, lid0, t3, t4, t5, x4, t6);
		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t3[0], t7[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
		let t8 = splat(1u32);
		res = R([vbslq_u32(t3[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x4 = i1ff73be4a28cb66a(l, lid0, live, a0, a2, x1, x2);
		let t9: R<1> = R([vcneq_u32(x4[0], t1[0])]);
		let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
		if any(&t10) {
			let t11 = splat64(a0 as usize as u64);
			let t12 = splat(a2);
			let t13 = splat(2u32);
			let t14 = ie66e47c31f67939d(l, lid0, t10, t11, t12, x4, t13);
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t10[0], t14[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
			let t15 = splat(4u32);
			res = R([vbslq_u32(t10[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		if any(&live) {
			x4 = i1ff73be4a28cb66a(l, lid0, live, a0, a3, x1, x2);
			let t16: R<1> = R([vcneq_u32(x4[0], t1[0])]);
			let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
			if any(&t17) {
				let t18 = splat64(a0 as usize as u64);
				let t19 = splat(a3);
				let t20 = splat(2u32);
				let t21 = ie66e47c31f67939d(l, lid0, t17, t18, t19, x4, t20);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t17[0], t21[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
				let t22 = splat(5u32);
				res = R([vbslq_u32(t17[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			if any(&live) {
				let t23 = i1ff73be4a28cb66a(l, lid0, live, a0, a4, x1, x2);
				let t24: R<1> = R([vcneq_u32(t23[0], t1[0])]);
				let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
				{
					let t26 = splat(6u32);
					res = R([vbslq_u32(t25[0], t26[0], res[0])]);
					live = R([vbicq_u32(live[0], t25[0])]);
				}
				if any(&live) {
					let t27 = Z1;
					res = R([vbslq_u32(live[0], t27[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1927813117edc68(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic3cbac88e427dff6(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(32)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
				} else {
					t35 = i1bb8f25b24b4b020(l, lid0, t31, x0, t34, x1b, x1i);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `consolidate_enc_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1ac329e94b9e363(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `member_kills_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1c631c7e82f2595(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = a1.wrapping_sub(a2);
	} else {
		let t1 = i33913ec16f0e851f(l, lid0, live, a3);
		let t2 = ie713fe6cb41d6eb5(l, lid0, live, a3);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `chains_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1e659193659b360(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_enc_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1ef462593e5998a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `delta_sort_to`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1f0ea6a60d20ef6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z1;
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x2[0], t4[0])]);
	}
	{
		t4 = R([vbslq_u32(t6[0], x3[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `consolidate_encruns_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib20eb913d9d5e6b9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i08a2ffa3d65a8bb4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i08a2ffa3d65a8bb4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2398ded07ed700f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x17: bool = false;
	let mut x28: u32 = 0;
	let mut x39: u32 = 0;
	let mut x48: u32 = 0;
	let mut x58: u32 = 0;
	let mut x66: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x16, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x29, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x49, mut x50, mut x51, mut x52, mut x53, mut x55, mut x56, mut x57, mut x59, mut x61, mut x62, mut x63, mut x64, mut x65, mut x67, mut x69, mut x70, mut x71, mut x72] = [Z1; 43];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x14, mut x15, mut x18, mut x19, mut x26, mut x27, mut x30, mut x31, mut x32, mut x33, mut x41, mut x54, mut x60, mut x68] = [Z2; 19];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i3da385f39f390f6a(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z1;
		x5 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t10);
		x8 = i2b7c2cc4089ad482(l, lid0, live, x0, x1, x5, x6);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			let t17 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = core::mem::transmute::<[u32; 16], R<2>>(t20);
		} else {
			let t24 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		let t25 = splat64(0i64 as u64);
		x14 = t25;
		x15 = t25;
		x16 = t8;
		x17 = 1i32 != 0;
		x18 = t25;
		x19 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x20 = i272c73b78eed0b26(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcneq_u32(x20[0], t1[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			x18 = i28f2cc2fe7408237(l, lid0, t27, x0, x20);
			x19 = ia88efc4e3f2d8073(l, lid0, t27, x0, x20);
			x17 = 0i32 != 0;
			let mut t29 = splat(if x3 > 0u32 { u32::MAX } else { 0 });
			if (((x3) > (0u32))) {
				let t30 = splat(a2);
				let t31 = splat(4u32);
				let t32 = ie66e47c31f67939d(l, lid0, t27, t5, t30, x20, t31);
				t29 = ne64(t32, x9);
			}
			let t33: R<1> = R([vandq_u32(t27[0], t29[0])]);
			{
				let t34 = x16;
				x16 = R([vsubq_u32(x16[0], t33[0])]);
				let t35 = splat(x3);
				let t36: R<1> = R([vceqq_u32(x16[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t33[0], t36[0])]);
				{
					x11 = R([vbslq_u32(t37[0], x20[0], x11[0])]);
					x14 = R(core::array::from_fn(|r| vbslq_u32(t37[0], x18[r], x14[r])));
					x15 = R(core::array::from_fn(|r| vbslq_u32(t37[0], x19[r], x15[r])));
					x12 = R([vbslq_u32(t37[0], x13[0], x12[0])]);
				}
			}
			let t38 = x13;
			x13 = R([vsubq_u32(x13[0], t27[0])]);
			let t39: R<1> = R([vandq_u32(t27[0], live[0])]);
			let t40 = splat(if x17 { u32::MAX } else { 0 });
			x20 = i272c73b78eed0b26(l, lid0, t39, x0, x5, x6, t40, x18, x19);
		}
		let t41 = splat64(((-1i32) as i64) as u64);
		let t42 = splat64(((-1i32) as i64) as u64);
		x21 = i6466b69ba5a2cf9c(l, lid0, live, x0, x5, x6, t41, t42);
		let t43: R<1> = R([x5[0]]);
		let t44: R<1> = R([vaddq_u32(x4[0], t8[0])]);
		let t45 = words1(t44);
		stj_u32(live, t43, |j| (x1 as *mut u8).add(t45[j] as usize * 1));
		let t46: R<1> = R([x6[0]]);
		let t47 = splat(4u32);
		let t48: R<1> = R([vaddq_u32(x4[0], t47[0])]);
		let t49 = words1(t48);
		stj_u32(live, t46, |j| (x1 as *mut u8).add(t49[j] as usize * 1));
		let t50: R<1> = R([x7[0]]);
		let t51 = splat(8u32);
		let t52: R<1> = R([vaddq_u32(x4[0], t51[0])]);
		let t53 = words1(t52);
		stj_u32(live, t50, |j| (x1 as *mut u8).add(t53[j] as usize * 1));
		let t54 = i17eef3c73a108463(l, lid0, live, x0, x5);
		let t55 = splat(12u32);
		let t56: R<1> = R([vaddq_u32(x4[0], t55[0])]);
		let t57 = words1(t56);
		stj_u32(live, t54, |j| (x1 as *mut u8).add(t57[j] as usize * 1));
		let t58 = splat(16u32);
		let t59: R<1> = R([vaddq_u32(x4[0], t58[0])]);
		let t60 = words1(t59);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let mut t61 = Z1;
		let t62: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t63: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t61 = R([vbslq_u32(t62[0], t8[0], t61[0])]);
		}
		{
			t61 = R([vbslq_u32(t63[0], t9[0], t61[0])]);
		}
		let t64 = splat(20u32);
		let t65: R<1> = R([vaddq_u32(x4[0], t64[0])]);
		let t66 = words1(t65);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t66[j] as usize * 1));
		let t67 = splat(24u32);
		let t68: R<1> = R([vaddq_u32(x4[0], t67[0])]);
		let t69 = words1(t68);
		stj_u32(live, x13, |j| (x1 as *mut u8).add(t69[j] as usize * 1));
		let t70 = splat(28u32);
		let t71: R<1> = R([vaddq_u32(x4[0], t70[0])]);
		let t72 = words1(t71);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let t73 = splat(32u32);
		let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
		let t75 = words1(t74);
		stj_u32(live, x21, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let t76 = splat(36u32);
		let t77: R<1> = R([vaddq_u32(x4[0], t76[0])]);
		let t78 = words1(t77);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
		let t79 = splat(40u32);
		let t80: R<1> = R([vaddq_u32(x4[0], t79[0])]);
		let t81 = splat(x3);
		let t82 = words1(t80);
		stj_u32(live, t81, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
		let t83 = splat(44u32);
		let t84: R<1> = R([vaddq_u32(x4[0], t83[0])]);
		let t85 = words1(t84);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
		x22 = t55;
		x23 = t8;
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x26 = t25;
		x27 = t25;
		x28 = 0u32;
		let mut t86 = live;
		loop {
			let t87 = splat(x28);
			let t88: R<1> = R([vcltq_u32(t87[0], x13[0])]);
			t86 = R([vandq_u32(t86[0], t88[0])]);
			if !any(&t86) { break; }
			let t89: R<1> = R([vcneq_u32(x11[0], t1[0])]);
			let t90: R<1> = R([vandq_u32(vdupq_n_u32(if x28 == 0u32 { u32::MAX } else { 0 }), t89[0])]);
			let t91: R<1> = R([vandq_u32(t86[0], t90[0])]);
			{
				x29 = R([vbslq_u32(t91[0], x11[0], x29[0])]);
			}
			let t92: R<1> = R([vbicq_u32(t86[0], t90[0])]);
			if any(&t92) {
				let t93 = i272c73b78eed0b26(l, lid0, t92, x0, x5, x6, x24, x26, x27);
				x29 = R([vbslq_u32(t92[0], t93[0], x29[0])]);
				let t94: R<1> = R([vceqq_u32(x29[0], x11[0])]);
				let t95: R<1> = R([vandq_u32(t92[0], t94[0])]);
				if any(&t95) {
					let t96 = i28f2cc2fe7408237(l, lid0, t95, x0, x29);
					x26 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t96[r], x26[r])));
					let t97 = ia88efc4e3f2d8073(l, lid0, t95, x0, x29);
					x27 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t97[r], x27[r])));
					let t98 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x24 = R([vbslq_u32(t95[0], t98[0], x24[0])]);
					let t99 = i272c73b78eed0b26(l, lid0, t95, x0, x5, x6, x24, x26, x27);
					x29 = R([vbslq_u32(t95[0], t99[0], x29[0])]);
				}
				let t100 = i28f2cc2fe7408237(l, lid0, t92, x0, x29);
				x26 = R(core::array::from_fn(|r| vbslq_u32(t92[0], t100[r], x26[r])));
				let t101 = ia88efc4e3f2d8073(l, lid0, t92, x0, x29);
				x27 = R(core::array::from_fn(|r| vbslq_u32(t92[0], t101[r], x27[r])));
				let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = R([vbslq_u32(t92[0], t102[0], x24[0])]);
			}
			x30 = i28f2cc2fe7408237(l, lid0, t86, x0, x29);
			x31 = ia88efc4e3f2d8073(l, lid0, t86, x0, x29);
			let t103 = splat(a2);
			x32 = ie66e47c31f67939d(l, lid0, t86, t5, t103, x29, t47);
			let t104 = splat(5u32);
			x33 = ie66e47c31f67939d(l, lid0, t86, t5, t103, x29, t104);
			x34 = i6466b69ba5a2cf9c(l, lid0, t86, x0, x5, x6, x30, x31);
			let t105: R<1> = R([vcneq_u32(x11[0], t1[0])]);
			x35 = R([vandq_u32(vdupq_n_u32(if x28 == 0u32 { u32::MAX } else { 0 }), t105[0])]);
			let t106: R<1> = R([vceqq_u32(x11[0], t1[0])]);
			let t107 = eq64(x32, x9);
			let t108: R<1> = R([vorrq_u32(t106[0], t107[0])]);
			let mut t109 = Z1;
			let t110: R<1> = R([vandq_u32(t86[0], t108[0])]);
			let t111: R<1> = R([vbicq_u32(t86[0], t108[0])]);
			{
				t109 = R([vbslq_u32(t110[0], t8[0], t109[0])]);
			}
			if any(&t111) {
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(t111[0], x35[0])]);
				let t114: R<1> = R([vbicq_u32(t111[0], x35[0])]);
				{
					t112 = R([vbslq_u32(t113[0], t10[0], t112[0])]);
				}
				if any(&t114) {
					let t115: R<1>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let t117 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
						let t118 = core::mem::transmute::<R<2>, [u32; 16]>(x31);
						let t119 = core::mem::transmute::<R<2>, [u32; 16]>(x14);
						let t120 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let mut t121 = [0u32; 8];
						let mut t122 = t116;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = id7d7f69100d8cba3(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as i64, ((t118[8 + j] as u64) << 32 | t118[j] as u64) as i64, ((t119[8 + j] as u64) << 32 | t119[j] as u64) as i64, ((t120[8 + j] as u64) << 32 | t120[j] as u64) as i64);
							t121[j] = if t123 { u32::MAX } else { 0 };
						}
						t115 = core::mem::transmute::<[u32; 8], R<1>>(t121);
					} else {
						t115 = i5a57ff17ddeab67d(l, lid0, t114, x30, x31, x14, x15);
					}
					let mut t124 = Z1;
					let t125: R<1> = R([vandq_u32(t114[0], t115[0])]);
					let t126: R<1> = R([vbicq_u32(t114[0], t115[0])]);
					{
						t124 = R([vbslq_u32(t125[0], t8[0], t124[0])]);
					}
					{
						t124 = R([vbslq_u32(t126[0], t9[0], t124[0])]);
					}
					t112 = R([vbslq_u32(t114[0], t124[0], t112[0])]);
				}
				t109 = R([vbslq_u32(t111[0], t112[0], t109[0])]);
			}
			x36 = t109;
			x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x39 = 0u32;
			let mut t127 = t86;
			loop {
				let t128 = splat(x39);
				let t129: R<1> = R([vcltq_u32(t128[0], x34[0])]);
				t127 = R([vandq_u32(t127[0], t129[0])]);
				if !any(&t127) { break; }
				let t130 = splat(x39);
				x40 = i707f797609f85360(l, lid0, t127, x0, x5, x6, x30, x31, t130);
				let t131: R<1> = R([vceqq_u32(x40[0], t1[0])]);
				let t132: R<1> = R([vandq_u32(t127[0], t131[0])]);
				{
					res = R([vbslq_u32(t132[0], t51[0], res[0])]);
					live = R([vbicq_u32(live[0], t132[0])]);
				}
				let t133: R<1> = R([vandq_u32(t127[0], live[0])]);
				if any(&t133) {
					let t134 = cat_w(lo(x40), Z1);
					x42 = ib0360fdc4e1853a7(l, lid0, t133, x0, x5, t134, &mut x41);
					let t135: R<1> = R([vceqq_u32(x42[0], t8[0])]);
					let t136: R<1> = R([vandq_u32(t133[0], t135[0])]);
					{
						res = R([vbslq_u32(t136[0], t51[0], res[0])]);
						live = R([vbicq_u32(live[0], t136[0])]);
					}
					let t137: R<1> = R([vandq_u32(t133[0], live[0])]);
					if any(&t137) {
						let t138: R<1> = R([vceqq_u32(x42[0], t9[0])]);
						let t139: R<1> = R([vandq_u32(t137[0], t138[0])]);
						let mut t140: R<1> = t138;
						if any(&t139) {
							let t141: R<1>;
							let t142 = bits(&t139);
							if t142.count_ones() <= 2 {
								let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
								let t145 = core::mem::transmute::<R<2>, [u32; 16]>(x41);
								let mut t146 = [0u32; 8];
								let mut t147 = t142;
								while t147 != 0 {
									let j = t147.trailing_zeros() as usize;
									t147 &= t147 - 1;
									let t148 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t143[j], t144[j], ((t145[8 + j] as u64) << 32 | t145[j] as u64) as i64);
									t146[j] = t148;
								}
								t141 = core::mem::transmute::<[u32; 8], R<1>>(t146);
							} else {
								t141 = i942dc814623c258a(l, lid0, t139, x1, x4, x22, x41);
							}
							let t149: R<1> = R([vceqq_u32(t141[0], t1[0])]);
							t140 = R([vbslq_u32(t139[0], t149[0], t140[0])]);
						}
						let t150: R<1> = R([vandq_u32(t137[0], t140[0])]);
						{
							let t151 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x37 = R([vbslq_u32(t150[0], t151[0], x37[0])]);
						}
						let t152 = splat(6u32);
						let t153: R<1> = R([vceqq_u32(x42[0], t152[0])]);
						let t154: R<1> = R([vandq_u32(t137[0], t153[0])]);
						{
							let t155 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x38 = R([vbslq_u32(t154[0], t155[0], x38[0])]);
						}
					}
				}
				let t156: R<1> = R([vandq_u32(t127[0], live[0])]);
				let t157 = x39;
				x39 = x39.wrapping_add(1u32);
				t127 = R([vandq_u32(t127[0], live[0])]);
			}
			let t158: R<1> = R([vandq_u32(t86[0], live[0])]);
			if any(&t158) {
				let t159 = eq64(x32, x9);
				let mut t160 = Z1;
				let t161: R<1> = R([vandq_u32(t158[0], t159[0])]);
				let t162: R<1> = R([vbicq_u32(t158[0], t159[0])]);
				{
					t160 = R([vbslq_u32(t161[0], t1[0], t160[0])]);
				}
				if any(&t162) {
					let t163: R<1>;
					let t164 = bits(&t162);
					if t164.count_ones() <= 2 {
						let t165 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
						let t166 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
						let mut t167 = [0u32; 8];
						let mut t168 = t164;
						while t168 != 0 {
							let j = t168.trailing_zeros() as usize;
							t168 &= t168 - 1;
							let t169 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64, t166[j]);
							t167[j] = t169;
						}
						t163 = core::mem::transmute::<[u32; 8], R<1>>(t167);
					} else {
						t163 = i21085499b6ed55be(l, lid0, t162, x1, x33, x34);
					}
					t160 = R([vbslq_u32(t162[0], t163[0], t160[0])]);
				}
				x43 = t160;
				x46 = t8;
				let t170 = eq64(x32, x9);
				let t171: R<1> = R([vandq_u32(t158[0], t170[0])]);
				if any(&t171) {
					x47 = t1;
					x48 = 0u32;
					let mut t172 = t171;
					loop {
						let t173: R<1> = R([vceqq_u32(x47[0], t1[0])]);
						let t174: R<1> = R([vandq_u32(vdupq_n_u32(if x48 < 6u32 { u32::MAX } else { 0 }), t173[0])]);
						t172 = R([vandq_u32(t172[0], t174[0])]);
						if !any(&t172) { break; }
						let t175: R<2>;
						let t176 = bits(&t172);
						if t176.count_ones() <= 2 {
							let mut t177 = [0u32; 16];
							let mut t178 = t176;
							while t178 != 0 {
								let j = t178.trailing_zeros() as usize;
								t178 &= t178 - 1;
								let t179 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x48));
								let t180: u64 = t179 as u64;
								t177[j] = t180 as u32;
								t177[8 + j] = (t180 >> 32) as u32;
							}
							t175 = core::mem::transmute::<[u32; 16], R<2>>(t177);
						} else {
							let t181 = i33c18fc931fb820f(l, lid0, t172, x1, 7u32.wrapping_add(x48));
							t175 = splat64(t181 as u64);
						}
						let t182 = ne64(t175, splat64(0i64 as u64));
						let t183: R<1> = R([vandq_u32(t172[0], t182[0])]);
						let mut t184: R<1> = t182;
						if any(&t183) {
							let t185: R<2>;
							let t186 = bits(&t183);
							if t186.count_ones() <= 2 {
								let mut t187 = [0u32; 16];
								let mut t188 = t186;
								while t188 != 0 {
									let j = t188.trailing_zeros() as usize;
									t188 &= t188 - 1;
									let t189 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x48));
									let t190: u64 = t189 as u64;
									t187[j] = t190 as u32;
									t187[8 + j] = (t190 >> 32) as u32;
								}
								t185 = core::mem::transmute::<[u32; 16], R<2>>(t187);
							} else {
								let t191 = i33c18fc931fb820f(l, lid0, t183, x1, 7u32.wrapping_add(x48));
								t185 = splat64(t191 as u64);
							}
							let t192 = eq64(t185, x33);
							t184 = R([vbslq_u32(t183[0], t192[0], t184[0])]);
						}
						let t193: R<1> = R([vandq_u32(t172[0], t184[0])]);
						{
							let t194 = splat(x48);
							x47 = R([vbslq_u32(t193[0], t194[0], x47[0])]);
						}
						let t195: R<1> = R([vandq_u32(t172[0], live[0])]);
						let t196 = x48;
						x48 = x48.wrapping_add(1u32);
					}
					let t197: R<1> = R([vceqq_u32(x47[0], t1[0])]);
					let t198: R<1> = R([vandq_u32(t171[0], t197[0])]);
					{
						let t199 = splat(7u32);
						res = R([vbslq_u32(t198[0], t199[0], res[0])]);
						live = R([vbicq_u32(live[0], t198[0])]);
					}
					let t200: R<1> = R([vandq_u32(t171[0], live[0])]);
					if any(&t200) {
						let t201: R<1> = R([vorrq_u32(x37[0], x38[0])]);
						let t202: R<1> = R([vandq_u32(t200[0], t201[0])]);
						{
							res = R([vbslq_u32(t202[0], t104[0], res[0])]);
							live = R([vbicq_u32(live[0], t202[0])]);
						}
						let t203: R<1> = R([vandq_u32(t200[0], live[0])]);
						if any(&t203) {
							x44 = R([vbslq_u32(t203[0], t104[0], x44[0])]);
							x45 = R([vbslq_u32(t203[0], x47[0], x45[0])]);
						}
					}
				}
				let t204: R<1> = R([vbicq_u32(t158[0], t170[0])]);
				if any(&t204) {
					let t205 = eq64(x32, x10);
					let t206: R<1> = R([vandq_u32(t204[0], t205[0])]);
					if any(&t206) {
						let t207: R<1> = R([vmvnq_u32(x35[0])]);
						let t208: R<1> = R([vandq_u32(t207[0], x37[0])]);
						let t209: R<1> = R([vandq_u32(t206[0], t208[0])]);
						{
							res = R([vbslq_u32(t209[0], t47[0], res[0])]);
							live = R([vbicq_u32(live[0], t209[0])]);
						}
						let t210: R<1> = R([vandq_u32(t206[0], live[0])]);
						if any(&t210) {
							let mut t211 = Z1;
							let t212: R<1> = R([vandq_u32(t210[0], x35[0])]);
							let t213: R<1> = R([vbicq_u32(t210[0], x35[0])]);
							{
								t211 = R([vbslq_u32(t212[0], t9[0], t211[0])]);
							}
							{
								t211 = R([vbslq_u32(t213[0], t47[0], t211[0])]);
							}
							x44 = R([vbslq_u32(t210[0], t211[0], x44[0])]);
							let t214: R<1> = R([vceqq_u32(x43[0], t1[0])]);
							let mut t215 = Z1;
							let t216: R<1> = R([vandq_u32(t210[0], t214[0])]);
							let t217: R<1> = R([vbicq_u32(t210[0], t214[0])]);
							{
								let t218 = splat(255u32);
								t215 = R([vbslq_u32(t216[0], t218[0], t215[0])]);
							}
							{
								t215 = R([vbslq_u32(t217[0], x43[0], t215[0])]);
							}
							x45 = R([vbslq_u32(t210[0], t215[0], x45[0])]);
							x46 = R([vbslq_u32(t210[0], t9[0], x46[0])]);
						}
					}
					let t219: R<1> = R([vbicq_u32(t204[0], t205[0])]);
					if any(&t219) {
						let t220: R<1> = R([vandq_u32(x37[0], x25[0])]);
						let t221: R<1> = R([vorrq_u32(x35[0], t220[0])]);
						let mut t222 = Z1;
						let t223: R<1> = R([vandq_u32(t219[0], t221[0])]);
						let t224: R<1> = R([vbicq_u32(t219[0], t221[0])]);
						{
							t222 = R([vbslq_u32(t223[0], t9[0], t222[0])]);
						}
						{
							let mut t225 = Z1;
							let t226: R<1> = R([vandq_u32(t224[0], x37[0])]);
							let t227: R<1> = R([vbicq_u32(t224[0], x37[0])]);
							{
								t225 = R([vbslq_u32(t226[0], t10[0], t225[0])]);
							}
							{
								let t228 = splat(3u32);
								t225 = R([vbslq_u32(t227[0], t228[0], t225[0])]);
							}
							t222 = R([vbslq_u32(t224[0], t225[0], t222[0])]);
						}
						x44 = R([vbslq_u32(t219[0], t222[0], x44[0])]);
						let t229: R<1> = R([vceqq_u32(x43[0], t1[0])]);
						let mut t230 = Z1;
						let t231: R<1> = R([vandq_u32(t219[0], t229[0])]);
						let t232: R<1> = R([vbicq_u32(t219[0], t229[0])]);
						{
							let t233 = splat(255u32);
							t230 = R([vbslq_u32(t231[0], t233[0], t230[0])]);
						}
						{
							t230 = R([vbslq_u32(t232[0], x43[0], t230[0])]);
						}
						x45 = R([vbslq_u32(t219[0], t230[0], x45[0])]);
					}
				}
				let t234: R<1> = R([vandq_u32(t158[0], live[0])]);
				if any(&t234) {
					x49 = t1;
					x50 = splat(255u32);
					let t235: R<1> = R([vceqq_u32(x44[0], t9[0])]);
					let t236: R<1> = R([vceqq_u32(x44[0], t10[0])]);
					let t237: R<1> = R([vorrq_u32(t235[0], t236[0])]);
					let t238: R<1> = R([vandq_u32(t234[0], t237[0])]);
					if any(&t238) {
						let t239: R<1> = R([vceqq_u32(x43[0], t1[0])]);
						let mut t240 = Z1;
						let t241: R<1> = R([vandq_u32(t238[0], t239[0])]);
						let t242: R<1> = R([vbicq_u32(t238[0], t239[0])]);
						{
							t240 = R([vbslq_u32(t241[0], t1[0], t240[0])]);
						}
						if any(&t242) {
							let t243: R<1>;
							let t244 = bits(&t242);
							if t244.count_ones() <= 2 {
								let t245 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
								let mut t246 = [0u32; 8];
								let mut t247 = t244;
								while t247 != 0 {
									let j = t247.trailing_zeros() as usize;
									t247 &= t247 - 1;
									let t248 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t245[j]);
									t246[j] = t248;
								}
								t243 = core::mem::transmute::<[u32; 8], R<1>>(t246);
							} else {
								t243 = i353605ab1b6da8e1(l, lid0, t242, x43);
							}
							t240 = R([vbslq_u32(t242[0], t243[0], t240[0])]);
						}
						x51 = t240;
						x52 = t1;
						let t249: R<1> = R([vcneq_u32(x51[0], t1[0])]);
						let t250: R<1> = R([vandq_u32(t238[0], t249[0])]);
						if any(&t250) {
							x53 = i707f797609f85360(l, lid0, t250, x0, x5, x6, x30, x31, x51);
							let t251: R<1> = R([vcneq_u32(x53[0], t1[0])]);
							let t252: R<1> = R([vandq_u32(t250[0], t251[0])]);
							let mut t253: R<1> = t251;
							if any(&t252) {
								let t254 = cat_w(lo(x53), Z1);
								let t255 = ib0360fdc4e1853a7(l, lid0, t252, x0, x5, t254, &mut x54);
								let t256: R<1> = R([vceqq_u32(t255[0], t9[0])]);
								t253 = R([vbslq_u32(t252[0], t256[0], t253[0])]);
							}
							let t257: R<1> = R([vandq_u32(t250[0], t253[0])]);
							if any(&t257) {
								let t258: R<1>;
								let t259 = bits(&t257);
								if t259.count_ones() <= 2 {
									let t260 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t261 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
									let t262 = core::mem::transmute::<R<2>, [u32; 16]>(x54);
									let mut t263 = [0u32; 8];
									let mut t264 = t259;
									while t264 != 0 {
										let j = t264.trailing_zeros() as usize;
										t264 &= t264 - 1;
										let t265 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t260[j], t261[j], ((t262[8 + j] as u64) << 32 | t262[j] as u64) as i64);
										t263[j] = t265;
									}
									t258 = core::mem::transmute::<[u32; 8], R<1>>(t263);
								} else {
									t258 = i942dc814623c258a(l, lid0, t257, x1, x4, x22, x54);
								}
								x55 = t258;
								let t266: R<1> = R([vcneq_u32(x55[0], t1[0])]);
								let t267: R<1> = R([vandq_u32(t257[0], t266[0])]);
								if any(&t267) {
									let t268: R<1> = R([vaddq_u32(x55[0], t9[0])]);
									let t269: R<1> = R([vmulq_u32(t47[0], t268[0])]);
									let t270: R<1> = R([vaddq_u32(x4[0], t269[0])]);
									let t271 = ix_on(t267, t270);
									x56 = ld_u32(x1 as *const u8, t271, 1);
									let t272: R<1>;
									let t273 = bits(&t267);
									if t273.count_ones() <= 2 {
										let t274 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
										let mut t275 = [0u32; 8];
										let mut t276 = t273;
										while t276 != 0 {
											let j = t276.trailing_zeros() as usize;
											t276 &= t276 - 1;
											let t277 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t274[j]);
											t275[j] = t277;
										}
										t272 = core::mem::transmute::<[u32; 8], R<1>>(t275);
									} else {
										t272 = i417e6678c131dda1(l, lid0, t267, x56);
									}
									let t278 = splat(6u32);
									let t279: R<1> = R([vcltq_u32(t272[0], t278[0])]);
									let t280: R<1> = R([vandq_u32(t267[0], t279[0])]);
									let mut t281: R<1> = t279;
									if any(&t280) {
										let t282: R<1>;
										let t283 = bits(&t280);
										if t283.count_ones() <= 2 {
											let t284 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
											let mut t285 = [0u32; 8];
											let mut t286 = t283;
											while t286 != 0 {
												let j = t286.trailing_zeros() as usize;
												t286 &= t286 - 1;
												let t287 = iacc2235152d60125(l, lid0, splat(u32::MAX), t284[j]);
												t285[j] = t287;
											}
											t282 = core::mem::transmute::<[u32; 8], R<1>>(t285);
										} else {
											t282 = i8befe95a94bef25a(l, lid0, t280, x56);
										}
										let t288: R<1>;
										let t289 = bits(&t280);
										if t289.count_ones() <= 2 {
											let t290 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
											let mut t291 = [0u32; 8];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t290[j]);
												t291[j] = t293;
											}
											t288 = core::mem::transmute::<[u32; 8], R<1>>(t291);
										} else {
											t288 = i417e6678c131dda1(l, lid0, t280, x56);
										}
										let t294: R<1>;
										let t295 = bits(&t280);
										if t295.count_ones() <= 2 {
											let t296 = core::mem::transmute::<R<1>, [u32; 8]>(t288);
											let mut t297 = [0u32; 8];
											let mut t298 = t295;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t296[j]);
												t297[j] = t299;
											}
											t294 = core::mem::transmute::<[u32; 8], R<1>>(t297);
										} else {
											t294 = i353605ab1b6da8e1(l, lid0, t280, t288);
										}
										let t300: R<1> = R([vceqq_u32(t282[0], t294[0])]);
										t281 = R([vbslq_u32(t280[0], t300[0], t281[0])]);
									}
									let t301: R<1> = R([vandq_u32(t267[0], t281[0])]);
									{
										x52 = R([vbslq_u32(t301[0], x56[0], x52[0])]);
									}
								}
							}
						}
						let t302: R<1> = R([vcneq_u32(x52[0], t1[0])]);
						let t303: R<1> = R([vandq_u32(t238[0], t302[0])]);
						{
							let t304: R<1>;
							let t305 = bits(&t303);
							if t305.count_ones() <= 2 {
								let t306 = core::mem::transmute::<R<1>, [u32; 8]>(x52);
								let mut t307 = [0u32; 8];
								let mut t308 = t305;
								while t308 != 0 {
									let j = t308.trailing_zeros() as usize;
									t308 &= t308 - 1;
									let t309 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t306[j]);
									t307[j] = t309;
								}
								t304 = core::mem::transmute::<[u32; 8], R<1>>(t307);
							} else {
								t304 = iede3aa064b7dd162(l, lid0, t303, x52);
							}
							x50 = R([vbslq_u32(t303[0], t304[0], x50[0])]);
						}
						let t310: R<1> = R([vbicq_u32(t238[0], t302[0])]);
						{
							let t311 = splat(6u32);
							let t312: R<1> = R([vceqq_u32(x43[0], t311[0])]);
							let t313: R<1> = R([vandq_u32(x8[0], t312[0])]);
							let t314: R<1> = R([vmvnq_u32(t313[0])]);
							let t315: R<1> = R([vorrq_u32(t314[0], x35[0])]);
							let t316: R<1> = R([vandq_u32(t310[0], t315[0])]);
							{
								x49 = R([vbslq_u32(t316[0], x23[0], x49[0])]);
								x50 = R([vbslq_u32(t316[0], x23[0], x50[0])]);
								let t317 = x23;
								x23 = R([vsubq_u32(x23[0], t316[0])]);
							}
						}
					}
					let t318: R<1> = R([vmulq_u32(t47[0], x22[0])]);
					let t319: R<1> = R([vaddq_u32(x4[0], t318[0])]);
					let t320 = words1(t319);
					stj_u32(t234, x44, |j| (x1 as *mut u8).add(t320[j] as usize * 1));
					let t321: R<1> = R([x33[0]]);
					let t322: R<1> = R([vaddq_u32(x22[0], t9[0])]);
					let t323: R<1> = R([vmulq_u32(t47[0], t322[0])]);
					let t324: R<1> = R([vaddq_u32(x4[0], t323[0])]);
					let t325 = words1(t324);
					stj_u32(t234, t321, |j| (x1 as *mut u8).add(t325[j] as usize * 1));
					let t326: R<1> = R([vaddq_u32(x22[0], t10[0])]);
					let t327: R<1> = R([vmulq_u32(t47[0], t326[0])]);
					let t328: R<1> = R([vaddq_u32(x4[0], t327[0])]);
					let t329 = words1(t328);
					stj_u32(t234, x34, |j| (x1 as *mut u8).add(t329[j] as usize * 1));
					let t330: R<1> = R([vshlq_u32(x36[0], vdupq_n_s32((8u32 & 31) as i32))]);
					let t331: R<1> = R([vorrq_u32(x45[0], t330[0])]);
					let t332: R<1> = R([vshlq_u32(x46[0], vdupq_n_s32((16u32 & 31) as i32))]);
					let t333: R<1> = R([vorrq_u32(t331[0], t332[0])]);
					let t334 = splat(3u32);
					let t335: R<1> = R([vaddq_u32(x22[0], t334[0])]);
					let t336: R<1> = R([vmulq_u32(t47[0], t335[0])]);
					let t337: R<1> = R([vaddq_u32(x4[0], t336[0])]);
					let t338 = words1(t337);
					stj_u32(t234, t333, |j| (x1 as *mut u8).add(t338[j] as usize * 1));
					let t339: R<1> = R([x30[0]]);
					let t340: R<1> = R([vaddq_u32(x22[0], t47[0])]);
					let t341: R<1> = R([vmulq_u32(t47[0], t340[0])]);
					let t342: R<1> = R([vaddq_u32(x4[0], t341[0])]);
					let t343 = words1(t342);
					stj_u32(t234, t339, |j| (x1 as *mut u8).add(t343[j] as usize * 1));
					let t344: R<1> = R([x31[0]]);
					let t345: R<1> = R([vaddq_u32(x22[0], t104[0])]);
					let t346: R<1> = R([vmulq_u32(t47[0], t345[0])]);
					let t347: R<1> = R([vaddq_u32(x4[0], t346[0])]);
					let t348 = words1(t347);
					stj_u32(t234, t344, |j| (x1 as *mut u8).add(t348[j] as usize * 1));
					let t349 = splat(6u32);
					let t350: R<1> = R([vaddq_u32(x22[0], t349[0])]);
					let t351: R<1> = R([vmulq_u32(t47[0], t350[0])]);
					let t352: R<1> = R([vaddq_u32(x4[0], t351[0])]);
					let t353 = words1(t352);
					stj_u32(t234, x49, |j| (x1 as *mut u8).add(t353[j] as usize * 1));
					x57 = t8;
					x58 = 0u32;
					let mut t354 = t234;
					loop {
						let t355 = splat(x58);
						let t356: R<1> = R([vcltq_u32(t355[0], x34[0])]);
						t354 = R([vandq_u32(t354[0], t356[0])]);
						if !any(&t354) { break; }
						let t357 = splat(x58);
						x59 = i707f797609f85360(l, lid0, t354, x0, x5, x6, x30, x31, t357);
						let t358 = cat_w(lo(x59), Z1);
						x61 = ib0360fdc4e1853a7(l, lid0, t354, x0, x5, t358, &mut x60);
						x62 = t8;
						let t359: R<1> = R([vaddq_u32(x22[0], t51[0])]);
						let t360 = splat(4u32.wrapping_mul(x58));
						x63 = R([vaddq_u32(t359[0], t360[0])]);
						let t361: R<1> = R([vmulq_u32(t47[0], x63[0])]);
						let t362: R<1> = R([vaddq_u32(x4[0], t361[0])]);
						let t363 = words1(t362);
						stj_u32(t354, t8, |j| (x1 as *mut u8).add(t363[j] as usize * 1));
						let t364: R<1> = R([vceqq_u32(x61[0], t9[0])]);
						let t365: R<1> = R([vandq_u32(t354[0], t364[0])]);
						if any(&t365) {
							let t366: R<1>;
							let t367 = bits(&t365);
							if t367.count_ones() <= 2 {
								let t368 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t369 = core::mem::transmute::<R<1>, [u32; 8]>(x63);
								let t370 = core::mem::transmute::<R<2>, [u32; 16]>(x60);
								let mut t371 = [0u32; 8];
								let mut t372 = t367;
								while t372 != 0 {
									let j = t372.trailing_zeros() as usize;
									t372 &= t372 - 1;
									let t373 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t368[j], t369[j], ((t370[8 + j] as u64) << 32 | t370[j] as u64) as i64);
									t371[j] = t373;
								}
								t366 = core::mem::transmute::<[u32; 8], R<1>>(t371);
							} else {
								t366 = i942dc814623c258a(l, lid0, t365, x1, x4, x63, x60);
							}
							x64 = t366;
							let t374: R<1> = R([vcneq_u32(x64[0], t1[0])]);
							let t375: R<1> = R([vcgeq_u32(x64[0], x22[0])]);
							let t376: R<1> = R([vandq_u32(t374[0], t375[0])]);
							let t377: R<1> = R([vandq_u32(t365[0], t376[0])]);
							if any(&t377) {
								x61 = R([vbslq_u32(t377[0], t334[0], x61[0])]);
								let t378: R<1> = R([vaddq_u32(x64[0], t9[0])]);
								let t379: R<1> = R([vmulq_u32(t47[0], t378[0])]);
								let t380: R<1> = R([vaddq_u32(x4[0], t379[0])]);
								let t381 = ix_on(t377, t380);
								let t382 = ld_u32(x1 as *const u8, t381, 1);
								x62 = R([vbslq_u32(t377[0], t382[0], x62[0])]);
							}
							let t383: R<1> = R([vbicq_u32(t365[0], t376[0])]);
							if any(&t383) {
								let t384: R<1> = R([vcneq_u32(x64[0], t1[0])]);
								let t385: R<1> = R([vandq_u32(t383[0], t384[0])]);
								if any(&t385) {
									x61 = R([vbslq_u32(t385[0], t10[0], x61[0])]);
									let t386: R<1> = R([vaddq_u32(x64[0], t9[0])]);
									let t387: R<1> = R([vmulq_u32(t47[0], t386[0])]);
									let t388: R<1> = R([vaddq_u32(x4[0], t387[0])]);
									let t389 = ix_on(t385, t388);
									let t390 = ld_u32(x1 as *const u8, t389, 1);
									x62 = R([vbslq_u32(t385[0], t390[0], x62[0])]);
								}
								let t391: R<1> = R([vbicq_u32(t383[0], t384[0])]);
								{
									let t392: R<1> = R([vcneq_u32(x43[0], t1[0])]);
									let t393: R<1> = R([vandq_u32(x8[0], t392[0])]);
									let t394 = splat(if x58 == 0u32 { u32::MAX } else { 0 });
									let t395: R<1> = R([vandq_u32(t393[0], t394[0])]);
									let t396: R<1> = R([vandq_u32(t391[0], t395[0])]);
									{
										let t397: R<1>;
										let t398 = bits(&t396);
										if t398.count_ones() <= 2 {
											let mut t399 = [0u32; 8];
											let mut t400 = t398;
											while t400 != 0 {
												let j = t400.trailing_zeros() as usize;
												t400 &= t400 - 1;
												let t401 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
												t399[j] = t401;
											}
											t397 = core::mem::transmute::<[u32; 8], R<1>>(t399);
										} else {
											let t402 = ia74b283322bfa4b0(l, lid0, t396, 255u32, 255u32, 0u32);
											t397 = splat(t402);
										}
										x62 = R([vbslq_u32(t396[0], t397[0], x62[0])]);
									}
									let t403: R<1> = R([vbicq_u32(t391[0], t395[0])]);
									{
										let t404: R<1> = R([vceqq_u32(x43[0], t1[0])]);
										let mut t405 = Z1;
										let t406: R<1> = R([vandq_u32(t403[0], t404[0])]);
										let t407: R<1> = R([vbicq_u32(t403[0], t404[0])]);
										{
											let t408 = splat(254u32);
											t405 = R([vbslq_u32(t406[0], t408[0], t405[0])]);
										}
										{
											t405 = R([vbslq_u32(t407[0], x43[0], t405[0])]);
										}
										let t409: R<1>;
										let t410 = bits(&t403);
										if t410.count_ones() <= 2 {
											let t411 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
											let t412 = core::mem::transmute::<R<1>, [u32; 8]>(t405);
											let mut t413 = [0u32; 8];
											let mut t414 = t410;
											while t414 != 0 {
												let j = t414.trailing_zeros() as usize;
												t414 &= t414 - 1;
												let t415 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t411[j], t412[j], x58);
												t413[j] = t415;
											}
											t409 = core::mem::transmute::<[u32; 8], R<1>>(t413);
										} else {
											t409 = i0ccbb6aa19eaf48c(l, lid0, t403, x50, t405, x58);
										}
										x62 = R([vbslq_u32(t403[0], t409[0], x62[0])]);
									}
								}
							}
						}
						let t416: R<1> = R([vceqq_u32(x61[0], t10[0])]);
						let t417: R<1> = R([vceqq_u32(x61[0], t47[0])]);
						let t418: R<1> = R([vorrq_u32(t416[0], t417[0])]);
						let t419: R<1> = R([vceqq_u32(x61[0], t104[0])]);
						let t420: R<1> = R([vorrq_u32(t418[0], t419[0])]);
						let t421: R<1> = R([vandq_u32(t354[0], t420[0])]);
						{
							let t422 = splat(1u32.wrapping_shl(x58 as u32));
							let t423: R<1> = R([vorrq_u32(x57[0], t422[0])]);
							x57 = R([vbslq_u32(t421[0], t423[0], x57[0])]);
						}
						let t424: R<1> = R([vmulq_u32(t47[0], x63[0])]);
						let t425: R<1> = R([vaddq_u32(x4[0], t424[0])]);
						let t426 = words1(t425);
						stj_u32(t354, x61, |j| (x1 as *mut u8).add(t426[j] as usize * 1));
						let t427: R<1> = R([vaddq_u32(x63[0], t9[0])]);
						let t428: R<1> = R([vmulq_u32(t47[0], t427[0])]);
						let t429: R<1> = R([vaddq_u32(x4[0], t428[0])]);
						let t430 = words1(t429);
						stj_u32(t354, x62, |j| (x1 as *mut u8).add(t430[j] as usize * 1));
						let t431: R<1> = R([x60[0]]);
						let t432: R<1> = R([vaddq_u32(x63[0], t10[0])]);
						let t433: R<1> = R([vmulq_u32(t47[0], t432[0])]);
						let t434: R<1> = R([vaddq_u32(x4[0], t433[0])]);
						let t435 = words1(t434);
						stj_u32(t354, t431, |j| (x1 as *mut u8).add(t435[j] as usize * 1));
						let t436 = shr64(x60, 32u64 as u32);
						let t437: R<1> = R([t436[0]]);
						let t438: R<1> = R([vaddq_u32(x63[0], t334[0])]);
						let t439: R<1> = R([vmulq_u32(t47[0], t438[0])]);
						let t440: R<1> = R([vaddq_u32(x4[0], t439[0])]);
						let t441 = words1(t440);
						stj_u32(t354, t437, |j| (x1 as *mut u8).add(t441[j] as usize * 1));
						let t442: R<1> = R([vandq_u32(t354[0], live[0])]);
						let t443 = x58;
						x58 = x58.wrapping_add(1u32);
					}
					let t444 = splat(7u32);
					let t445: R<1> = R([vaddq_u32(x22[0], t444[0])]);
					let t446: R<1> = R([vmulq_u32(t47[0], t445[0])]);
					let t447: R<1> = R([vaddq_u32(x4[0], t446[0])]);
					let t448 = words1(t447);
					stj_u32(t234, x57, |j| (x1 as *mut u8).add(t448[j] as usize * 1));
					let t449: R<1> = R([vmulq_u32(t47[0], x34[0])]);
					let t450: R<1> = R([vaddq_u32(t51[0], t449[0])]);
					let t451: R<1> = R([vaddq_u32(x22[0], t450[0])]);
					x22 = R([vbslq_u32(t234[0], t451[0], x22[0])]);
					let t452 = ne64(x32, x9);
					let t453: R<1> = R([vandq_u32(t234[0], t452[0])]);
					{
						let t454 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x25 = R([vbslq_u32(t453[0], t454[0], x25[0])]);
					}
				}
			}
			let t455: R<1> = R([vandq_u32(t86[0], live[0])]);
			let t456 = x28;
			x28 = x28.wrapping_add(1u32);
			t86 = R([vandq_u32(t86[0], live[0])]);
		}
		if any(&live) {
			let t457: R<1> = R([vmulq_u32(t47[0], x22[0])]);
			let t458: R<1> = R([vaddq_u32(x4[0], t457[0])]);
			let t459 = splat(6u32);
			let t460 = words1(t458);
			stj_u32(live, t459, |j| (x1 as *mut u8).add(t460[j] as usize * 1));
			let t461: R<1> = R([x7[0]]);
			let t462: R<1> = R([vaddq_u32(x22[0], t9[0])]);
			let t463: R<1> = R([vmulq_u32(t47[0], t462[0])]);
			let t464: R<1> = R([vaddq_u32(x4[0], t463[0])]);
			let t465 = words1(t464);
			stj_u32(live, t461, |j| (x1 as *mut u8).add(t465[j] as usize * 1));
			let t466: R<1> = R([vaddq_u32(x22[0], t10[0])]);
			let t467: R<1> = R([vmulq_u32(t47[0], t466[0])]);
			let t468: R<1> = R([vaddq_u32(x4[0], t467[0])]);
			let t469 = words1(t468);
			stj_u32(live, x21, |j| (x1 as *mut u8).add(t469[j] as usize * 1));
			let t470 = splat(3u32);
			let t471: R<1> = R([vaddq_u32(x22[0], t470[0])]);
			let t472: R<1> = R([vmulq_u32(t47[0], t471[0])]);
			let t473: R<1> = R([vaddq_u32(x4[0], t472[0])]);
			let t474 = splat(255u32);
			let t475 = words1(t473);
			stj_u32(live, t474, |j| (x1 as *mut u8).add(t475[j] as usize * 1));
			let t476: R<1> = R([vaddq_u32(x22[0], t47[0])]);
			let t477: R<1> = R([vmulq_u32(t47[0], t476[0])]);
			let t478: R<1> = R([vaddq_u32(x4[0], t477[0])]);
			let t479 = words1(t478);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t479[j] as usize * 1));
			let t480 = splat(5u32);
			let t481: R<1> = R([vaddq_u32(x22[0], t480[0])]);
			let t482: R<1> = R([vmulq_u32(t47[0], t481[0])]);
			let t483: R<1> = R([vaddq_u32(x4[0], t482[0])]);
			let t484 = words1(t483);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t484[j] as usize * 1));
			let t485: R<1> = R([vaddq_u32(x22[0], t459[0])]);
			let t486: R<1> = R([vmulq_u32(t47[0], t485[0])]);
			let t487: R<1> = R([vaddq_u32(x4[0], t486[0])]);
			let t488 = words1(t487);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t488[j] as usize * 1));
			x65 = t8;
			x66 = 0u32;
			let mut t489 = live;
			loop {
				let t490 = splat(x66);
				let t491: R<1> = R([vcltq_u32(t490[0], x21[0])]);
				t489 = R([vandq_u32(t489[0], t491[0])]);
				if !any(&t489) { break; }
				let t492 = splat64(((-1i32) as i64) as u64);
				let t493 = splat64(((-1i32) as i64) as u64);
				let t494 = splat(x66);
				x67 = i707f797609f85360(l, lid0, t489, x0, x5, x6, t492, t493, t494);
				let t495: R<1> = R([vceqq_u32(x67[0], t1[0])]);
				let t496: R<1> = R([vandq_u32(t489[0], t495[0])]);
				{
					res = R([vbslq_u32(t496[0], t51[0], res[0])]);
					live = R([vbicq_u32(live[0], t496[0])]);
				}
				let t497: R<1> = R([vandq_u32(t489[0], live[0])]);
				if any(&t497) {
					let t498 = cat_w(lo(x67), Z1);
					x69 = ib0360fdc4e1853a7(l, lid0, t497, x0, x5, t498, &mut x68);
					x70 = t8;
					let t499: R<1> = R([vaddq_u32(x22[0], t51[0])]);
					let t500 = splat(4u32.wrapping_mul(x66));
					x71 = R([vaddq_u32(t499[0], t500[0])]);
					let t501: R<1> = R([vceqq_u32(x69[0], t9[0])]);
					let t502: R<1> = R([vandq_u32(t497[0], t501[0])]);
					if any(&t502) {
						let t503: R<1>;
						let t504 = bits(&t502);
						if t504.count_ones() <= 2 {
							let t505 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let t506 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
							let t507 = core::mem::transmute::<R<2>, [u32; 16]>(x68);
							let mut t508 = [0u32; 8];
							let mut t509 = t504;
							while t509 != 0 {
								let j = t509.trailing_zeros() as usize;
								t509 &= t509 - 1;
								let t510 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t505[j], t506[j], ((t507[8 + j] as u64) << 32 | t507[j] as u64) as i64);
								t508[j] = t510;
							}
							t503 = core::mem::transmute::<[u32; 8], R<1>>(t508);
						} else {
							t503 = i942dc814623c258a(l, lid0, t502, x1, x4, x22, x68);
						}
						x72 = t503;
						let t511: R<1> = R([vceqq_u32(x72[0], t1[0])]);
						let t512: R<1> = R([vandq_u32(t502[0], t511[0])]);
						{
							res = R([vbslq_u32(t512[0], t459[0], res[0])]);
							live = R([vbicq_u32(live[0], t512[0])]);
						}
						let t513: R<1> = R([vandq_u32(t502[0], live[0])]);
						if any(&t513) {
							x69 = R([vbslq_u32(t513[0], t10[0], x69[0])]);
							let t514: R<1> = R([vaddq_u32(x72[0], t9[0])]);
							let t515: R<1> = R([vmulq_u32(t47[0], t514[0])]);
							let t516: R<1> = R([vaddq_u32(x4[0], t515[0])]);
							let t517 = ix_on(t513, t516);
							let t518 = ld_u32(x1 as *const u8, t517, 1);
							x70 = R([vbslq_u32(t513[0], t518[0], x70[0])]);
						}
					}
					let t519: R<1> = R([vbicq_u32(t497[0], t501[0])]);
					if any(&t519) {
						let t520: R<1> = R([vceqq_u32(x69[0], t459[0])]);
						let t521: R<1> = R([vandq_u32(t519[0], t520[0])]);
						{
							res = R([vbslq_u32(t521[0], t459[0], res[0])]);
							live = R([vbicq_u32(live[0], t521[0])]);
						}
						let t522: R<1> = R([vbicq_u32(t519[0], t520[0])]);
						if any(&t522) {
							let t523: R<1> = R([vceqq_u32(x69[0], t8[0])]);
							let t524: R<1> = R([vandq_u32(t522[0], t523[0])]);
							{
								res = R([vbslq_u32(t524[0], t51[0], res[0])]);
								live = R([vbicq_u32(live[0], t524[0])]);
							}
						}
					}
					let t525: R<1> = R([vandq_u32(t497[0], live[0])]);
					if any(&t525) {
						let t526 = splat(1u32.wrapping_shl(x66 as u32));
						let t527: R<1> = R([vorrq_u32(x65[0], t526[0])]);
						x65 = R([vbslq_u32(t525[0], t527[0], x65[0])]);
						let t528: R<1> = R([vmulq_u32(t47[0], x71[0])]);
						let t529: R<1> = R([vaddq_u32(x4[0], t528[0])]);
						let t530 = words1(t529);
						stj_u32(t525, x69, |j| (x1 as *mut u8).add(t530[j] as usize * 1));
						let t531: R<1> = R([vaddq_u32(x71[0], t9[0])]);
						let t532: R<1> = R([vmulq_u32(t47[0], t531[0])]);
						let t533: R<1> = R([vaddq_u32(x4[0], t532[0])]);
						let t534 = words1(t533);
						stj_u32(t525, x70, |j| (x1 as *mut u8).add(t534[j] as usize * 1));
						let t535: R<1> = R([x68[0]]);
						let t536: R<1> = R([vaddq_u32(x71[0], t10[0])]);
						let t537: R<1> = R([vmulq_u32(t47[0], t536[0])]);
						let t538: R<1> = R([vaddq_u32(x4[0], t537[0])]);
						let t539 = words1(t538);
						stj_u32(t525, t535, |j| (x1 as *mut u8).add(t539[j] as usize * 1));
						let t540 = shr64(x68, 32u64 as u32);
						let t541: R<1> = R([t540[0]]);
						let t542: R<1> = R([vaddq_u32(x71[0], t470[0])]);
						let t543: R<1> = R([vmulq_u32(t47[0], t542[0])]);
						let t544: R<1> = R([vaddq_u32(x4[0], t543[0])]);
						let t545 = words1(t544);
						stj_u32(t525, t541, |j| (x1 as *mut u8).add(t545[j] as usize * 1));
					}
				}
				let t546: R<1> = R([vandq_u32(t489[0], live[0])]);
				let t547 = x66;
				x66 = x66.wrapping_add(1u32);
				t489 = R([vandq_u32(t489[0], live[0])]);
			}
			if any(&live) {
				let t548 = splat(7u32);
				let t549: R<1> = R([vaddq_u32(x22[0], t548[0])]);
				let t550: R<1> = R([vmulq_u32(t47[0], t549[0])]);
				let t551: R<1> = R([vaddq_u32(x4[0], t550[0])]);
				let t552 = words1(t551);
				stj_u32(live, x65, |j| (x1 as *mut u8).add(t552[j] as usize * 1));
				let t553: R<1> = R([vaddq_u32(x4[0], t70[0])]);
				let t554 = words1(t553);
				stj_u32(live, x23, |j| (x1 as *mut u8).add(t554[j] as usize * 1));
				res = R([vbslq_u32(live[0], t8[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wave_join_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib23c8af41955c588(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `chains_finish_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2488931e40e0325(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iae4bda76f6d9fe42(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae4bda76f6d9fe42(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2c3c8e916ff6878(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = splat(4u32);
		let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(a1 as *const u8, t5, 1);
		t0 = if162fa5bd3aed520(l, lid0, live, x0.wrapping_add(32usize), t6, x2);
	} else {
		let t7 = splat64(a3 as usize as u64);
		let t8 = splat(a4);
		t0 = i5d27fc58b0be2896(l, lid0, live, t7, t8, x1, x2);
	}
	res = t0;
	return res;
}

/// `semi_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2ca14d133a351f8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: &mut R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 1i32 != 0;
	let t1 = i66ae4da912825d55(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1i32 as u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i66ae4da912825d55(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z1;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			let t9 = splat((-1i32) as u32);
			t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
		}
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_filter_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2ede65f8a81a115(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if352d85262c0d3d9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if352d85262c0d3d9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2f6efcb1cdc0801(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iff269e26c8f9e34e(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib34ee0e574e03d83(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i71bb1b75f391f696(l, lid0, live, t4, x1);
}

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib352bf18e54ac6a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: *const u8, x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = splat(x6.wrapping_mul(776u32));
		let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
		let t2 = Z1;
		let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
		let t4 = splat((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t5 = words1(t3);
		stj_u32(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t6 = -2147483648i32;
		} else {
			t6 = 0i32;
		}
		let t7 = splat(x6.wrapping_mul(776u32));
		let t8: R<1> = R([vaddq_u32(x2[0], t7[0])]);
		let t9 = splat(4u32);
		let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
		let t11 = splat(t6 as u32);
		let t12 = words1(t10);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(8u32);
	let t15: R<1> = R([vaddq_u32(x1[0], t14[0])]);
	let t16 = words1(t15);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t16[j] as usize * 1));
	let t17 = splat(20u32);
	let t18: R<1> = R([vaddq_u32(x1[0], t17[0])]);
	let t19 = splat(x4);
	let t20 = words1(t18);
	stj_u32(live, t19, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	let t21 = splat(24u32);
	let t22: R<1> = R([vaddq_u32(x1[0], t21[0])]);
	let t23 = splat(x4);
	i2fda202160dbcb07(l, lid0, live, x0, t22, x2, t23, 8u32);
}


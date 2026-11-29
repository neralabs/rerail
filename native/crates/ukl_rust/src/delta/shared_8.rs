//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i83d9bf3407295086(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [[Z; 8]; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [[Z; 16]; 54];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), [Z; 8]);
	x22 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x21);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = add64(x23, splat64(1u64));
	let t6 = i1627590ea39c2a8c(l, lid0, live, x24);
	x25 = cat_w(lo(t6), [Z; 8]);
	x26 = sub64(splat64(63u64), x25);
	x27 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x26);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = add64(x28, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x21);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = sub64(x22, x30);
	x32 = add64(x21, x26);
	x33 = add64(x32, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x33);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, 3u64 as u32);
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = and_r(live, t25);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = i8b06bf4eea5a41e0(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = bic_r(live, t25);
	if any(&t27) {
		let t28 = add64(x0, x4);
		x48 = lda_u32(t28, t27);
		x10 = i22d747af56b4ed5e(l, lid0, t27, x0, x4, x5, x6);
		let t29 = splat(4u32);
		let t30 = ceq_r(x48, t29);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r]));
		let t31 = cne_r(x49, t24);
		let t32 = and_r(t31, t27);
		if any(&t32) {
			let t33 = add64(x0, x10);
			x12 = lda_u32(t33, t27);
			x13 = cat_w(lo(x12), [Z; 8]);
			let t34 = add64(x4, splat64(4u64));
			let t35 = add64(x0, t34);
			x14 = lda_u32(t35, t27);
			let t36 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t36[r]));
			let t37 = cne_r(x50, t24);
			let t38 = and_r(t37, t27);
			if any(&t38) {
				x51 = x13;
				x15 = x51;
			} else {
				let t39 = splat(18446744071562067968u64 as u32);
				let t40 = ceq_r(x14, t39);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
				let t41 = cne_r(x52, t24);
				let t42 = and_r(t41, t27);
				if any(&t42) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = add64(x4, x56);
					let t43 = add64(x0, x17);
					x57 = lda_u32(t43, t27);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					let mut t44 = t27;
					let mut t45 = [Z; 8];
					loop {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t44 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t44[r], t45[r]), t46[r]));
						if !any(&t44) { break; }
						let mut t47 = [Z; 8];
						let t48 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t48[r]));
						let t49 = cne_r(x61, t24);
						let t50 = and_r(t44, t49);
						if any(&t50) {
							x62 = sub_r(x19, x18);
							x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))));
							x64 = add_r(x18, x63);
							x65 = cat_w(lo(x64), [Z; 8]);
							x66 = shl64(x65, 3u64 as u32);
							x67 = add64(x17, x66);
							let t51 = add64(x67, splat64(8u64));
							let t52 = add64(x0, t51);
							x68 = lda_u32(t52, t50);
							let t53 = cle_r(x68, x6);
							x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t53[r]));
							x70 = add_r(x64, t21);
							let t54 = cne_r(x69, t24);
							let mut t55 = [Z; 8];
							let t56 = and_r(t50, t54);
							let t57 = bic_r(t50, t54);
							{
								t55 = bsl_r(t56, x70, t55);
							}
							{
								t55 = bsl_r(t57, x18, t55);
							}
							x71 = t55;
							let t58 = cne_r(x69, t24);
							let mut t59 = [Z; 8];
							let t60 = and_r(t50, t58);
							let t61 = bic_r(t50, t58);
							{
								t59 = bsl_r(t60, x19, t59);
							}
							{
								t59 = bsl_r(t61, x64, t59);
							}
							x72 = t59;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t50, x73, x18);
							x19 = bsl_r(t50, x74, x19);
							t47 = orr_r(t47, t50);
						}
						let t62 = bic_r(t44, t49);
						if any(&t62) {
							x75 = x18;
							x20 = bsl_r(t62, x75, x20);
							t45 = orr_r(t45, t62);
						}
					}
					x76 = cat_w(lo(x20), [Z; 8]);
					x77 = shl64(x76, 3u64 as u32);
					x78 = add64(x17, x77);
					let t63 = add64(x78, splat64(4u64));
					let t64 = add64(x0, t63);
					x79 = lda_u32(t64, t27);
					x80 = cat_w(lo(x79), [Z; 8]);
					x81 = shl64(x80, 32u64 as u32);
					x82 = orr_r(x81, x13);
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t65 = add64(x0, x10);
			x86 = lda_u64(t65, t27);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = bsl_w(t27, x88, x9);
	}
	res = x9;
	return res;
}

/// `k0_term`.
#[inline(never)]
pub(super) unsafe fn i83f0d1400517514b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(x0b as usize as u64), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i068857783951e6bd(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7 = ceq_r(x4, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		loop {
			let t9 = words8(t8);
			for j in 0..32 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t10, 200);
			let t12 = iota(0u32);
			let t13 = words8(t12);
			stj_u64(t8, t11, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t13[j] as usize * 24));
			let t14 = cat_w(lo(x2), [Z; 8]);
			let t15 = words8(t12);
			stj_u64(t8, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 24));
			let t16 = i2cfca9fa281bc41a(l, lid0, t8, x0b, x0i, x2);
			let t17 = words8(t12);
			stj_u64(t8, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 24));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(24)));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(24)));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = add64(splat64((x6.as_mut_ptr() as *const u8) as usize as u64), t20);
			let t22 = cat_w(lo(t21), hi(t21));
			i7699cd3d2b62b791(l, lid0, t8, x1b, x1i, 3u32, t22);
			if !(0i32 != 0) { break; }
		}
	}
	let t23 = bic_r(live, t7);
	if any(&t23) {
		let t24 = splat(46u32);
		let t25 = ceq_r(x4, t24);
		let t26 = and_r(t23, t25);
		if any(&t26) {
			let t27 = i8ce4d4683db1c451(l, lid0, t26, x0b, x0i, x2);
			let t28 = [Z; 8];
			let t29 = ceq_r(t27, t28);
			let t30 = and_r(t26, t29);
			if any(&t30) {
				let mut t31 = t30;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t31, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
					res = bsl_r(t31, t28, res);
					live = bic_r(live, t31);
					t31 = and_r(t31, live);
					if any(&t31) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t31 = and_r(t31, t32);
					}
					if !any(&t31) { break; }
				}
			}
			let t33 = and_r(t26, live);
			if any(&t33) {
				loop {
					let t34 = words8(t33);
					for j in 0..32 { if t34[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t35 = ix_on(t33, t0);
					let t36 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t35, 200);
					let t37 = iota(0u32);
					let t38 = words8(t37);
					stj_u64(t33, t36, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t38[j] as usize * 24));
					let t39 = cat_w(lo(x2), [Z; 8]);
					let t40 = words8(t37);
					stj_u64(t33, t39, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t40[j] as usize * 24));
					let t41 = i8ce4d4683db1c451(l, lid0, t33, x0b, x0i, x2);
					let t42 = cat_w(lo(t41), [Z; 8]);
					let t43 = words8(t37);
					stj_u64(t33, t42, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t43[j] as usize * 24));
					let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t37[r], vdupq_n_u32(24)));
					let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t37[r], vdupq_n_u32(24)));
					let t46 = cat_w(lo(t44), lo(t45));
					let t47 = add64(splat64((x7.as_mut_ptr() as *const u8) as usize as u64), t46);
					let t48 = cat_w(lo(t47), hi(t47));
					i7699cd3d2b62b791(l, lid0, t33, x1b, x1i, 4u32, t48);
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t49 = bic_r(t23, t25);
		if any(&t49) {
			let t50 = splat(44u32);
			let t51 = ceq_r(x4, t50);
			let t52 = and_r(t49, t51);
			if any(&t52) {
				let t53 = i6df0c0e0e32fd8f5(l, lid0, t52, x0b, x0i, x2, &mut x5);
				let t54 = mvn_r(t53);
				let t55 = and_r(t52, t54);
				if any(&t55) {
					let mut t56 = t55;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t56, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t57 = splat(1u32);
						res = bsl_r(t56, t57, res);
						live = bic_r(live, t56);
						t56 = and_r(t56, live);
						if any(&t56) {
							let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t56 = and_r(t56, t58);
						}
						if !any(&t56) { break; }
					}
				}
				let t59 = and_r(t52, live);
				if any(&t59) {
					loop {
						let t60 = words8(t59);
						for j in 0..32 { if t60[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t61 = ix_on(t59, t0);
						let t62 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t61, 200);
						let t63 = iota(0u32);
						let t64 = words8(t63);
						stj_u64(t59, t62, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t64[j] as usize * 24));
						let t65 = cat_w(lo(x2), [Z; 8]);
						let t66 = words8(t63);
						stj_u64(t59, t65, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t66[j] as usize * 24));
						let t67 = words8(t63);
						stj_u64(t59, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t67[j] as usize * 24));
						let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t63[r], vdupq_n_u32(24)));
						let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t63[r], vdupq_n_u32(24)));
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t70);
						let t72 = cat_w(lo(t71), hi(t71));
						i7699cd3d2b62b791(l, lid0, t59, x1b, x1i, 5u32, t72);
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t73 = bic_r(t49, t51);
			if any(&t73) {
				let t74 = splat(43u32);
				let t75 = ceq_r(x4, t74);
				let t76 = and_r(t73, t75);
				if any(&t76) {
					loop {
						let t77 = words8(t76);
						for j in 0..32 { if t77[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t78 = ix_on(t76, t0);
						let t79 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t78, 200);
						let t80 = iota(0u32);
						let t81 = words8(t80);
						stj_u64(t76, t79, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 16));
						let t82 = cat_w(lo(x2), [Z; 8]);
						let t83 = words8(t80);
						stj_u64(t76, t82, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t83[j] as usize * 16));
						let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t80[r]));
						let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t80[r]));
						let t86 = cat_w(t84, t85);
						let t87 = add64(splat64((x9.as_mut_ptr() as *const u8) as usize as u64), t86);
						let t88 = cat_w(lo(t87), hi(t87));
						i7699cd3d2b62b791(l, lid0, t76, x1b, x1i, 6u32, t88);
						if !(0i32 != 0) { break; }
					}
				}
				let t89 = bic_r(t73, t75);
				if any(&t89) {
					let mut t90 = t89;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t90, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t91 = splat(2u32);
						res = bsl_r(t90, t91, res);
						live = bic_r(live, t90);
						t90 = and_r(t90, live);
						if any(&t90) {
							let t92 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t90 = and_r(t90, t92);
						}
						if !any(&t90) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t93 = splat(4294967295u32);
		res = bsl_r(live, t93, res);
		live = bic_r(live, live);
	}
	res
}

/// `drop_parts_drop_items_n`.
#[inline(always)]
pub(super) unsafe fn i83f6766475c279f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_unzigzag`.
#[inline(always)]
pub(super) unsafe fn i8415d552cf066f2e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = shr64(x0, 1u64 as u32);
	let t1 = splat(1u32);
	let t2 = and_r(lo(x0), t1);
	let t3 = sub64(splat64(0u64), cat_w(t2, [Z; 8]));
	res = eor_r(t0, t3);
	return res;
}

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn i846956a7de9a73a5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x3, mut x4, mut x5] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i394f468b676d9b28(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = [Z; 16];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = sub64(x1, splat64(1u64));
		let t6: [uint32x4_t; 16];
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[32 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i000d92a8786cb7a3(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i6c23d56ae90451b9(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i6c23d56ae90451b9(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = i4fa938e6f5a1f3f4(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = [Z; 8];
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = and_r(t18, t20);
		t15 = and_r(t15, t21);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = and_r(t22, t24);
			if !any(&t22) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = add64(x3, x4);
			let t30 = add64(t28, t29);
			let t31 = lda_u8(t30, t22);
			let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32))));
			let t33 = splat(255u32);
			let t34 = and_r(t32, t33);
			let t35 = cne_r(t31, t34);
			let t36 = orr_r(t25, t35);
			let t37 = and_r(t22, t36);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t22, live);
			let t40 = x9;
			x9 = x9.wrapping_add(1u32);
			let t41 = add64(x4, splat64(1u64));
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = and_r(t22, live);
		}
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t43 = [Z; 8];
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = and_r(t44, t45);
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_stats_items_inner`.
#[inline(never)]
pub(super) unsafe fn i8482e901e6a9d97a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i738fb6cb2101a5a8(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `state_owner`.
#[inline(never)]
pub(super) unsafe fn i84917fad0ec6b54e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = id98c1ebc14e880b5(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = and_r(t0, t8);
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = [Z; 8];
			let t12 = and_r(t9, t10);
			let t13 = bic_r(t9, t10);
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = bic_r(live, t9);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_word_at`.
#[inline(always)]
pub(super) unsafe fn i859f495cc828a1fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = add64(x0, x1);
	return res;
}

/// `k0_doc`.
#[inline(never)]
pub(super) unsafe fn i85f3b3c772456681(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x3);
	let t2 = splat(1u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x1, cat_w(t7, [Z; 8]));
	let t9 = lda_u64(t8, live);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = ia80f21088587b443(l, lid0, live, t11, t10);
	let t13 = mul_r(t0, x3);
	let t14 = splat(4u32);
	let t15 = add_r(t13, t14);
	let t16 = mul_r(t0, t15);
	let t17 = add_r(t5, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x1, cat_w(t18, [Z; 8]));
	let t20 = lda_u64(t19, live);
	let t21 = mul_r(t0, x3);
	let t22 = splat(2u32);
	let t23 = add_r(t21, t22);
	let t24 = mul_r(t0, t23);
	let t25 = add_r(t5, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(x1, cat_w(t26, [Z; 8]));
	let t28 = lda_u64(t27, live);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = splat64(arg0 as usize as u64);
	let t31 = ia80f21088587b443(l, lid0, live, t30, t29);
	let t32 = mul_r(t0, x3);
	let t33 = splat(6u32);
	let t34 = add_r(t32, t33);
	let t35 = mul_r(t0, t34);
	let t36 = add_r(t5, t35);
	let t37: [uint32x4_t; 8] = lo(t36);
	let t38 = add64(x1, cat_w(t37, [Z; 8]));
	let t39 = lda_u64(t38, live);
	let t40 = mul_r(t0, x3);
	let t41 = splat(3u32);
	let t42 = add_r(t40, t41);
	let t43 = mul_r(t0, t42);
	let t44 = add_r(t5, t43);
	let t45: [uint32x4_t; 8] = lo(t44);
	let t46 = add64(x1, cat_w(t45, [Z; 8]));
	let t47 = lda_u64(t46, live);
	let t48: [uint32x4_t; 8] = lo(t47);
	let t49 = splat64(arg0 as usize as u64);
	let t50 = ia80f21088587b443(l, lid0, live, t49, t48);
	let t51 = if4a2a18cf1e31747(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `intern_scan_inner`.
#[inline(never)]
pub(super) unsafe fn i86243e8897a9501c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x42, mut x43, mut x45, mut x46, mut x47, mut x56, mut x57, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [[Z; 8]; 29];
	let [mut x17, mut x22, mut x23, mut x24, mut x25, mut x30, mut x39, mut x40, mut x41, mut x44, mut x51, mut x52, mut x53, mut x54, mut x55] = [[Z; 16]; 15];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i1810beb08637554d(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ia80f21088587b443(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = i215c4c27d5178dbd(l, lid0, splat(u32::MAX), t19);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t21, t22);
	let t23 = addrs_w(x17, splat(u32::MAX));
	let t24 = iota(0u32);
	let t25 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	x18 = i5c34085571e1f6ec(l, lid0, splat(u32::MAX), t25);
	let t26 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	let t27 = splat(1u32);
	let t28 = sub_r(x18, t27);
	let t29 = i0dc5b2f76eaae707(l, lid0, splat(u32::MAX), t26, t28);
	let t30 = i431d8c9b44e87199(l, lid0, splat(u32::MAX), t29.as_ptr() as *const u8, 0u32);
	let t31 = ib66eae1df8d8b5f9(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, t29.as_ptr() as *const u8, 0u32, t30);
	let t32 = splat(4294967295u32);
	let t33 = ceq_r(t31, t32);
	let mut t34 = [Z; 8];
	let t35 = mvn_r(t33);
	{
		t34 = bsl_r(t33, x18, t34);
	}
	{
		t34 = bsl_r(t35, t0, t34);
	}
	x20 = t34;
	let t36 = splat(2u32);
	let t37 = add_r(x20, t36);
	let t38 = ic4ba0ba44d1f314f(l, lid0, splat(u32::MAX), x17);
	let t39 = mul_r(t36, t38);
	x21 = add_r(t37, t39);
	x22 = idf6a1afc47b8bfd1(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 0u32);
	x23 = idf6a1afc47b8bfd1(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 16u32);
	x24 = idf6a1afc47b8bfd1(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 24u32);
	let t40 = idf6a1afc47b8bfd1(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 48u32);
	let t41 = add64(t40, splat64(1u64));
	let t42 = splat(4u32);
	let (mut t43xl, mut t43xh, mut t43yl, mut t43yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
	vst1q_u32(t43xl.as_mut_ptr().add(0), t41[0]); vst1q_u32(t43xh.as_mut_ptr().add(0), t41[8]); vst1q_u32(t43yl.as_mut_ptr().add(0), t42[0]); vst1q_u32(t43yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(4), t41[1]); vst1q_u32(t43xh.as_mut_ptr().add(4), t41[9]); vst1q_u32(t43yl.as_mut_ptr().add(4), t42[1]); vst1q_u32(t43yh.as_mut_ptr().add(4), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(8), t41[2]); vst1q_u32(t43xh.as_mut_ptr().add(8), t41[10]); vst1q_u32(t43yl.as_mut_ptr().add(8), t42[2]); vst1q_u32(t43yh.as_mut_ptr().add(8), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(12), t41[3]); vst1q_u32(t43xh.as_mut_ptr().add(12), t41[11]); vst1q_u32(t43yl.as_mut_ptr().add(12), t42[3]); vst1q_u32(t43yh.as_mut_ptr().add(12), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(16), t41[4]); vst1q_u32(t43xh.as_mut_ptr().add(16), t41[12]); vst1q_u32(t43yl.as_mut_ptr().add(16), t42[4]); vst1q_u32(t43yh.as_mut_ptr().add(16), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(20), t41[5]); vst1q_u32(t43xh.as_mut_ptr().add(20), t41[13]); vst1q_u32(t43yl.as_mut_ptr().add(20), t42[5]); vst1q_u32(t43yh.as_mut_ptr().add(20), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(24), t41[6]); vst1q_u32(t43xh.as_mut_ptr().add(24), t41[14]); vst1q_u32(t43yl.as_mut_ptr().add(24), t42[6]); vst1q_u32(t43yh.as_mut_ptr().add(24), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(28), t41[7]); vst1q_u32(t43xh.as_mut_ptr().add(28), t41[15]); vst1q_u32(t43yl.as_mut_ptr().add(28), t42[7]); vst1q_u32(t43yh.as_mut_ptr().add(28), Z);
	for j in 0..32 { let q = (((t43xh[j] as u64) << 32 | t43xl[j] as u64) as u64).checked_div(((t43yh[j] as u64) << 32 | t43yl[j] as u64) as u64).unwrap_or(0) as u64; t43xl[j] = q as u32; t43xh[j] = (q >> 32) as u32; }
	let t44: [uint32x4_t; 8] = [vld1q_u32(t43xl.as_ptr().add(0)), vld1q_u32(t43xl.as_ptr().add(4)), vld1q_u32(t43xl.as_ptr().add(8)), vld1q_u32(t43xl.as_ptr().add(12)), vld1q_u32(t43xl.as_ptr().add(16)), vld1q_u32(t43xl.as_ptr().add(20)), vld1q_u32(t43xl.as_ptr().add(24)), vld1q_u32(t43xl.as_ptr().add(28))];
	let t45: [uint32x4_t; 8] = [vld1q_u32(t43xh.as_ptr().add(0)), vld1q_u32(t43xh.as_ptr().add(4)), vld1q_u32(t43xh.as_ptr().add(8)), vld1q_u32(t43xh.as_ptr().add(12)), vld1q_u32(t43xh.as_ptr().add(16)), vld1q_u32(t43xh.as_ptr().add(20)), vld1q_u32(t43xh.as_ptr().add(24)), vld1q_u32(t43xh.as_ptr().add(28))];
	let t46 = cat_w(t44, t45);
	x25 = mul64(t46, splat64(3u64));
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x27);
		let t49 = clt_r(t48, x21);
		t47 = and_r(t47, t49);
		if !any(&t47) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_28 = t32;
		let t50 = iota(x28);
		let t51 = clt_r(t50, x21);
		let t52 = and_r(t47, t51);
		if any(&t52) {
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168)));
			let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168)));
			let t55 = cat_w(lo(t53), lo(t54));
			let t56 = add64(splat64((t16.as_ptr() as *const u8) as usize as u64), t55);
			let t57 = cat_w(lo(t56), hi(t56));
			let t58 = if262b04c4a94a4b2(l, lid0, t52, t57, x17, x20, t50);
			let t59 = ix_on(t52, t24);
			let t60 = ld_u32((t58.as_ptr() as *const u8) as *const u8, t59, 32);
			x29_0 = bsl_r(t52, t60, x29_0);
			let t61 = ix_on(t52, t24);
			let t62 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 32);
			x29_4 = bsl_r(t52, t62, x29_4);
			let t63 = ix_on(t52, t24);
			let t64 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(8) as *const u8, t63, 32);
			x29_8 = bsl_r(t52, t64, x29_8);
			let t65 = ix_on(t52, t24);
			let t66 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(12) as *const u8, t65, 32);
			x29_12 = bsl_r(t52, t66, x29_12);
			let t67 = ix_on(t52, t24);
			let t68 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(16) as *const u8, t67, 32);
			x29_16 = bsl_r(t52, t68, x29_16);
			let t69 = ix_on(t52, t24);
			let t70 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(20) as *const u8, t69, 32);
			x29_20 = bsl_r(t52, t70, x29_20);
			let t71 = ix_on(t52, t24);
			let t72 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(24) as *const u8, t71, 32);
			let t73 = tst_r(t72, t72);
			x29_24 = bsl_r(t52, t73, x29_24);
			let t74 = ix_on(t52, t24);
			let t75 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(25) as *const u8, t74, 32);
			let t76 = tst_r(t75, t75);
			x29_25 = bsl_r(t52, t76, x29_25);
			let t77 = ix_on(t52, t24);
			let t78 = ld_u16((t58.as_ptr() as *const u8).wrapping_add(26) as *const u8, t77, 32);
			x29_26 = bsl_r(t52, t78, x29_26);
			let t79 = ix_on(t52, t24);
			let t80 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(28) as *const u8, t79, 32);
			x29_28 = bsl_r(t52, t80, x29_28);
		}
		let mut t81 = [Z; 16];
		let t82 = and_r(t47, x29_24);
		let t83 = bic_r(t47, x29_24);
		if any(&t82) {
			let mut t84 = [[0u8; 32]; 32];
			let t85 = words8(x29_0);
			let t86 = words8(x29_4);
			let t87 = words8(x29_8);
			let t88 = words8(x29_12);
			let t89 = words8(x29_16);
			let t90 = words8(x29_20);
			let t91 = words8(x29_24);
			let t92 = words8(x29_25);
			let t93 = words8(x29_26);
			let t94 = words8(x29_28);
			for j in 0..32 { (t84[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t85[j]); (t84[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t86[j]); (t84[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t87[j]); (t84[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t88[j]); (t84[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t89[j]); (t84[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t90[j]); (t84[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t91[j] != 0); (t84[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t92[j] != 0); (t84[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t93[j] as u16); (t84[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
			let t95: [uint32x4_t; 16];
			let t96 = bits(&t82);
			if t96.count_ones() <= 2 {
				let mut t97 = [0u32; 64];
				let mut t98 = t96;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99: *const u8 = ((t84.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t100 = i60abb560110f36ba(l, lid0, splat(u32::MAX), t99);
					t97[j] = vgetq_lane_u32::<0>(t100[0]);
					t97[32 + j] = vgetq_lane_u32::<0>(t100[8]);
				}
				t95 = regs16(t97);
			} else {
				t95 = i0748bb7f8d7fa7f9(l, lid0, t82, t84.as_ptr() as *const u8, 0u32);
			}
			t81 = bsl_w(t82, t95, t81);
		}
		{
			let t101 = splat64(0u64);
			t81 = bsl_w(t83, t101, t81);
		}
		x30 = t81;
		let mut t102 = [Z; 8];
		let t103 = and_r(t47, x29_24);
		let t104 = bic_r(t47, x29_24);
		if any(&t103) {
			let mut t105 = [[0u8; 32]; 32];
			let t106 = words8(x29_0);
			let t107 = words8(x29_4);
			let t108 = words8(x29_8);
			let t109 = words8(x29_12);
			let t110 = words8(x29_16);
			let t111 = words8(x29_20);
			let t112 = words8(x29_24);
			let t113 = words8(x29_25);
			let t114 = words8(x29_26);
			let t115 = words8(x29_28);
			for j in 0..32 { (t105[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t106[j]); (t105[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t107[j]); (t105[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t108[j]); (t105[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t109[j]); (t105[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t110[j]); (t105[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t111[j]); (t105[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t112[j] != 0); (t105[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t113[j] != 0); (t105[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t114[j] as u16); (t105[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t115[j]); }
			let t116: [uint32x4_t; 8];
			let t117 = bits(&t103);
			if t117.count_ones() <= 2 {
				let t118 = words16(x30);
				let mut t119 = [0u32; 32];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t122: *const u8 = ((t105.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t123 = splat64((t118[32 + j] as u64) << 32 | t118[j] as u64);
					let t124 = i8178b2aa54d490f7(l, lid0, splat(u32::MAX), t121, t122, t123);
					t119[j] = vgetq_lane_u32::<0>(t124[0]);
				}
				t116 = regs8(t119);
			} else {
				t116 = i6f823dffac607d29(l, lid0, t103, t20.as_ptr() as *const u8, 0u32, t105.as_ptr() as *const u8, 0u32, x30);
			}
			t102 = bsl_r(t103, t116, t102);
		}
		{
			t102 = bsl_r(t104, t32, t102);
		}
		x31 = t102;
		let t125 = and_r(x29_24, x29_25);
		let t126 = ceq_r(x31, t32);
		x32 = and_r(t125, t126);
		let mut t127 = [Z; 8];
		let t128 = and_r(t47, x32);
		let t129 = bic_r(t47, x32);
		{
			t127 = bsl_r(t128, t50, t127);
		}
		{
			t127 = bsl_r(t129, t32, t127);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t130 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t131 = 2u32 as usize;
			stj_u32(t47, t127, |j| t130.add(j * t131) as *mut u8);
		} else {
			let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t133 = words8(t132);
			stj_u32(t47, t127, |j| (arg8_x7 as *mut u32).add(t133[j] as usize) as *mut u8);
		}
		let t134: [uint32x4_t; 8] = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t135 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t136 = 2u32 as usize;
			stj_u32(t47, t134, |j| t135.add(j * t136) as *mut u8);
		} else {
			let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t138 = words8(t137);
			stj_u32(t47, t134, |j| (arg8_x7 as *mut u32).add(t138[j] as usize) as *mut u8);
		}
		i5fd0095a33e0e8fd(l, lid0, t47);
		x33 = t32;
		x34 = 0u32;
		let mut t139 = t47;
		loop {
			let t140 = iota(x9);
			let t141 = splat(x34);
			let t142 = cgt_r(t140, t141);
			let t143 = and_r(x32, t142);
			let t144 = ceq_r(x33, t32);
			let t145 = and_r(t143, t144);
			t139 = and_r(t139, t145);
			if !any(&t139) { break; }
			let mut t146 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t147: [uint32x4_t; 8] = lo(x30);
				let t148 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x34).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t146 = ceq_r(t148, t147);
			}
			let t149 = and_r(t139, t146);
			let mut t150: [uint32x4_t; 8] = t146;
			if any(&t149) {
				let t151: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t152: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168)));
				let t153: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168)));
				let t154 = cat_w(lo(t152), lo(t153));
				let t155 = add64(splat64((t16.as_ptr() as *const u8) as usize as u64), t154);
				let t156 = cat_w(lo(t155), hi(t155));
				let t157 = splat(t151);
				let t158 = if262b04c4a94a4b2(l, lid0, t149, t156, x17, x20, t157);
				let mut t159 = [[0u8; 32]; 32];
				let t160 = words8(x29_0);
				let t161 = words8(x29_4);
				let t162 = words8(x29_8);
				let t163 = words8(x29_12);
				let t164 = words8(x29_16);
				let t165 = words8(x29_20);
				let t166 = words8(x29_24);
				let t167 = words8(x29_25);
				let t168 = words8(x29_26);
				let t169 = words8(x29_28);
				for j in 0..32 { (t159[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t160[j]); (t159[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t161[j]); (t159[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t162[j]); (t159[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t163[j]); (t159[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t164[j]); (t159[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t165[j]); (t159[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t166[j] != 0); (t159[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t167[j] != 0); (t159[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t168[j] as u16); (t159[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t169[j]); }
				let t170 = i69820ae571640405(l, lid0, t149, t158.as_ptr() as *const u8, 0u32, t159.as_ptr() as *const u8, 0u32);
				t150 = bsl_r(t149, t170, t150);
			}
			let t171 = and_r(t139, t150);
			{
				let t172 = splat(x34);
				x33 = bsl_r(t171, t172, x33);
			}
			let t173 = and_r(t139, live);
			let t174 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		let t175 = ceq_r(x33, t32);
		x35 = and_r(x32, t175);
		let mut t176 = [Z; 8];
		let t177 = and_r(t47, x35);
		let t178 = bic_r(t47, x35);
		if any(&t177) {
			let mut t179 = [[0u8; 32]; 32];
			let t180 = words8(x29_0);
			let t181 = words8(x29_4);
			let t182 = words8(x29_8);
			let t183 = words8(x29_12);
			let t184 = words8(x29_16);
			let t185 = words8(x29_20);
			let t186 = words8(x29_24);
			let t187 = words8(x29_25);
			let t188 = words8(x29_26);
			let t189 = words8(x29_28);
			for j in 0..32 { (t179[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t180[j]); (t179[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t181[j]); (t179[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t182[j]); (t179[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t183[j]); (t179[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t184[j]); (t179[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t185[j]); (t179[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t186[j] != 0); (t179[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t187[j] != 0); (t179[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t188[j] as u16); (t179[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
			let t190: [uint32x4_t; 8];
			let t191 = bits(&t177);
			if t191.count_ones() <= 2 {
				let mut t192 = [0u32; 32];
				let mut t193 = t191;
				while t193 != 0 {
					let j = t193.trailing_zeros() as usize;
					t193 &= t193 - 1;
					let t194: *const u8 = ((t179.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t195 = i9131d89e70bcd014(l, lid0, splat(u32::MAX), t194);
					t192[j] = vgetq_lane_u32::<0>(t195[0]);
				}
				t190 = regs8(t192);
			} else {
				t190 = i060877bd0e4a1d13(l, lid0, t177, t179.as_ptr() as *const u8, 0u32);
			}
			t176 = bsl_r(t177, t190, t176);
		}
		{
			t176 = bsl_r(t178, t0, t176);
		}
		x36 = t176;
		let mut t196 = [Z; 8];
		let t197 = and_r(t47, x35);
		let t198 = bic_r(t47, x35);
		{
			t196 = bsl_r(t197, t27, t196);
		}
		{
			t196 = bsl_r(t198, t0, t196);
		}
		let t199 = i43d03b3b49b87f0f(l, lid0, t47, t196, x9, x10, arg8);
		let t200 = ix_on(t47, t24);
		x37_0 = ld_u32((t199.as_ptr() as *const u8) as *const u8, t200, 8);
		let t201 = i43d03b3b49b87f0f(l, lid0, t47, x36, x9, x10, arg8);
		let t202 = ix_on(t47, t24);
		x38_0 = ld_u32((t201.as_ptr() as *const u8) as *const u8, t202, 8);
		x39 = idf6a1afc47b8bfd1(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 32u32);
		x40 = idf6a1afc47b8bfd1(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 40u32);
		x41 = idf6a1afc47b8bfd1(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 56u32);
		let t203: [uint32x4_t; 8] = lo(x37_0);
		let t204 = add64(x39, cat_w(t203, [Z; 8]));
		let t205 = lt64(t204, x23);
		let t206 = and_r(x35, t205);
		let t207: [uint32x4_t; 8] = lo(x38_0);
		let t208 = add64(x40, cat_w(t207, [Z; 8]));
		let t209: [uint32x4_t; 8] = lo(x36);
		let t210 = add64(t208, cat_w(t209, [Z; 8]));
		let t211 = ge64(x24, t210);
		let t212 = and_r(t206, t211);
		let t213: [uint32x4_t; 8] = lo(x37_0);
		let t214 = add64(x41, cat_w(t213, [Z; 8]));
		let t215 = lt64(t214, x25);
		x42 = and_r(t212, t215);
		x43 = t32;
		let t216 = and_r(t47, x42);
		if any(&t216) {
			let t217 = i394f468b676d9b28(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 88u32, 1u32);
			let t218 = add64(t217, x40);
			let t219: [uint32x4_t; 8] = lo(x38_0);
			x44 = add64(t218, cat_w(t219, [Z; 8]));
			x45 = x29_8;
			let mut t220 = t216;
			loop {
				let mut t221 = [[0u8; 32]; 32];
				let t222 = words8(x29_0);
				let t223 = words8(x29_4);
				let t224 = words8(x29_8);
				let t225 = words8(x29_12);
				let t226 = words8(x29_16);
				let t227 = words8(x29_20);
				let t228 = words8(x29_24);
				let t229 = words8(x29_25);
				let t230 = words8(x29_26);
				let t231 = words8(x29_28);
				for j in 0..32 { (t221[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t222[j]); (t221[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t223[j]); (t221[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t224[j]); (t221[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t225[j]); (t221[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t226[j]); (t221[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t227[j]); (t221[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t228[j] != 0); (t221[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t229[j] != 0); (t221[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t230[j] as u16); (t221[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t231[j]); }
				let t232 = t221.as_ptr() as *const u8;
				let t233 = i4fa938e6f5a1f3f4(l, lid0, t220, t232, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t220, t233, x47);
				let t234 = cne_r(t233, t0);
				let t235 = cne_r(x47, t32);
				let t236 = and_r(t234, t235);
				t220 = and_r(t220, t236);
				if !any(&t220) { break; }
				x48 = 0u32;
				let mut t237 = t220;
				loop {
					let t238 = splat(x48);
					let t239 = clt_r(t238, x47);
					t237 = and_r(t237, t239);
					if !any(&t237) { break; }
					let t240: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x48) & 31) as i32))));
					let t241: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t240[r], vdupq_n_u32(255)));
					let t242 = ix_on(t237, t24);
					let t243 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t242, 16);
					let t244 = add64(x44, splat64(1u64));
					let t245 = x44;
					x44 = bsl_w(t237, t244, x44);
					let t246 = add64(t243, t245);
					sta_u8(t246, t237, t241);
					let t247 = and_r(t237, live);
					let t248 = x48;
					x48 = x48.wrapping_add(1u32);
				}
			}
			let t249: [uint32x4_t; 8] = lo(x38_0);
			let t250 = add64(x40, cat_w(t249, [Z; 8]));
			let t251: [uint32x4_t; 8] = lo(x36);
			let t252 = add64(t250, cat_w(t251, [Z; 8]));
			let t253 = ix_on(t216, t24);
			let t254 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t253, 16);
			let t255 = i394f468b676d9b28(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 64u32, 8u32);
			let t256: [uint32x4_t; 8] = lo(x37_0);
			let t257 = add64(x39, cat_w(t256, [Z; 8]));
			let t258 = mul64(splat64(8u64), t257);
			let t259 = add64(t255, t258);
			let t260 = add64(t254, t259);
			sta_u64(t260, t216, t252);
			let t261 = ix_on(t216, t24);
			let t262 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t261, 16);
			let t263 = i394f468b676d9b28(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
			let t264: [uint32x4_t; 8] = lo(x37_0);
			let t265 = add64(x39, cat_w(t264, [Z; 8]));
			let t266 = mul64(splat64(8u64), t265);
			let t267 = add64(t263, t266);
			let t268 = add64(t262, t267);
			sta_u64(t268, t216, x30);
			let t269 = add64(x22, x39);
			let t270: [uint32x4_t; 8] = lo(x37_0);
			let t271 = add64(t269, cat_w(t270, [Z; 8]));
			let t272: [uint32x4_t; 8] = lo(t271);
			x43 = bsl_r(t216, t272, x43);
		}
		let t273 = (x26 as *mut u32).add(x9 as usize);
		if all(&t47) {
			vst1q_u32(t273.add(0), x43[0]);
			vst1q_u32(t273.add(4), x43[1]);
			vst1q_u32(t273.add(8), x43[2]);
			vst1q_u32(t273.add(12), x43[3]);
			vst1q_u32(t273.add(16), x43[4]);
			vst1q_u32(t273.add(20), x43[5]);
			vst1q_u32(t273.add(24), x43[6]);
			vst1q_u32(t273.add(28), x43[7]);
		} else {
			stj_u32(t47, x43, |j| t273.add(j) as *mut u8);
		}
		let mut t274 = [Z; 8];
		let t275 = and_r(t47, x42);
		let t276 = bic_r(t47, x42);
		{
			t274 = bsl_r(t275, t27, t274);
		}
		{
			t274 = bsl_r(t276, t0, t274);
		}
		x49 = ia79d546f711e5d39(l, lid0, t47, t274, x9, x10, arg8);
		let mut t277 = [Z; 8];
		let t278 = and_r(t47, x42);
		let t279 = bic_r(t47, x42);
		{
			t277 = bsl_r(t278, x36, t277);
		}
		{
			t277 = bsl_r(t279, t0, t277);
		}
		x50 = ia79d546f711e5d39(l, lid0, t47, t277, x9, x10, arg8);
		ib94e29d335e87dd6(l, lid0, t47);
		let t280 = iota(x9);
		let t281 = ceq_r(t280, t0);
		let t282 = splat(if x49 > 0u32 { u32::MAX } else { 0 });
		let t283 = and_r(t281, t282);
		let t284 = and_r(t47, t283);
		if any(&t284) {
			x51 = i394f468b676d9b28(l, lid0, t284, t20.as_ptr() as *const u8, 0u32, 80u32, 8u32);
			x52 = idf6a1afc47b8bfd1(l, lid0, t284, t20.as_ptr() as *const u8, 0u32, 48u32);
			x53 = x39;
			let mut t285 = t284;
			loop {
				let t286 = add64(x39, splat64(x49 as u64));
				let t287 = lt64(x53, t286);
				t285 = and_r(t285, t287);
				if !any(&t285) { break; }
				let t288 = ix_on(t285, t24);
				let t289 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t288, 16);
				let t290 = i394f468b676d9b28(l, lid0, t285, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
				let t291 = mul64(splat64(8u64), x53);
				let t292 = add64(t290, t291);
				let t293 = add64(t289, t292);
				x54 = lda_u64(t293, t285);
				x55 = and_r(x54, x52);
				loop {
					let t294 = ix_on(t285, t24);
					let t295 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t294, 16);
					let t296 = mul64(splat64(8u64), x55);
					let t297 = add64(x51, t296);
					let t298 = add64(t295, t297);
					let t299 = lda_u64(t298, t285);
					let t300 = ne64(t299, splat64(0u64));
					let t301 = and_r(t300, t285);
					if !any(&t301) { break; }
					let t302 = add64(x55, splat64(1u64));
					x55 = and_r(t302, x52);
				}
				let t303 = and_r(x54, splat64(18446744069414584320u64));
				let t304 = add64(x22, x53);
				let t305 = add64(t304, splat64(1u64));
				let t306 = orr_r(t303, t305);
				let t307 = ix_on(t285, t24);
				let t308 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t307, 16);
				let t309 = mul64(splat64(8u64), x55);
				let t310 = add64(x51, t309);
				let t311 = add64(t308, t310);
				sta_u64(t311, t285, t306);
				let t312 = and_r(t285, live);
				let t313 = add64(x53, splat64(1u64));
				let t314 = x53;
				x53 = bsl_w(t312, t313, x53);
			}
			let t315 = add64(x41, splat64(x49 as u64));
			let t316 = ix_on(t284, t24);
			let t317 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t316, 16);
			let t318 = ix_on(t284, t24);
			let t319 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t318, 16);
			let t320 = add64(t319, splat64(56u64));
			let t321 = add64(t317, t320);
			sta_u64(t321, t284, t315);
			let t322 = add64(x40, splat64(x50 as u64));
			let t323 = ix_on(t284, t24);
			let t324 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t323, 16);
			let t325 = ix_on(t284, t24);
			let t326 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t325, 16);
			let t327 = add64(t326, splat64(40u64));
			let t328 = add64(t324, t327);
			sta_u64(t328, t284, t322);
			let t329 = add64(x39, splat64(x49 as u64));
			let t330 = ix_on(t284, t24);
			let t331 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t330, 16);
			let t332 = ix_on(t284, t24);
			let t333 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t332, 16);
			let t334 = add64(t333, splat64(32u64));
			let t335 = add64(t331, t334);
			sta_u64(t335, t284, t329);
		}
		ib94e29d335e87dd6(l, lid0, t47);
		let t336 = cne_r(x29_28, t32);
		let t337 = and_r(x29_24, t336);
		let t338 = and_r(t47, t337);
		if any(&t338) {
			x56 = x31;
			let t339 = mvn_r(x29_25);
			let t340 = ceq_r(x31, t32);
			let t341 = and_r(t339, t340);
			let t342 = and_r(t338, t341);
			if any(&t342) {
				let mut t343 = [[0u8; 32]; 32];
				let t344 = words8(x29_0);
				let t345 = words8(x29_4);
				let t346 = words8(x29_8);
				let t347 = words8(x29_12);
				let t348 = words8(x29_16);
				let t349 = words8(x29_20);
				let t350 = words8(x29_24);
				let t351 = words8(x29_25);
				let t352 = words8(x29_26);
				let t353 = words8(x29_28);
				for j in 0..32 { (t343[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t344[j]); (t343[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t345[j]); (t343[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t346[j]); (t343[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t347[j]); (t343[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t348[j]); (t343[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t349[j]); (t343[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t350[j] != 0); (t343[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t351[j] != 0); (t343[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t352[j] as u16); (t343[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t353[j]); }
				x57 = i6f823dffac607d29(l, lid0, t342, t20.as_ptr() as *const u8, 0u32, t343.as_ptr() as *const u8, 0u32, x30);
				let t354 = cne_r(x57, t32);
				let t355 = add64(x22, x39);
				let t356: [uint32x4_t; 8] = lo(x37_0);
				let t357 = add64(t355, cat_w(t356, [Z; 8]));
				let t358: [uint32x4_t; 8] = lo(x57);
				let t359 = lt64(cat_w(t358, [Z; 8]), t357);
				let t360 = and_r(t354, t359);
				let mut t361 = [Z; 8];
				let t362 = and_r(t342, t360);
				let t363 = bic_r(t342, t360);
				{
					t361 = bsl_r(t362, x57, t361);
				}
				{
					t361 = bsl_r(t363, t0, t361);
				}
				x56 = bsl_r(t342, t361, x56);
			}
			let t364 = bic_r(t338, t341);
			if any(&t364) {
				let t365 = and_r(t364, x35);
				{
					x56 = bsl_r(t365, x43, x56);
				}
				let t366 = bic_r(t364, x35);
				if any(&t366) {
					let t367 = and_r(t366, x32);
					if any(&t367) {
						let t368 = ix_on(t367, x33);
						let t369 = x26 as *const u32;
						let mut t370 = [Z; 8];
						let t371 = words8(t368);
						t370 = ldj_u32(|j| t369.add(t371[j] as usize) as *const u8);
						x56 = bsl_r(t367, t370, x56);
					}
				}
			}
			let t372: [uint32x4_t; 8] = lo(x29_28);
			let t373 = add64(x17, cat_w(t372, [Z; 8]));
			sta_u32(t373, t338, x56);
		}
		i5fd0095a33e0e8fd(l, lid0, t47);
		let t374 = and_r(t47, live);
		x27 = x27.wrapping_add(x10);
	}
}

/// `runs_claim`.
#[inline(never)]
pub(super) unsafe fn i882a38ad4f27d9df(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(336u64));
	x3 = i009263f3636abd44(l, lid0, live, t1, x1);
	let t2 = add_r(x3, x1);
	let t3 = cgt_r(t2, x2);
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = add64(x0, splat64(340u64));
		let t6 = add_r(x3, x1);
		let t7 = cgt_r(x3, x2);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = sub_r(t6, t8);
		let t12 = i009263f3636abd44(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = bic_r(live, live);
	}
	res
}

/// `ix_rank`.
#[inline(never)]
pub(super) unsafe fn i88af68a0e8497f0b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(!63u32);
	x3 = and_r(x2, t0);
	let t1 = splat(64u32);
	let t2 = add_r(x3, t1);
	let t3 = clt_r(t2, x1);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = add_r(x3, t1);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = and_r(t8, t9);
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = and_r(t8, t10);
		let mut t12: [uint32x4_t; 8] = t10;
		if any(&t11) {
			let t13 = ie205e8dc2e30352b(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = [Z; 8];
		let t15 = and_r(t8, t12);
		let t16 = bic_r(t8, t12);
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = [Z; 8];
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = add_r(x5, t14);
		x5 = bsl_r(t8, t19, x5);
		let t20 = and_r(t8, live);
		let t21 = splat(1u32);
		let t22 = add_r(x6, t21);
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `one_chunk`.
#[inline(never)]
pub(super) unsafe fn i896e9f0a5f99fba1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0 = splat(1u32);
		let t1 = cgt_r(x0, t0);
		let mut t2 = [Z; 8];
		let t3 = and_r(live, t1);
		let t4 = bic_r(live, t1);
		{
			t2 = bsl_r(t3, x0, t2);
		}
		{
			t2 = bsl_r(t4, t0, t2);
		}
		let t5 = splat(1u32.wrapping_shl(x1 as u32));
		let t6 = clt_r(t5, t2);
		let t7 = and_r(t6, live);
		if !any(&t7) { break; }
		let t8 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t9: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t9 = x1.wrapping_add(2u32);
	} else {
		t9 = 4u32;
	}
	res = t9;
	return res;
}

/// `ukl_atomic_add_at`.
#[inline(always)]
pub(super) unsafe fn i89b03f22fd0297ac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i859f495cc828a1fd(l, lid0, live, x0, x1);
	let t1 = splat(x2);
	res = i009263f3636abd44(l, lid0, live, t0, t1);
	return res;
}

/// `consolidate_sort_items_n`.
#[inline(never)]
pub(super) unsafe fn i8a697ce62768f014(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = i3bbee7cf94eadfa5(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `stat_max`.
#[inline(always)]
pub(super) unsafe fn i8ade7bc3d5575d9c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10)));
	let t1 = splat(1u32);
	let t2 = add_r(t0, t1);
	let t3 = splat(24u32);
	res = mul_r(t3, t2);
	return res;
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i8b06bf4eea5a41e0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x28: u64 = 0;
	let mut x32: u64 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x85: u64 = 0;
	let mut x89: u64 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x140: u64 = 0;
	let mut x144: u64 = 0;
	let mut x182: u64 = 0;
	let mut x186: u64 = 0;
	let mut x234: u64 = 0;
	let mut x238: u64 = 0;
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [[Z; 8]; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [[Z; 16]; 217];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = [Z; 8];
	x4 = t1;
	x5 = t0;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t0;
	x14 = t0;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t0;
	x19 = t0;
	x20 = t0;
	x21 = t0;
	x22 = t0;
	x23 = t0;
	x24 = t0;
	x25 = t0;
	x26 = t0;
	x3 = x1;
	x4 = x2;
	x5 = cat_w(lo(x4), [Z; 8]);
	let t2 = add64(x0, x3);
	x6 = lda_u32(t2, live);
	let t3 = add64(x3, splat64(4u64));
	let t4 = add64(x0, t3);
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), [Z; 8]);
	let t5 = add64(x3, splat64(24u64));
	let t6 = add64(x0, t5);
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x7);
	let t8 = splat(63u32);
	let t9 = and_r(t7, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = add64(x29, splat64(18446744073709551615u64));
	let t11 = ge64(x7, splat64(64u64));
	x31 = core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r]));
	x32 = 18446744073709551615u64;
	let t12 = splat(0i32 as u32);
	let t13 = cne_r(x31, t12);
	let mut t14 = [Z; 16];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t19 = cne_r(x33, t12);
	let t20 = and_r(live, t19);
	if any(&t20) {
		x34 = x8;
		x10 = bsl_w(t20, x34, x10);
	}
	let t21 = bic_r(live, t19);
	if any(&t21) {
		let t22 = add64(x3, splat64(48u64));
		let t23 = add64(x0, t22);
		x35 = lda_u32(t23, t21);
		x36 = sx64(x35);
		x37 = add64(x3, splat64(48u64));
		x38 = and_r(x37, splat64(18446744073709551608u64));
		x39 = mul64(x36, splat64(8u64));
		x11 = add64(x38, x39);
		let t24 = splat(1u32);
		let t25 = ceq_r(x6, t24);
		x40 = core::array::from_fn(|r| vshrq_n_u32::<31>(t25[r]));
		let t26 = cne_r(x40, t12);
		let t27 = and_r(t21, t26);
		if any(&t27) {
			x41 = mul64(x5, x7);
			x42 = shr64(x41, 6u64 as u32);
			let t28 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t28), [Z; 8]);
			x44 = shl64(x42, 3u64 as u32);
			x45 = add64(x11, x44);
			let t29 = add64(x0, x45);
			x46 = lda_u64(t29, t27);
			let t30 = add64(x45, splat64(8u64));
			let t31 = add64(x0, t30);
			x47 = lda_u64(t31, t27);
			let t32: [uint32x4_t; 8] = lo(x43);
			let t33 = and_r(t32, t8);
			let t34: [uint32x4_t; 8] = lo(t33);
			x48 = shrv64(x46, t34);
			x49 = shl64(x47, 1u64 as u32);
			x50 = sub64(splat64(63u64), x43);
			let t35: [uint32x4_t; 8] = lo(x50);
			let t36 = and_r(t35, t8);
			let t37: [uint32x4_t; 8] = lo(t36);
			x51 = shlv64(x49, t37);
			x52 = orr_r(x48, x51);
			x53 = and_r(x52, x9);
			x54 = add64(x8, x53);
			x55 = x54;
			x12 = bsl_w(t27, x55, x12);
		}
		let t38 = bic_r(t21, t26);
		if any(&t38) {
			let t39 = splat(3u32);
			let t40 = ceq_r(x6, t39);
			x56 = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
			let t41 = cne_r(x56, t12);
			let t42 = and_r(t38, t41);
			if any(&t42) {
				let t43 = add64(x3, splat64(32u64));
				let t44 = add64(x0, t43);
				x57 = lda_u64(t44, t42);
				let t45 = add64(x3, splat64(40u64));
				let t46 = add64(x0, t45);
				x14 = lda_u64(t46, t42);
				x58 = sar64(x57, 16i64 as u32);
				let t47 = splat(65535u32);
				let t48 = and_r(lo(x57), t47);
				x59 = cat_w(lo(t48), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, 16u64 as u32);
				x15 = add64(x60, x62);
				let t49 = eq64(x7, splat64(0u64));
				x63 = core::array::from_fn(|r| vshrq_n_u32::<31>(t49[r]));
				x16 = mul64(x5, x7);
				let t50 = cne_r(x63, t12);
				let t51 = and_r(t42, t50);
				{
					x64 = 0u64;
					x65 = x64;
					let t52 = splat64(x65);
					x17 = bsl_w(t51, t52, x17);
				}
				let t53 = bic_r(t42, t50);
				{
					x66 = shr64(x16, 6u64 as u32);
					let t54 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t54), [Z; 8]);
					x68 = shl64(x66, 3u64 as u32);
					x69 = add64(x11, x68);
					let t55 = add64(x0, x69);
					x70 = lda_u64(t55, t53);
					let t56 = add64(x69, splat64(8u64));
					let t57 = add64(x0, t56);
					x71 = lda_u64(t57, t53);
					let t58: [uint32x4_t; 8] = lo(x67);
					let t59 = and_r(t58, t8);
					let t60: [uint32x4_t; 8] = lo(t59);
					x72 = shrv64(x70, t60);
					x73 = shl64(x71, 1u64 as u32);
					x74 = sub64(splat64(63u64), x67);
					let t61: [uint32x4_t; 8] = lo(x74);
					let t62 = and_r(t61, t8);
					let t63: [uint32x4_t; 8] = lo(t62);
					x75 = shlv64(x73, t63);
					x76 = orr_r(x72, x75);
					x77 = and_r(x76, x9);
					x78 = x77;
					x17 = bsl_w(t53, x78, x17);
				}
				x79 = add64(x8, x15);
				x80 = add64(x79, x14);
				x81 = add64(x80, x17);
				x82 = x81;
				x13 = bsl_w(t42, x82, x13);
			}
			let t64 = bic_r(t38, t41);
			if any(&t64) {
				let t65 = splat(2u32);
				let t66 = ceq_r(x6, t65);
				x83 = core::array::from_fn(|r| vshrq_n_u32::<31>(t66[r]));
				let t67 = cne_r(x83, t12);
				let t68 = and_r(t64, t67);
				if any(&t68) {
					let t69 = add64(x3, splat64(12u64));
					let t70 = add64(x0, t69);
					x84 = lda_u32(t70, t68);
					x19 = cat_w(lo(x84), [Z; 8]);
					x85 = 1u64;
					let t71: [uint32x4_t; 8] = lo(x19);
					let t72 = and_r(t71, t8);
					let t73: [uint32x4_t; 8] = lo(t72);
					x86 = shlv64(splat64(x85), t73);
					x87 = add64(x86, splat64(18446744073709551615u64));
					let t74 = ge64(x19, splat64(64u64));
					x88 = core::array::from_fn(|r| vshrq_n_u32::<31>(t74[r]));
					x89 = 18446744073709551615u64;
					let t75 = cne_r(x88, t12);
					let mut t76 = [Z; 16];
					let t77 = and_r(t68, t75);
					let t78 = bic_r(t68, t75);
					{
						let t79 = splat64(x89);
						t76 = bsl_w(t77, t79, t76);
					}
					{
						t76 = bsl_w(t78, x87, t76);
					}
					x20 = t76;
					let t80 = add64(x3, splat64(16u64));
					let t81 = add64(x0, t80);
					x90 = lda_u32(t81, t68);
					x91 = cat_w(lo(x90), [Z; 8]);
					let t82 = add64(x3, splat64(56u64));
					let t83 = add64(x0, t82);
					x92 = lda_u32(t83, t68);
					x93 = sx64(x92);
					x94 = add64(x3, splat64(56u64));
					x95 = and_r(x94, splat64(18446744073709551608u64));
					x96 = mul64(x93, splat64(8u64));
					x21 = add64(x95, x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					let mut t84 = t68;
					let mut t85 = [Z; 8];
					loop {
						let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t84 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t84[r], t85[r]), t86[r]));
						if !any(&t84) { break; }
						let mut t87 = [Z; 8];
						x25 = sub64(x23, x22);
						let t88 = lt64(splat64(1u64), x25);
						x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t88[r]));
						let t89 = cne_r(x100, t12);
						let t90 = and_r(t84, t89);
						if any(&t90) {
							x101 = shr64(x25, 1u64 as u32);
							x102 = add64(x22, x101);
							x103 = mul64(x102, x19);
							x104 = shr64(x103, 6u64 as u32);
							let t91 = and_r(lo(x103), t8);
							x105 = cat_w(lo(t91), [Z; 8]);
							x106 = shl64(x104, 3u64 as u32);
							x107 = add64(x21, x106);
							let t92 = add64(x0, x107);
							x108 = lda_u64(t92, t90);
							let t93 = add64(x107, splat64(8u64));
							let t94 = add64(x0, t93);
							x109 = lda_u64(t94, t90);
							let t95: [uint32x4_t; 8] = lo(x105);
							let t96 = and_r(t95, t8);
							let t97: [uint32x4_t; 8] = lo(t96);
							x110 = shrv64(x108, t97);
							x111 = shl64(x109, 1u64 as u32);
							x112 = sub64(splat64(63u64), x105);
							let t98: [uint32x4_t; 8] = lo(x112);
							let t99 = and_r(t98, t8);
							let t100: [uint32x4_t; 8] = lo(t99);
							x113 = shlv64(x111, t100);
							x114 = orr_r(x110, x113);
							x115 = and_r(x114, x20);
							let t101 = ge64(x5, x115);
							x116 = core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r]));
							let t102 = cne_r(x116, t12);
							let mut t103 = [Z; 16];
							let t104 = and_r(t90, t102);
							let t105 = bic_r(t90, t102);
							{
								t103 = bsl_w(t104, x102, t103);
							}
							{
								t103 = bsl_w(t105, x22, t103);
							}
							x117 = t103;
							let t106 = cne_r(x116, t12);
							let mut t107 = [Z; 16];
							let t108 = and_r(t90, t106);
							let t109 = bic_r(t90, t106);
							{
								t107 = bsl_w(t108, x23, t107);
							}
							{
								t107 = bsl_w(t109, x102, t107);
							}
							x118 = t107;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w(t90, x119, x22);
							x23 = bsl_w(t90, x120, x23);
							t87 = orr_r(t87, t90);
						}
						let t110 = bic_r(t84, t89);
						if any(&t110) {
							x121 = x22;
							x24 = bsl_w(t110, x121, x24);
							t85 = orr_r(t85, t110);
						}
					}
					x122 = mul64(x24, x7);
					x123 = shr64(x122, 6u64 as u32);
					let t111 = and_r(lo(x122), t8);
					x124 = cat_w(lo(t111), [Z; 8]);
					x125 = shl64(x123, 3u64 as u32);
					x126 = add64(x11, x125);
					let t112 = add64(x0, x126);
					x127 = lda_u64(t112, t68);
					let t113 = add64(x126, splat64(8u64));
					let t114 = add64(x0, t113);
					x128 = lda_u64(t114, t68);
					let t115: [uint32x4_t; 8] = lo(x124);
					let t116 = and_r(t115, t8);
					let t117: [uint32x4_t; 8] = lo(t116);
					x129 = shrv64(x127, t117);
					x130 = shl64(x128, 1u64 as u32);
					x131 = sub64(splat64(63u64), x124);
					let t118: [uint32x4_t; 8] = lo(x131);
					let t119 = and_r(t118, t8);
					let t120: [uint32x4_t; 8] = lo(t119);
					x132 = shlv64(x130, t120);
					x133 = orr_r(x129, x132);
					x134 = and_r(x133, x9);
					x135 = add64(x8, x134);
					x136 = x135;
					x18 = bsl_w(t68, x136, x18);
				}
				let t121 = bic_r(t64, t67);
				if any(&t121) {
					let t122 = splat(5u32);
					let t123 = ceq_r(x6, t122);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t123[r]));
					let t124 = cne_r(x137, t12);
					let t125 = and_r(t121, t124);
					{
						let t126 = add64(x3, splat64(12u64));
						let t127 = add64(x0, t126);
						x138 = lda_u32(t127, t125);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t128: [uint32x4_t; 8] = lo(x139);
						let t129 = and_r(t128, t8);
						let t130: [uint32x4_t; 8] = lo(t129);
						x141 = shlv64(splat64(x140), t130);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t131 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t131[r]));
						x144 = 18446744073709551615u64;
						let t132 = cne_r(x143, t12);
						let mut t133 = [Z; 16];
						let t134 = and_r(t125, t132);
						let t135 = bic_r(t125, t132);
						{
							let t136 = splat64(x144);
							t133 = bsl_w(t134, t136, t133);
						}
						{
							t133 = bsl_w(t135, x142, t133);
						}
						x145 = t133;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, 6u64 as u32);
						let t137 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t137), [Z; 8]);
						x149 = shl64(x147, 3u64 as u32);
						x150 = add64(x11, x149);
						let t138 = add64(x0, x150);
						x151 = lda_u64(t138, t125);
						let t139 = add64(x150, splat64(8u64));
						let t140 = add64(x0, t139);
						x152 = lda_u64(t140, t125);
						let t141: [uint32x4_t; 8] = lo(x148);
						let t142 = and_r(t141, t8);
						let t143: [uint32x4_t; 8] = lo(t142);
						x153 = shrv64(x151, t143);
						x154 = shl64(x152, 1u64 as u32);
						x155 = sub64(splat64(63u64), x148);
						let t144: [uint32x4_t; 8] = lo(x155);
						let t145 = and_r(t144, t8);
						let t146: [uint32x4_t; 8] = lo(t145);
						x156 = shlv64(x154, t146);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t147 = add64(x3, splat64(56u64));
						let t148 = add64(x0, t147);
						x159 = lda_u32(t148, t125);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, 6u64 as u32);
						let t149 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t149), [Z; 8]);
						x168 = shl64(x166, 3u64 as u32);
						x169 = add64(x164, x168);
						let t150 = add64(x0, x169);
						x170 = lda_u64(t150, t125);
						let t151 = add64(x169, splat64(8u64));
						let t152 = add64(x0, t151);
						x171 = lda_u64(t152, t125);
						let t153: [uint32x4_t; 8] = lo(x167);
						let t154 = and_r(t153, t8);
						let t155: [uint32x4_t; 8] = lo(t154);
						x172 = shrv64(x170, t155);
						x173 = shl64(x171, 1u64 as u32);
						x174 = sub64(splat64(63u64), x167);
						let t156: [uint32x4_t; 8] = lo(x174);
						let t157 = and_r(t156, t8);
						let t158: [uint32x4_t; 8] = lo(t157);
						x175 = shlv64(x173, t158);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = bsl_w(t125, x179, x26);
					}
					let t159 = bic_r(t121, t124);
					{
						let t160 = add64(x3, splat64(12u64));
						let t161 = add64(x0, t160);
						x180 = lda_u32(t161, t159);
						x181 = cat_w(lo(x180), [Z; 8]);
						x182 = 1u64;
						let t162: [uint32x4_t; 8] = lo(x181);
						let t163 = and_r(t162, t8);
						let t164: [uint32x4_t; 8] = lo(t163);
						x183 = shlv64(splat64(x182), t164);
						x184 = add64(x183, splat64(18446744073709551615u64));
						let t165 = ge64(x181, splat64(64u64));
						x185 = core::array::from_fn(|r| vshrq_n_u32::<31>(t165[r]));
						x186 = 18446744073709551615u64;
						let t166 = cne_r(x185, t12);
						let mut t167 = [Z; 16];
						let t168 = and_r(t159, t166);
						let t169 = bic_r(t159, t166);
						{
							let t170 = splat64(x186);
							t167 = bsl_w(t168, t170, t167);
						}
						{
							t167 = bsl_w(t169, x184, t167);
						}
						x187 = t167;
						let t171 = add64(x3, splat64(16u64));
						let t172 = add64(x0, t171);
						x188 = lda_u32(t172, t159);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t173 = add64(x3, splat64(56u64));
						let t174 = add64(x0, t173);
						x190 = lda_u32(t174, t159);
						x191 = sx64(x190);
						x192 = add64(x3, splat64(56u64));
						x193 = and_r(x192, splat64(18446744073709551608u64));
						x194 = mul64(x191, splat64(8u64));
						x195 = add64(x193, x194);
						x196 = mul64(x189, x7);
						x197 = add64(x196, splat64(63u64));
						x198 = shr64(x197, 6u64 as u32);
						x199 = add64(x198, splat64(1u64));
						x200 = shl64(x199, 6u64 as u32);
						x201 = shr64(x5, 7u64 as u32);
						x202 = mul64(x201, x7);
						x203 = shr64(x202, 6u64 as u32);
						let t175 = and_r(lo(x202), t8);
						x204 = cat_w(lo(t175), [Z; 8]);
						x205 = shl64(x203, 3u64 as u32);
						x206 = add64(x195, x205);
						let t176 = add64(x0, x206);
						x207 = lda_u64(t176, t159);
						let t177 = add64(x206, splat64(8u64));
						let t178 = add64(x0, t177);
						x208 = lda_u64(t178, t159);
						let t179: [uint32x4_t; 8] = lo(x204);
						let t180 = and_r(t179, t8);
						let t181: [uint32x4_t; 8] = lo(t180);
						x209 = shrv64(x207, t181);
						x210 = shl64(x208, 1u64 as u32);
						x211 = sub64(splat64(63u64), x204);
						let t182: [uint32x4_t; 8] = lo(x211);
						let t183 = and_r(t182, t8);
						let t184: [uint32x4_t; 8] = lo(t183);
						x212 = shlv64(x210, t184);
						x213 = orr_r(x209, x212);
						x214 = and_r(x213, x9);
						x215 = mul64(x201, x181);
						x216 = add64(x200, x215);
						x217 = shr64(x216, 6u64 as u32);
						let t185 = and_r(lo(x216), t8);
						x218 = cat_w(lo(t185), [Z; 8]);
						x219 = shl64(x217, 3u64 as u32);
						x220 = add64(x195, x219);
						let t186 = add64(x0, x220);
						x221 = lda_u64(t186, t159);
						let t187 = add64(x220, splat64(8u64));
						let t188 = add64(x0, t187);
						x222 = lda_u64(t188, t159);
						let t189: [uint32x4_t; 8] = lo(x218);
						let t190 = and_r(t189, t8);
						let t191: [uint32x4_t; 8] = lo(t190);
						x223 = shrv64(x221, t191);
						x224 = shl64(x222, 1u64 as u32);
						x225 = sub64(splat64(63u64), x218);
						let t192: [uint32x4_t; 8] = lo(x225);
						let t193 = and_r(t192, t8);
						let t194: [uint32x4_t; 8] = lo(t193);
						x226 = shlv64(x224, t194);
						x227 = orr_r(x223, x226);
						x228 = and_r(x227, x187);
						let t195 = splat(127u32);
						let t196 = and_r(lo(x228), t195);
						x229 = cat_w(lo(t196), [Z; 8]);
						x230 = shr64(x228, 7u64 as u32);
						let t197 = and_r(lo(x5), t195);
						x231 = cat_w(lo(t197), [Z; 8]);
						x232 = mul64(x231, x229);
						x233 = add64(x230, x232);
						x234 = 1u64;
						let t198: [uint32x4_t; 8] = lo(x229);
						let t199 = and_r(t198, t8);
						let t200: [uint32x4_t; 8] = lo(t199);
						x235 = shlv64(splat64(x234), t200);
						x236 = add64(x235, splat64(18446744073709551615u64));
						let t201 = ge64(x229, splat64(64u64));
						x237 = core::array::from_fn(|r| vshrq_n_u32::<31>(t201[r]));
						x238 = 18446744073709551615u64;
						let t202 = cne_r(x237, t12);
						let mut t203 = [Z; 16];
						let t204 = and_r(t159, t202);
						let t205 = bic_r(t159, t202);
						{
							let t206 = splat64(x238);
							t203 = bsl_w(t204, t206, t203);
						}
						{
							t203 = bsl_w(t205, x236, t203);
						}
						x239 = t203;
						x240 = shr64(x233, 6u64 as u32);
						let t207 = and_r(lo(x233), t8);
						x241 = cat_w(lo(t207), [Z; 8]);
						x242 = shl64(x240, 3u64 as u32);
						x243 = add64(x11, x242);
						let t208 = add64(x0, x243);
						x244 = lda_u64(t208, t159);
						let t209 = add64(x243, splat64(8u64));
						let t210 = add64(x0, t209);
						x245 = lda_u64(t210, t159);
						let t211: [uint32x4_t; 8] = lo(x241);
						let t212 = and_r(t211, t8);
						let t213: [uint32x4_t; 8] = lo(t212);
						x246 = shrv64(x244, t213);
						x247 = shl64(x245, 1u64 as u32);
						x248 = sub64(splat64(63u64), x241);
						let t214: [uint32x4_t; 8] = lo(x248);
						let t215 = and_r(t214, t8);
						let t216: [uint32x4_t; 8] = lo(t215);
						x249 = shlv64(x247, t216);
						x250 = orr_r(x246, x249);
						x251 = and_r(x250, x239);
						x252 = add64(x8, x214);
						x253 = add64(x252, x251);
						x254 = x253;
						x26 = bsl_w(t159, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w(t121, x255, x18);
				}
				x256 = x18;
				x13 = bsl_w(t64, x256, x13);
			}
			x257 = x13;
			x12 = bsl_w(t38, x257, x12);
		}
		x258 = x12;
		x10 = bsl_w(t21, x258, x10);
	}
	res = x10;
	return res;
}

/// `consolidate_open_items_n`.
#[inline(always)]
pub(super) unsafe fn i8b274ded068d9778(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_byte`.
#[inline(never)]
pub(super) unsafe fn i8ba273ac94edb24d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(36u64));
	let t1 = lda_u32(t0, live);
	let t2 = add64(x0, splat64(32u64));
	let t3 = lda_u32(t2, live);
	let t4 = ceq_r(t1, t3);
	let t5 = and_r(live, t4);
	if any(&t5) {
		let t6 = add64(x0, splat64(24u64));
		let t7 = add64(x0, splat64(28u64));
		let t8 = i2f45e7565d33ba7e(l, lid0, t5, x0, t6, t7);
		let t9 = add64(x0, splat64(32u64));
		sta_u32(t9, t5, t8);
		let t10 = add64(x0, splat64(36u64));
		let t11 = [Z; 8];
		sta_u32(t10, t5, t11);
		let t12 = add64(x0, splat64(32u64));
		let t13 = lda_u32(t12, t5);
		let t14 = ceq_r(t13, t11);
		let t15 = and_r(t5, t14);
		{
			let t16 = splat((-1i32) as u32);
			res = bsl_r(t15, t16, res);
			live = bic_r(live, t15);
		}
		let t17 = and_r(t5, live);
		if any(&t17) {
			let t18 = add64(x0, splat64(32u64));
			let t19 = lda_u32(t18, t17);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(t19, t20);
			let t22 = and_r(t17, t21);
			{
				let t23 = splat((-2i32) as u32);
				res = bsl_r(t22, t23, res);
				live = bic_r(live, t22);
			}
		}
	}
	if any(&live) {
		let t24 = add64(x0, splat64(28u64));
		let t25 = lda_u32(t24, live);
		let t26 = add64(x0, splat64(36u64));
		let t27 = lda_u32(t26, live);
		let t28 = t27;
		let t29 = splat(1u32);
		let t30 = add_r(t27, t29);
		sta_u32(t26, live, t30);
		let t31 = splat(8u32);
		let t32 = mul_r(t31, t28);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t32[r], vdupq_n_u32(31))))));
		let t34 = splat(255u32);
		let t35 = and_r(t33, t34);
		res = bsl_r(live, t35, res);
		live = bic_r(live, live);
	}
	res
}

/// `own_live`.
#[inline(never)]
pub(super) unsafe fn i8c96798cc2f1d96c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = i73354a7e7a0b120f(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let t2 = id98c1ebc14e880b5(l, lid0, t0, x0, x6);
		let t3 = i1003488dfa926c8b(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `rr_sym_value`.
#[inline(never)]
pub(super) unsafe fn i8ce4d4683db1c451(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64(x0b as usize as u64), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = i2fdb557d9ca2acd7(l, lid0, live, t7, x1);
	let t9 = add64(t8, splat64(4u64));
	let t10 = add64(t2, t9);
	res = lda_u32(t10, live);
	return res;
}

/// `cache_slots_at`.
#[inline(never)]
pub(super) unsafe fn i8d3a53570ff4dfc9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(360u64));
	let t1 = lda_u64(t0, live);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = splat(32u32);
	res = add_r(t2, t3);
	return res;
}

/// `ord_place_pass`.
#[inline(never)]
pub(super) unsafe fn i8d5ec1097e69653b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i2f55bcabb67d7702(l, lid0, live, x1, x2, x4, x5);
	x9 = i7576c41317915b29(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x7);
	let t2 = add_r(x8, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x3, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(x1, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = iffa7b3af4468a41f(l, lid0, live, x0b, x0i, x3, x8, x6, t8, x7);
	let t10 = mul_r(t0, t9);
	let t11 = add_r(x9, t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13 = add64(x3, cat_w(t12, [Z; 8]));
	sta_u32(t13, live, t5);
}

/// `consolidate_digests_items_n`.
#[inline(never)]
pub(super) unsafe fn i8da2e729b771e586(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia80f21088587b443(l, lid0, live, t3, t4);
	let t6 = i98ee053a308c1eb4(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i1a6450ccb336631b(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = i8f5c2dc3a8947b95(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		let t16 = splat(64u32);
		let t17 = add_r(t15, t16);
		let t18 = splat(1u32);
		let t19 = sub_r(t17, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6)));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `sk_rho`.
#[inline(never)]
pub(super) unsafe fn i8e2a41469f5b260a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> u32 {
	let mut x2: u32 = 0;
	let mut x1 = [Z; 16];
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = orr_r(t0, splat64(128u64));
	x2 = 0u32;
	loop {
		let t1 = and_r(x1, splat64(9223372036854775808u64));
		let t2 = eq64(t1, splat64(0u64));
		let t3 = and_r(t2, live);
		if !any(&t3) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `order_rank_items_n`.
#[inline(never)]
pub(super) unsafe fn i8ed6c052ec0380a3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_120] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i51d2bb07a337a1fd(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ia80f21088587b443(l, lid0, live, t5, t6);
	let t7 = addrs_w(x7, live);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, x6_120);
	let t10 = bic_r(live, x6_120);
	{
		let t11 = [Z; 8];
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, x6_92, t8);
	}
	res = t8;
	return res;
}

/// `ukl_sg_shuffle`.
#[inline(never)]
pub(super) unsafe fn i8f398e0b44c7a106(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(31u32);
	let t1 = and_r(x1, t0);
	let t2 = bits(&live);
	let t3 = words8(x0);
	let t4 = words8(t1);
	let mut t5 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some(t4[j] as usize & 31) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = regs8(t5);
	return res;
}

/// `n_out`.
#[inline(never)]
pub(super) unsafe fn i8f5c2dc3a8947b95(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(0u64));
	res = lda_u32(t3, live);
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i8f65e72186d61e02(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [[Z; 8]; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [[Z; 16]; 54];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), [Z; 8]);
	x22 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x21);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = add64(x23, splat64(1u64));
	let t6 = i1627590ea39c2a8c(l, lid0, live, x24);
	x25 = cat_w(lo(t6), [Z; 8]);
	x26 = sub64(splat64(63u64), x25);
	x27 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x26);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = add64(x28, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x21);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = sub64(x22, x30);
	x32 = add64(x21, x26);
	x33 = add64(x32, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x33);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, 3u64 as u32);
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = and_r(live, t25);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = i8b06bf4eea5a41e0(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = bic_r(live, t25);
	if any(&t27) {
		let t28 = add64(x0, x4);
		x48 = lda_u32(t28, t27);
		x10 = i22d747af56b4ed5e(l, lid0, t27, x0, x4, x5, x6);
		let t29 = splat(4u32);
		let t30 = ceq_r(x48, t29);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r]));
		let t31 = cne_r(x49, t24);
		let t32 = and_r(t27, t31);
		if any(&t32) {
			let t33 = add64(x0, x10);
			x12 = lda_u32(t33, t32);
			x13 = cat_w(lo(x12), [Z; 8]);
			let t34 = add64(x4, splat64(4u64));
			let t35 = add64(x0, t34);
			x14 = lda_u32(t35, t32);
			let t36 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t36[r]));
			let t37 = cne_r(x50, t24);
			let t38 = and_r(t32, t37);
			if any(&t38) {
				x51 = x13;
				x15 = bsl_w(t38, x51, x15);
			}
			let t39 = bic_r(t32, t37);
			if any(&t39) {
				let t40 = splat(18446744071562067968u64 as u32);
				let t41 = ceq_r(x14, t40);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t41[r]));
				let t42 = cne_r(x52, t24);
				let t43 = and_r(t39, t42);
				if any(&t43) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = bsl_w(t43, x54, x16);
				}
				let t44 = bic_r(t39, t42);
				if any(&t44) {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = add64(x4, x56);
					let t45 = add64(x0, x17);
					x57 = lda_u32(t45, t44);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					let mut t46 = t44;
					let mut t47 = [Z; 8];
					loop {
						let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t46 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t46[r], t47[r]), t48[r]));
						if !any(&t46) { break; }
						let mut t49 = [Z; 8];
						let t50 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r]));
						let t51 = cne_r(x61, t24);
						let t52 = and_r(t46, t51);
						if any(&t52) {
							x62 = sub_r(x19, x18);
							x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))));
							x64 = add_r(x18, x63);
							x65 = cat_w(lo(x64), [Z; 8]);
							x66 = shl64(x65, 3u64 as u32);
							x67 = add64(x17, x66);
							let t53 = add64(x67, splat64(8u64));
							let t54 = add64(x0, t53);
							x68 = lda_u32(t54, t52);
							let t55 = cle_r(x68, x6);
							x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t55[r]));
							x70 = add_r(x64, t21);
							let t56 = cne_r(x69, t24);
							let mut t57 = [Z; 8];
							let t58 = and_r(t52, t56);
							let t59 = bic_r(t52, t56);
							{
								t57 = bsl_r(t58, x70, t57);
							}
							{
								t57 = bsl_r(t59, x18, t57);
							}
							x71 = t57;
							let t60 = cne_r(x69, t24);
							let mut t61 = [Z; 8];
							let t62 = and_r(t52, t60);
							let t63 = bic_r(t52, t60);
							{
								t61 = bsl_r(t62, x19, t61);
							}
							{
								t61 = bsl_r(t63, x64, t61);
							}
							x72 = t61;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t52, x73, x18);
							x19 = bsl_r(t52, x74, x19);
							t49 = orr_r(t49, t52);
						}
						let t64 = bic_r(t46, t51);
						if any(&t64) {
							x75 = x18;
							x20 = bsl_r(t64, x75, x20);
							t47 = orr_r(t47, t64);
						}
					}
					x76 = cat_w(lo(x20), [Z; 8]);
					x77 = shl64(x76, 3u64 as u32);
					x78 = add64(x17, x77);
					let t65 = add64(x78, splat64(4u64));
					let t66 = add64(x0, t65);
					x79 = lda_u32(t66, t44);
					x80 = cat_w(lo(x79), [Z; 8]);
					x81 = shl64(x80, 32u64 as u32);
					x82 = orr_r(x81, x13);
					x83 = x82;
					x16 = bsl_w(t44, x83, x16);
				}
				x84 = x16;
				x15 = bsl_w(t39, x84, x15);
			}
			x85 = x15;
			x11 = bsl_w(t32, x85, x11);
		}
		let t67 = bic_r(t27, t31);
		if any(&t67) {
			let t68 = add64(x0, x10);
			x86 = lda_u64(t68, t67);
			x87 = x86;
			x11 = bsl_w(t67, x87, x11);
		}
		x88 = x11;
		x9 = bsl_w(t27, x88, x9);
	}
	res = x9;
	return res;
}

/// `named_row`.
#[inline(never)]
pub(super) unsafe fn i8fbc250914868ea9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [[0u8; 12]; 32];
	let mut x7: [[uint32x4_t; 16]; 4] = [[Z; 16]; 4];
	let mut x9: [[uint32x4_t; 8]; 6] = [[Z; 8]; 6];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
	let t1 = splat(a0);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 12));
	let t4 = splat(a1);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 12));
	let t6 = splat(a2);
	let t7 = words8(t2);
	stj_u32(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 12));
	x5 = [Z; 8];
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t8 = ix_on(live, t2);
			let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 12);
			let t10 = splat(x8);
			let t11 = add_r(t9, t10);
			let t12 = splat64(arg0 as usize as u64);
			let t13 = splat(a3 as u32);
			let t14 = i67a5a0cc289dbe8d(l, lid0, live, t12, t13, x2, t11);
			let t15 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t15] = bsl_w(live, t14, x7[t15]);
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = a4 as u32;
		let t18 = i20cab8b1cf1fde71(l, lid0, live, arg0, t17, &mut x7, &mut x9);
		let t19 = and_r(live, t18);
		{
			let t20 = splat(1u32.wrapping_shl(x6 as u32));
			let t21 = orr_r(x5, t20);
			x5 = bsl_r(t19, t21, x5);
			let t22 = iota(x3i);
			let t23 = words8(t22);
			stj_u32(t19, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t23[j] as usize * 12));
		}
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `merge_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn i8fd161a7b86f3714(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = icec580bc440f8f86(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_count_items_n`.
#[inline(never)]
pub(super) unsafe fn i8fdec6036724b0a6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = ia80f21088587b443(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = ibc33ca054547fb87(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	res = i394eac75ede6698c(l, lid0, live, x6, x9);
	return res;
}

/// `cache_next`.
#[inline(never)]
pub(super) unsafe fn i900dc574153da812(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x2 = lda_u32(t3, live);
	let t4 = splat(28u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	x3 = lda_u32(t7, live);
	let t8 = splat(32u32);
	let t9 = add_r(x1, t8);
	let t10 = splat(4u32);
	let t11 = mul_r(t10, x2);
	let t12 = splat(7u32);
	let t13 = add_r(t11, t12);
	let t14 = splat(!7u32);
	let t15 = and_r(t13, t14);
	let t16 = add_r(t9, t15);
	let t17 = splat(8u32);
	let t18 = mul_r(t17, x3);
	res = add_r(t16, t18);
	return res;
}

/// `rr_string`.
#[inline(never)]
pub(super) unsafe fn i90857a27b967272e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [[Z; 8]; 4];
	let [mut x3_0, mut x4_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ib4739bd6887624cb(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i068857783951e6bd(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = sub_r(x3_12, x3_8);
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = orr_r(t8, t11);
	let t13: [uint32x4_t; 8] = lo(x3_8);
	let t14 = add64(x3_0, cat_w(t13, [Z; 8]));
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = orr_r(t12, t17);
	let t19 = splat(1u32);
	let t20 = sub_r(x3_12, t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22 = add64(x3_0, cat_w(t21, [Z; 8]));
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = orr_r(t18, t24);
	let t26 = and_r(live, t25);
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = bic_r(live, t26);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = [Z; 8];
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = add_r(x3_8, t19);
		x4_12 = sub_r(x3_12, t19);
		x4_16 = 1i32 != 0;
		let t31 = iota(x2i);
		let t32 = words8(t31);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t32[j] as usize * 56));
		let t33 = words8(t31);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t33[j] as usize * 56));
		let t34 = words8(t31);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t34[j] as usize * 56));
		let t35 = splat(if x4_16 { 1 } else { 0 });
		let t36 = words8(t31);
		stj_u8(live, t35, |j| (x2b.wrapping_add(16) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(x4_17 as u32);
		let t38 = words8(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_18 as u32);
		let t40 = words8(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words8(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 32];
		let t44 = words16(x4_0);
		let t45 = words8(x4_8);
		let t46 = words8(x4_12);
		for j in 0..32 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t44[32 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47 = i1683d7da77f4b31c(l, lid0, live, t43.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t47, res);
		live = bic_r(live, live);
	}
	res
}

/// `order_seal_items_n`.
#[inline(never)]
pub(super) unsafe fn i90e8af48ed1fa73e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_120 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i51d2bb07a337a1fd(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ia80f21088587b443(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, x6_120);
	let t9 = bic_r(live, x6_120);
	{
		let t10 = [Z; 8];
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `text_len`.
#[inline(never)]
pub(super) unsafe fn i9131d89e70bcd014(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = [Z; 8];
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i7b0afcd00579a0ee(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = and_r(t3, t5);
		t1 = and_r(t1, t6);
		if !any(&t1) { break; }
		let t7 = add_r(x4, x3);
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `layer_index_on`.
#[inline(never)]
pub(super) unsafe fn i9169a0be4a0ef34d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 112u32;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(x2 as u64));
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = mul64(t5, splat64(8i64 as u64));
	let t7 = add64(splat64(((x2 & (!7u32)) as i64) as u64), t6);
	x3 = lo(t7);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = add64(t9, splat64(36u64));
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		let t12 = splat(x4);
		let t13 = clt_r(t12, x5);
		t11 = and_r(t11, t13);
		if !any(&t11) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: [uint32x4_t; 8] = lo(x3);
		let t17 = add64(t15, cat_w(t16, [Z; 8]));
		x6 = add64(t17, splat64(x4.wrapping_mul(120u32) as u64));
		let t18 = addrs_w(x6, t11);
		let t19 = add64(x6, splat64(0u64));
		let t20: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(0u64 as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let t24 = add64(x6, splat64(4u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(4u64 as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = [Z; 8];
		let t28 = ceq_r(t26, t27);
		let t29 = and_r(t23, t28);
		let t30 = add64(x6, splat64(8u64));
		let t31: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(8u64 as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33 = ceq_r(t32, x1);
		let t34 = and_r(t29, t33);
		let t35 = and_r(t11, t34);
		{
			let t36 = splat(x4);
			res = bsl_r(t35, t36, res);
			live = bic_r(live, t35);
		}
		let t37 = and_r(t11, live);
		let t38 = x4;
		x4 = x4.wrapping_add(1u32);
		t11 = and_r(t11, live);
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = bsl_r(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `src_written`.
#[inline(never)]
pub(super) unsafe fn i91ee839526a86b98(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x1 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x2 = 0u32;
	loop {
		let t0 = iota(x0i);
		let t1 = ix_on(live, t0);
		let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
		let t3 = add64(t2, splat64(24u64));
		let t4 = lda_u32(t3, live);
		let t5 = splat(x2);
		let t6 = clt_r(t5, t4);
		let t7 = and_r(t6, live);
		if !any(&t7) { break; }
		let t8 = and_r(live, x1);
		let mut t9: [uint32x4_t; 8] = x1;
		if any(&t8) {
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 40);
			let t12 = ic2ec2f1097101074(l, lid0, t8, t11, x2);
			let t13 = splat(8u32);
			let t14 = ceq_r(t12, t13);
			t9 = bsl_r(t8, t14, t9);
		}
		x1 = t9;
		let t15 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t16 = iota(x0i);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 40);
	let t19 = add64(t18, splat64(12u64));
	let t20 = lda_u32(t19, live);
	let t21 = [Z; 8];
	let t22 = ceq_r(t20, t21);
	let t23 = and_r(x1, t22);
	let t24 = ix_on(live, t16);
	let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 40);
	let t26 = add64(t25, splat64(8u64));
	let t27 = lda_u32(t26, live);
	let t28 = ceq_r(t27, t21);
	let t29 = and_r(t23, t28);
	let t30 = and_r(live, t29);
	let mut t31: [uint32x4_t; 8] = t29;
	if any(&t30) {
		let t32 = if10ad79210918743(l, lid0, t30, x0b, x0i);
		let t33 = splat(16u32);
		let t34 = cle_r(t32, t33);
		t31 = bsl_r(t30, t34, t31);
	}
	res = t31;
	return res;
}


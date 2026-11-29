//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_rowsout_inner`.
#[inline(never)]
pub(super) unsafe fn i9c0293143cdc2344(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((1i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = and_r(live, t33);
		if any(&t34) {
			i86ef5194720c2c42(l, lid0, t34, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
			id05829dc9a0ba78f(l, lid0, t34, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
		}
		let t35 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t39 = mul_r(t37, t38);
		let t40 = clt_r(x9, t39);
		let t41 = and_r(live, t40);
		if any(&t41) {
			let t42 = i1f937ad230ade49f(l, lid0, t41, (t10.as_ptr() as *const u8), 0u32, x12);
			ie5af28445c5833c4(l, lid0, t41, x12, (t31.as_ptr() as *const u8), 0u32, (t42.as_ptr() as *const u8), 0u32, x9);
		}
	}
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i9cee83ae926503c7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t6 = i9dbcb51de1196870(l, lid0, live, x24);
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
	x35 = shl64(x26, ((2u64) as u32));
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, ((3u64) as u32));
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(((0i32) as u32));
	let t25 = cne_r(x42, t24);
	let t26 = and_r(live, t25);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = i3ffb919815ef4215(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = bic_r(live, t25);
	if any(&t27) {
		let t28 = add64(x0, x4);
		x48 = lda_u32(t28, t27);
		let t29 = i8f7e2b042a67635c(l, lid0, t27, x0, x4, x5, x6);
		x10 = bsl_w(t27, t29, x10);
		let t30 = splat(4u32);
		let t31 = ceq_r(x48, t30);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r]));
		let t32 = cne_r(x49, t24);
		let t33 = and_r(t32, t27);
		if any(&t33) {
			let t34 = add64(x0, x10);
			let t35 = lda_u32(t34, t27);
			x12 = bsl_r(t27, t35, x12);
			let t36 = cat_w(lo(x12), [Z; 8]);
			x13 = bsl_w(t27, t36, x13);
			let t37 = add64(x4, splat64(4u64));
			let t38 = add64(x0, t37);
			let t39 = lda_u32(t38, t27);
			x14 = bsl_r(t27, t39, x14);
			let t40 = ceq_r(x14, t1);
			let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
			x50 = bsl_r(t27, t41, x50);
			let t42 = cne_r(x50, t24);
			let t43 = and_r(t42, t27);
			if any(&t43) {
				x51 = bsl_w(t27, x13, x51);
				x15 = bsl_w(t27, x51, x15);
			} else {
				let t44 = splat(((18446744071562067968u64) as u32));
				let t45 = ceq_r(x14, t44);
				let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r]));
				x52 = bsl_r(t27, t46, x52);
				let t47 = cne_r(x52, t24);
				let t48 = and_r(t47, t27);
				if any(&t48) {
					let t49 = sx64(x12);
					x53 = bsl_w(t27, t49, x53);
					x54 = bsl_w(t27, x53, x54);
					x16 = bsl_w(t27, x54, x16);
				} else {
					let t50 = sx64(x14);
					x55 = bsl_w(t27, t50, x55);
					let t51 = shl64(x55, ((3u64) as u32));
					x56 = bsl_w(t27, t51, x56);
					let t52 = add64(x4, x56);
					x17 = bsl_w(t27, t52, x17);
					let t53 = add64(x0, x17);
					let t54 = lda_u32(t53, t27);
					x57 = bsl_r(t27, t54, x57);
					x58 = 0u32;
					x59 = x58;
					x60 = bsl_r(t27, x57, x60);
					let t55 = splat(x59);
					x18 = bsl_r(t27, t55, x18);
					x19 = bsl_r(t27, x60, x19);
					let mut t56 = t27;
					let mut t57 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t58 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t56 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t56[r], t57[r]), t58[r]));
						if !(any(&t56)) { break; }
						let mut t59 = [Z; 8];
						let t60 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t60[r]));
						let t61 = cne_r(x61, t24);
						let t62 = and_r(t56, t61);
						if any(&t62) {
							x62 = sub_r(x19, x18);
							x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
							x64 = add_r(x18, x63);
							x65 = cat_w(lo(x64), [Z; 8]);
							x66 = shl64(x65, ((3u64) as u32));
							x67 = add64(x17, x66);
							let t63 = add64(x67, splat64(8u64));
							let t64 = add64(x0, t63);
							x68 = lda_u32(t64, t62);
							let t65 = cle_r(x68, x6);
							x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t65[r]));
							x70 = add_r(x64, t21);
							let t66 = cne_r(x69, t24);
							let mut t67 = [Z; 8];
							let t68 = and_r(t62, t66);
							let t69 = bic_r(t62, t66);
							{
								t67 = bsl_r(t68, x70, t67);
							}
							{
								t67 = bsl_r(t69, x18, t67);
							}
							x71 = t67;
							let t70 = cne_r(x69, t24);
							let mut t71 = [Z; 8];
							let t72 = and_r(t62, t70);
							let t73 = bic_r(t62, t70);
							{
								t71 = bsl_r(t72, x19, t71);
							}
							{
								t71 = bsl_r(t73, x64, t71);
							}
							x72 = t71;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t62, x73, x18);
							x19 = bsl_r(t62, x74, x19);
							t59 = orr_r(t59, t62);
						}
						let t74 = bic_r(t56, t61);
						if any(&t74) {
							x75 = x18;
							x20 = bsl_r(t74, x75, x20);
							t57 = orr_r(t57, t74);
						}
					}
					let t75 = cat_w(lo(x20), [Z; 8]);
					x76 = bsl_w(t27, t75, x76);
					let t76 = shl64(x76, ((3u64) as u32));
					x77 = bsl_w(t27, t76, x77);
					let t77 = add64(x17, x77);
					x78 = bsl_w(t27, t77, x78);
					let t78 = add64(x78, splat64(4u64));
					let t79 = add64(x0, t78);
					let t80 = lda_u32(t79, t27);
					x79 = bsl_r(t27, t80, x79);
					let t81 = cat_w(lo(x79), [Z; 8]);
					x80 = bsl_w(t27, t81, x80);
					let t82 = shl64(x80, ((32u64) as u32));
					x81 = bsl_w(t27, t82, x81);
					let t83 = orr_r(x81, x13);
					x82 = bsl_w(t27, t83, x82);
					x83 = bsl_w(t27, x82, x83);
					x16 = bsl_w(t27, x83, x16);
				}
				x84 = bsl_w(t27, x16, x84);
				x15 = bsl_w(t27, x84, x15);
			}
			x85 = bsl_w(t27, x15, x85);
			x11 = bsl_w(t27, x85, x11);
		} else {
			let t84 = add64(x0, x10);
			let t85 = lda_u64(t84, t27);
			x86 = bsl_w(t27, t85, x86);
			x87 = bsl_w(t27, x86, x87);
			x11 = bsl_w(t27, x87, x11);
		}
		x88 = x11;
		x9 = bsl_w(t27, x88, x9);
	}
	res = x9;
	return res;
}

/// `rr_string`.
#[inline(never)]
pub(super) unsafe fn i9cf99b077f32a36c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [[Z; 8]; 4];
	let [mut x3_0, mut x4_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i10aa12d03c3afb1b(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i93348e91ec15e7a7(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = sub_r(x3_12, x3_8);
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = orr_r(t8, t11);
	let t13: [uint32x4_t; 8] = lo(x3_8);
	let t14 = add64(x3_0, cat_w(t13, [Z; 8]));
	let t15 = lda_u8(t14, live);
	let t16 = splat(((34i32) as u32));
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
		let t27 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = bic_r(live, t26);
	}
	if any(&live) {
		x4_0 = splat64((((0usize as *const u8)) as usize as u64));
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
		x4_16 = ((1i32) != 0);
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
		let t37 = splat(((x4_17) as u32));
		let t38 = words8(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(((x4_18) as u32));
		let t40 = words8(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words8(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 32];
		let t44 = words16(x4_0);
		let t45 = words8(x4_8);
		let t46 = words8(x4_12);
		for j in 0..32 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t44[32 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8)); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47 = ic807467c954a1f6e(l, lid0, live, (t43.as_ptr() as *const u8), 0u32);
		res = bsl_r(live, t47, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_clz64`.
#[inline(always)]
pub(super) unsafe fn i9dbcb51de1196870(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[(r + 8)]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[(r + 8)])));
	return res;
}

/// `clif_f16_length`.
#[inline(always)]
pub(super) unsafe fn i9f2e45cf719ae955(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i1e66e9afe86b634c(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `phase_gone`.
#[inline(never)]
pub(super) unsafe fn i9f440fdd20eded32(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [[Z; 8]; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t7, 64);
	let t9 = splat(24u32);
	let t10 = i2f55bcabb67d7702(l, lid0, live, t4, t9, t6, t8);
	let t11 = splat(4u32);
	let t12 = mul_r(t11, x3);
	let t13 = add_r(t10, t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15 = add64(t2, cat_w(t14, [Z; 8]));
	x4 = lda_u32(t15, live);
	let t16 = ix_on(live, t0);
	let t17 = ld_u64(x1b as *const u8, t16, 64);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32((x1b).wrapping_add((24u64) as usize) as *const u8, t18, 64);
	let t20 = mul_r(t11, x4);
	let t21 = add_r(t19, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(t17, cat_w(t22, [Z; 8]));
	let t24 = lda_u32(t23, live);
	let t25 = ia34314b151ecaf64(l, lid0, live, x1b, x1i, t24);
	let t26 = iota(0u32);
	let t27 = ix_on(live, t26);
	x5_0 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t27, 24);
	let t28 = ix_on(live, t26);
	x5_16 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 24);
	let t29 = ix_on(live, t26);
	x5_20 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(20) as *const u8, t29, 24);
	x6 = sub_r(x3, x5_0);
	let t30 = cge_r(x6, x5_16);
	let t31 = and_r(live, t30);
	{
		live = bic_r(live, t31);
	}
	if any(&live) {
		let t32 = id9cd7abb8bfde04c(l, lid0, live, x2);
		let t33 = add_r(x5_20, x6);
		let t34 = i8135533492e8e1c8(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		iaec0528b6f648116(l, lid0, live, x2, t32, t33, 0u32, t34);
		let t35 = id9cd7abb8bfde04c(l, lid0, live, x2);
		let t36 = add_r(x5_20, x6);
		let t37 = ix_on(live, t0);
		let t38 = ld_u64(x1b as *const u8, t37, 64);
		let t39 = ix_on(live, t0);
		let t40 = ld_u32((x1b).wrapping_add((44u64) as usize) as *const u8, t39, 64);
		let t41 = mul_r(t11, x4);
		let t42 = add_r(t40, t41);
		let t43: [uint32x4_t; 8] = lo(t42);
		let t44 = add64(t38, cat_w(t43, [Z; 8]));
		let t45 = lda_u32(t44, live);
		let t46 = cat_w(lo(t45), [Z; 8]);
		iaec0528b6f648116(l, lid0, live, x2, t35, t36, 1u32, t46);
	}
}

/// `merge_pscan_items_n`.
#[inline(never)]
pub(super) unsafe fn i9f6aff9af923d7f7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = splat64(((arg0) as usize as u64));
	let t8 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i1a6450ccb336631b(l, lid0, live, (t6.as_ptr() as *const u8), 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `by_cols`.
#[inline(never)]
pub(super) unsafe fn i9fb14788fbdc0b24(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32((x0b).wrapping_add((80u64) as usize) as *const u8, t2, 128);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !(any(&t0)) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u32(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t6, 128);
		x4 = ib7a7274d68be2431(l, lid0, t0, x0b, x0i, x1, t7);
		let t8 = ix_on(t0, t1);
		let t9 = ld_u32(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t8, 128);
		x5 = ib7a7274d68be2431(l, lid0, t0, x0b, x0i, x2, t9);
		let t10 = ne64(x4, x5);
		let t11 = and_r(t0, t10);
		{
			let t12 = lt64s(x4, x5);
			res = bsl_r(t11, t12, res);
			live = bic_r(live, t11);
		}
		let t13 = and_r(t0, live);
		let t14 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t15 = clt_r(x1, x2);
		res = bsl_r(live, t15, res);
		live = bic_r(live, live);
	}
	res
}

/// `named_blocks_named_blocks_items_inner`.
#[inline(never)]
pub(super) unsafe fn ia0316f9d76fedb1c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i4d0492439a21830b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_docs_items_inner`.
#[inline(never)]
pub(super) unsafe fn ia28d744f684e5686(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i76a1e572c1f74cd6(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `src_of`.
#[inline(never)]
pub(super) unsafe fn ia2aa659e5846d98b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [[Z; 8]; 2];
	let [mut x4_8, mut x4_16] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(((arg0) as usize as u64));
		let t1 = splat((x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = if7427150a26a82ee(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = add64(x4_8, splat64(344u64));
		let t4: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((344u64) as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = i2a3b7ca4d8c93477(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 32];
		let t7 = words16(x4_8);
		let t8 = words16(x4_16);
		let t9 = words8(x4_36);
		for j in 0..32 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8)); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8)); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..32 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t10 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = splat(x5_0);
	let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
	x4_16 = add64(t13, splat64(424u64));
	let t14 = addrs_w(x4_16, live);
	x4_36 = [Z; 8];
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (x5_4))) { break; }
		let t15 = splat64(((arg0) as usize as u64));
		let t16 = i6521578ba54439a8(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t20, 64);
		let t22 = sub_r(t19, t21);
		let t23 = ieade5784f75a55bf(l, lid0, live, (t16.as_ptr() as *const u8), 0u32);
		let t24 = add_r(t22, t23);
		x4_36 = add_r(x4_36, t24);
		let t25 = ix_on(live, t17);
		x6 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 32];
	let t28 = words16(x4_8);
	let t29 = words16(x4_16);
	let t30 = words8(x4_36);
	for j in 0..32 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8)); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t29[32 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8)); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..32 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `cache_open_open_inner`.
#[inline(never)]
pub(super) unsafe fn ia2cc4e4dffcb51f6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let [mut x7, mut x9, mut x12] = [[Z; 8]; 3];
	let mut x10 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		x11 = (arg2 as *const u64).read_unaligned();
		let t14 = add64(x10, splat64(336u64));
		let t15: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((336u64) as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = eq64(t16, splat64(0u64));
		let t18 = add64(x10, splat64(328u64));
		let t19: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((328u64) as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(x11));
		x12 = and_r(t17, t21);
		let t22 = add64(x10, splat64(320u64));
		let t23: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((320u64) as u64 as usize));
		let t24 = splat64(64u64);
		sta_u64(t22, live, t24);
		let mut t25 = [Z; 8];
		let t26 = and_r(live, x12);
		let t27 = bic_r(live, x12);
		{
			let t28 = splat(1u32);
			t25 = bsl_r(t26, t28, t25);
		}
		{
			t25 = bsl_r(t27, t0, t25);
		}
		let t29 = add64(x10, splat64(344u64));
		let t30: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((344u64) as u64 as usize));
		let t31 = cat_w(lo(t25), [Z; 8]);
		sta_u64(t29, live, t31);
		let t32 = mvn_r(x12);
		let t33 = and_r(live, t32);
		{
			let t34 = add64(x10, splat64(352u64));
			let t35: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((352u64) as u64 as usize));
			let t36 = splat64(0u64);
			sta_u64(t34, t33, t36);
			let t37 = add64(x10, splat64(360u64));
			let t38: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((360u64) as u64 as usize));
			sta_u64(t37, t33, t36);
			let t39 = add64(x10, splat64(368u64));
			let t40: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((368u64) as u64 as usize));
			sta_u64(t39, t33, t36);
			let t41 = add64(x10, splat64(376u64));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((376u64) as u64 as usize));
			sta_u64(t41, t33, t36);
			let t43 = add64(x10, splat64(328u64));
			let t44: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((328u64) as u64 as usize));
			sta_u64(t43, t33, t36);
		}
		let t45 = add64(x10, splat64(336u64));
		let t46: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((336u64) as u64 as usize));
		let t47 = splat64(1u64);
		sta_u64(t45, live, t47);
	}
}

/// `atoms_of`.
#[inline(never)]
pub(super) unsafe fn ia2e021fc18694ff3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [[u8; 16]; 32] {
	let [mut x1_0, mut x1_8] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	x1_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t0 = addrs_w(x1_0, live);
	x1_8 = splat64(0u64);
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = add64(x0, splat64(40u64));
	x1_8 = lda_u64(t2, live);
	let mut t3 = [[0u8; 16]; 32];
	let t4 = words16(x1_0);
	let t5 = words16(x1_8);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8)); (t3[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(((t5[32 + j] as u64) << 32 | t5[j] as u64)); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
pub(super) unsafe fn ia309bdc976f74080(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !(0u64);
	} else {
		t0 = ((1u64).wrapping_shl((((x0) as u64)) as u32)).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `part_at`.
#[inline(never)]
pub(super) unsafe fn ia34314b151ecaf64(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [[Z; 8]; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x1);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = add_r(x1, t14);
	let t16 = mul_r(t5, t15);
	let t17 = add_r(t13, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(t11, cat_w(t18, [Z; 8]));
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t22, 64);
	let t24 = mul_r(t5, x2_0);
	let t25 = add_r(t23, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(t21, cat_w(t26, [Z; 8]));
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t30, 64);
	let t32 = mul_r(t5, x2_4);
	let t33 = add_r(t31, t32);
	let t34: [uint32x4_t; 8] = lo(t33);
	let t35 = add64(t29, cat_w(t34, [Z; 8]));
	let t36 = lda_u32(t35, live);
	x2_12 = sub_r(t36, x2_8);
	let t37 = sub_r(x2_4, x2_0);
	x2_16 = sub_r(t37, x2_12);
	x2_20 = sub_r(x2_0, x2_8);
	let mut t38 = [[0u8; 24]; 32];
	let t39 = words8(x2_0);
	let t40 = words8(x2_4);
	let t41 = words8(x2_8);
	let t42 = words8(x2_12);
	let t43 = words8(x2_16);
	let t44 = words8(x2_20);
	for j in 0..32 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..32 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `sort_items`.
#[inline(never)]
pub(super) unsafe fn ia36614d9a366b542(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i532572bbce96310f(l, lid0, live, x0b, x0i);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		(x2.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = [Z; 8];
		return res;
	}
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = add64(t5, splat64(8u64));
	let t7 = [Z; 8];
	sta_u32(t6, live, t7);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b as *const u8, t8, 64);
	let t10 = splat(12u32);
	ifb4a740fdafe1cce(l, lid0, live, t9, t10);
	let t11 = ix_on(live, t3);
	let t12 = ld_u64(x1b as *const u8, t11, 64);
	let t13 = splat(24u32);
	ifb4a740fdafe1cce(l, lid0, live, t12, t13);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = splat(32u32);
	ifb4a740fdafe1cce(l, lid0, live, t15, t16);
	let t17 = iota(x0i);
	let t18 = ix_on(live, t17);
	res = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t18, 40);
	return res;
}

/// `sk_vlen`.
#[inline(never)]
pub(super) unsafe fn ia41c074faecf0fb3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = ge64(x0, splat64(128u64));
		let t1 = and_r(t0, live);
		if !(any(&t1)) { break; }
		let t2 = x1;
		x1 = (x1).wrapping_add(1u32);
		x0 = shr64(x0, ((7u64) as u32));
	}
	res = x1;
	return res;
}

/// `clif_f16_start`.
#[inline(always)]
pub(super) unsafe fn ia4bc271e0c6c3979(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ie0b151389bea2a32(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	res = ic66877c3eb8a5d9c(l, lid0, live, t0, (*((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 8) as *mut [uint32x4_t; 8])));
	return res;
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn ia5233aac5df961ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 56);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(((123i32) as u32));
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(56))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t19 {
							t19 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(56))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t19) { break; }
						let t20 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t22, 56);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 56);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(((125i32) as u32));
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !(any(&t15)) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t35, 56);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 56);
		let t47 = i41956e23d237f1ef(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 56);
		x6 = i1f7d6104ba746771(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = ix_on(live, t0);
			let t64 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t63, 56);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 56);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(((92i32) as u32));
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 56);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(((117i32) as u32));
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 56);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t89, 56);
				x7 = i41956e23d237f1ef(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 56);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8)) as usize as u64));
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i1f7d6104ba746771(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i1f7d6104ba746771(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `square_map_inner`.
#[inline(never)]
pub(super) unsafe fn ia52ae1ce1a8b9f8a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = splat64(((arg0) as usize as u64));
		let t11 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = if7427150a26a82ee(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = splat64(((arg0) as usize as u64));
		let t14 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t13, t14);
		let t15 = addrs_w(x11, live);
		let t16 = add64(x10, splat64(328u64));
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((328u64) as u64 as usize));
		x12 = ldj_u64(|j| (t17[j] as *const u8) as *const u8);
		let t18 = mul64(splat64(8u64), x12);
		let t19 = add64(splat64(16u64), t18);
		let t20 = add64(x11, splat64(320u64));
		let t21: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add((320u64) as u64 as usize));
		sta_u64(t20, live, t19);
		let t22 = add64(x11, splat64(328u64));
		let t23: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add((328u64) as u64 as usize));
		sta_u64(t22, live, x12);
		let t24 = add64(x10, splat64(336u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((336u64) as u64 as usize));
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t28 = cat_w(t26, t27);
		let t29 = add64(t24, t28);
		x13 = lda_u64(t29, live);
		let t30 = mul64(x13, x13);
		let t31 = mul64(t30, x13);
		let t32 = add64(x11, splat64(336u64));
		let t33: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add((336u64) as u64 as usize));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t36 = cat_w(t34, t35);
		let t37 = add64(t32, t36);
		sta_u64(t37, live, t31);
	}
}

/// `consolidate_stats_inner`.
#[inline(never)]
pub(super) unsafe fn ia6b8cf3d4609699f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i6a028b45a56b99f1(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((1i32) != 0));
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t22 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(((arg0) as usize as u64));
	let t27 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t30 = ia870210322eed996(l, lid0, splat(u32::MAX), (t16.as_ptr() as *const u8), 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t22.as_ptr() as *const u8), 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t28, t29, t33);
	let t35 = i9225d9aea2f3d601(l, lid0, splat(u32::MAX), (t16.as_ptr() as *const u8), 0u32);
	let t36 = i5b6da504ba9f24fe(l, lid0, splat(u32::MAX), x17, t35);
	i85fb3a1b42d8d193(l, lid0, x17, (t34.as_ptr() as *const u8), 0u32, (t36.as_ptr() as *const u8), 0u32, x13, x9, x10, arg8_x7);
}

/// `k0_args`.
#[inline(never)]
pub(super) unsafe fn ia723c6160b82215d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 48]; 32];
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x6 = splat64(((0i64) as u64));
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = i5475825ebef91c59(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		// Lanes part: each its own rounds.
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x7, t7);
		t6 = and_r(t6, t8);
		if !(any(&t6)) { break; }
		let mut t9 = [Z; 8];
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64(((x0b) as usize as u64)), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		let t15 = i49649507f09e4211(l, lid0, t6, t14, x7);
		let t16 = mvn_r(t15);
		let t17 = and_r(t6, t16);
		if any(&t17) {
			t9 = orr_r(t9, t17);
		}
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r]));
		if any(&t18) {
			loop {
				let t19 = words8(t18);
				for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t20 = ix_on(t18, t0);
				let t21 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t20, 200);
				let t22 = iota(0u32);
				let t23 = words8(t22);
				stj_u64(t18, t21, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 48));
				let t24 = cat_w(lo(x2), [Z; 8]);
				let t25 = words8(t22);
				stj_u64(t18, t24, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 48));
				let t26 = words8(t22);
				stj_u64(t18, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 48));
				let t27 = splat64(((((-1i32) as i64)) as u64));
				let t28 = words8(t22);
				stj_u64(t18, t27, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t28[j] as usize * 48));
				let t29 = add64(x6, splat64(((1i64) as u64)));
				let t30 = x6;
				x6 = bsl_w(t18, t29, x6);
				let t31 = words8(t22);
				stj_u64(t18, t30, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t31[j] as usize * 48));
				let t32 = cat_w(lo(x7), [Z; 8]);
				let t33 = words8(t22);
				stj_u64(t18, t32, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t33[j] as usize * 48));
				let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t22[r], vdupq_n_u32(48)));
				let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t22[r], vdupq_n_u32(48)));
				let t36 = cat_w(lo(t34), lo(t35));
				let t37 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t36);
				let t38 = cat_w(lo(t37), hi(t37));
				ib4accc27c4548351(l, lid0, t18, x1b, x1i, 2u32, t38);
				if !(((0i32) != 0)) { break; }
			}
			let mut t39 = t18;
			loop {
				x9 = i447ca9777f6865c8(l, lid0, t39, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t40 = cne_r(x9, t7);
				let t41 = and_r(t39, t40);
				{
					res = bsl_r(t41, x9, res);
					live = bic_r(live, t41);
				}
				t39 = and_r(t39, live);
				if any(&t39) {
					let t42 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t39 = and_r(t39, t42);
				}
				if !(any(&t39)) { break; }
			}
		}
		let t43 = and_r(t6, live);
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = add64(splat64(((x0b) as usize as u64)), t46);
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = i3d52022d1a64dcbf(l, lid0, t43, t48, x4, x7);
		x7 = bsl_r(t43, t49, x7);
		t6 = and_r(t6, live);
	}
	if any(&live) {
		let t50 = splat(4294967295u32);
		res = bsl_r(live, t50, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_pscan_items_inner`.
#[inline(never)]
pub(super) unsafe fn ia787e9ba7537ab03(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i9f6aff9af923d7f7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `atom_mix`.
#[inline(always)]
pub(super) unsafe fn ia858903c87028707(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = eor_r(x0, x1);
	x0 = mul64(t0, splat64(11400714819323198485u64));
	let t1 = shr64(x0, ((29u64) as u32));
	res = eor_r(x0, t1);
	return res;
}

/// `keys_of`.
#[inline(never)]
pub(super) unsafe fn ia870210322eed996(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	x3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64(24u64));
		let t7 = lda_u32(t6, live);
		let t8 = splat(x4);
		let t9 = clt_r(t8, t7);
		let t10 = and_r(t9, live);
		if !(any(&t10)) { break; }
		let t11 = ix_on(live, t3);
		let t12 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t11, 40);
		let t13 = ix_on(live, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		x5 = id6c2bbc0cacd21a8(l, lid0, live, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t24 = splat(x7);
			let t25 = clt_r(t24, x5);
			let t26 = and_r(t25, x6);
			let t27 = and_r(t26, live);
			if !(any(&t27)) { break; }
			let t28 = ix_on(live, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t32);
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r]));
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r]));
			let t37 = cat_w(t35, t36);
			let t38 = add64(t34, t37);
			let t39 = add64(t38, splat64((((x7) as u64)).wrapping_mul(4u64)));
			let t40 = lda_u32(t39, live);
			let t41 = splat(x7);
			x6 = ceq_r(t40, t41);
			let t42 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		x3 = orr_r(x3, x6);
		let t43 = ix_on(live, t1);
		let t44 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t43, 184);
		let t45 = t44;
		let t46 = splat(1u32);
		let t47 = add_r(t44, t46);
		let t48 = words8(t1);
		stj_u32(live, t47, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t48[j] as usize * 184));
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t51 = cat_w(lo(t49), lo(t50));
		let t52 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64)), t51);
		let t53 = cat_w(lo(t52), hi(t52));
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r]));
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r]));
		let t56 = cat_w(t54, t55);
		let t57 = add64(t53, t56);
		sta_u32(t57, live, x5);
		let t58 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t59 = splat(8u32);
	let t60 = cle_r(x2, t59);
	let t61 = mvn_r(x3);
	let t62 = and_r(t60, t61);
	let t63 = and_r(t62, live);
	if any(&t63) {
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t64 = splat(x8);
			let t65 = clt_r(t64, x2);
			let t66 = and_r(t65, live);
			if !(any(&t66)) { break; }
			let t67 = ix_on(live, t1);
			let t68 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t67, 184);
			let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t71 = cat_w(lo(t69), lo(t70));
			let t72 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t71);
			let t73 = cat_w(lo(t72), hi(t72));
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t68[r]));
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t68[r]));
			let t76 = cat_w(t74, t75);
			let t77 = add64(t73, t76);
			let t78 = add64(t77, splat64((((x8) as u64)).wrapping_mul(4u64)));
			let t79 = splat(x8);
			sta_u32(t78, live, t79);
			let t80 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t81 = ix_on(live, t1);
		let t82 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t81, 184);
		let t83 = t82;
		let t84 = splat(1u32);
		let t85 = add_r(t82, t84);
		let t86 = words8(t1);
		stj_u32(live, t85, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t86[j] as usize * 184));
		let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64)), t89);
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t83[r]));
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t83[r]));
		let t94 = cat_w(t92, t93);
		let t95 = add64(t91, t94);
		sta_u32(t95, live, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `delta_wide_grid`.
#[inline(never)]
pub(super) unsafe fn ia8785de5dfb9ce94(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = i00ea10e7fafad117(l, lid0, live, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < ((x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
		(x2.wrapping_add(((((3u32).wrapping_add(x4)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = (x3).wrapping_add((arg5.wrapping_add((((((((x4).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))).wrapping_add(((107u32) & (!(15u32))))).wrapping_add(64u32)).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	(x2.wrapping_add(((((3u32).wrapping_add((x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `replaced_one`.
#[inline(never)]
pub(super) unsafe fn ia9c238c1a5898f81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, x6: [uint32x4_t; 16], x7: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 112]; 32];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i1bcaf7f851e93a68(l, lid0, live, x2, x3);
	let t1 = splat(((0i32) as u32));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r])));
	let t3 = and_r(live, t2);
	{
		let t4 = [Z; 8];
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = [Z; 8];
		let t6 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
		let t7 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = i3eb043231fb7216a(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			// Lanes part: each its own rounds.
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = and_r(t15, t17);
			if !(any(&t15)) { break; }
			let t18 = i1677570950f7ca94(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = and_r(t15, t18);
			{
				res = bsl_r(t19, t5, res);
				live = bic_r(live, t19);
			}
			let t20 = and_r(t15, live);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t23);
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = i3eb043231fb7216a(l, lid0, t20, t25);
			t15 = and_r(t15, live);
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
				let t27 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words8(live);
				for j in 0..32 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t31);
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = i3eb043231fb7216a(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					// Lanes part: each its own rounds.
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = and_r(t34, t36);
					if !(any(&t34)) { break; }
					let t37 = i1677570950f7ca94(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = and_r(t34, t37);
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = and_r(t38, t39);
						if any(&t40) {
							x12 = 0u32;
							loop {
								// Rounds of one condition: every lane goes on.
								if !(((x12) < (x4))) { break; }
								let t41 = add_r(x7, x10);
								let t42 = splat64(((arg0) as usize as u64));
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = i31500248dace010b(l, lid0, t40, t42, t43, x11, t44);
								id90aa6635912d5e6(l, lid0, t40, x6, t41, x12, t45);
								let t46 = x12;
								x12 = (x12).wrapping_add(1u32);
							}
							let t47 = add_r(x7, x10);
							let t48 = splat(((-1i32) as u32));
							i8354c0011105e940(l, lid0, t40, x6, t47, t48);
						}
						let t49 = x10;
						x10 = sub_r(x10, t38);
					}
					let t50 = and_r(t34, live);
					let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t53);
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = i3eb043231fb7216a(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = if4695f1dfdeae7e0(l, lid0, live, arg0, x1);
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x13) < (x14))) { break; }
					let t56 = splat64(((arg0) as usize as u64));
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = ieb718425dbaaf159(l, lid0, live, t56, t57, t58);
					let t60 = and_r(live, t59);
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = and_r(t60, t61);
						if any(&t62) {
							x15 = 0u32;
							loop {
								// Rounds of one condition: every lane goes on.
								if !(((x15) < (x4))) { break; }
								let t63 = add_r(x7, x10);
								let t64 = splat64(((arg0) as usize as u64));
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = i31500248dace010b(l, lid0, t62, t64, t65, t66, t67);
								id90aa6635912d5e6(l, lid0, t62, x6, t63, x15, t68);
								let t69 = x15;
								x15 = (x15).wrapping_add(1u32);
							}
							let t70 = add_r(x7, x10);
							let t71 = splat(((-1i32) as u32));
							i8354c0011105e940(l, lid0, t62, x6, t70, t71);
						}
						let t72 = x10;
						x10 = sub_r(x10, t60);
					}
					let t73 = x13;
					x13 = (x13).wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = and_r(live, t74);
			{
				x16 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x16) < (x4))) { break; }
					let t76 = add_r(x7, x10);
					let t77 = splat(x16);
					let t78 = i660936b70cfa89db(l, lid0, t75, x2, x3, t77);
					id90aa6635912d5e6(l, lid0, t75, x6, t76, x16, t78);
					let t79 = x16;
					x16 = (x16).wrapping_add(1u32);
				}
				let t80 = add_r(x7, x10);
				let t81 = splat(((1i32) as u32));
				i8354c0011105e940(l, lid0, t75, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = add_r(x10, t82);
			res = bsl_r(live, t83, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `stat_items`.
#[inline(never)]
pub(super) unsafe fn iaa1c5ac16ab33bdf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12u64 as usize).wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24u64 as usize).wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12u64 as usize).wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24u64 as usize).wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12u64 as usize).wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24u64 as usize).wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (((a0).wrapping_mul(a1)).wrapping_add((a2).wrapping_mul(a3))).wrapping_add((a4).wrapping_mul(a5));
	return res;
}

/// `rel_seal`.
#[inline(never)]
pub(super) unsafe fn iaa658ab439775097(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = [Z; 8];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = [Z; 8];
		t2 = bsl_r(t3, t5, t2);
	}
	{
		t2 = bsl_r(t4, x2, t2);
	}
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t2[r], vdupq_n_u32(65535)));
	let t7: [uint32x4_t; 8] = lo(x1);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	let t9 = add64(t8, splat64(16u64));
	sta_u16(t9, live, t6);
	let t10 = ceq_r(x2, t0);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	let t16 = splat(32u32);
	let t17 = add_r(x1, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x0, cat_w(t18, [Z; 8]));
	sta_u32(t19, live, t11);
	let t20 = splat(36u32);
	let t21 = add_r(x1, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(x0, cat_w(t22, [Z; 8]));
	sta_u32(t23, live, x3);
	let t24 = iee18d63e4ba89977(l, lid0, live, x0, x1);
	let t25 = splat(12u32);
	let t26 = add_r(x1, t25);
	let t27: [uint32x4_t; 8] = lo(t26);
	let t28 = add64(x0, cat_w(t27, [Z; 8]));
	sta_u32(t28, live, t24);
	let t29 = splat(4u32);
	let t30 = add_r(x1, t29);
	let t31: [uint32x4_t; 8] = lo(t30);
	let t32 = add64(x0, cat_w(t31, [Z; 8]));
	let t33 = lda_u32(t32, live);
	let t34 = splat(1u32);
	let t35 = orr_r(t33, t34);
	sta_u32(t32, live, t35);
}

/// `cache_order`.
#[inline(never)]
pub(super) unsafe fn iaa9c4b69b782691b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((80u64) as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(splat64((((x2b).wrapping_add((64u64) as usize)) as usize as u64)), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	res = i04d8728aa9d62f35(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `sk_page_at`.
#[inline(never)]
pub(super) unsafe fn iaaaebcf6db95ecd5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(24u64));
	let t1 = lda_u64(t0, live);
	x2 = sub64(x1, t1);
	let t2 = add64(x0, splat64(24u64));
	let t3 = lda_u64(t2, live);
	let t4 = ge64s(x1, t3);
	let t5 = ge64s(x2, splat64(((0i64) as u64)));
	let t6 = and_r(t4, t5);
	let t7 = lt64s(x2, splat64(((4096i64) as u64)));
	let t8 = and_r(t6, t7);
	let mut t9 = [Z; 8];
	let t10 = and_r(live, t8);
	let t11 = bic_r(live, t8);
	{
		let t12: [uint32x4_t; 8] = lo(x2);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = splat(4294967295u32);
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `merge_rowsout_items_n`.
#[inline(never)]
pub(super) unsafe fn iaab8b3539e0a85ea(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = splat64(((arg0) as usize as u64));
	let t2 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i335cdf2d5e145d93(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(((t0.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 40);
	let t7 = i07cae3d296f5f096(l, lid0, live, t3, t6);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i8f5c2dc3a8947b95(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t17 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t21 = mul_r(t19, t20);
		let t22: [uint32x4_t; 8];
		let t23 = bits(&t14);
		if t23.count_ones() <= 2 {
			let t24 = words8(t16);
			let t25 = words8(t21);
			let mut t26 = [0u32; 32];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat(t24[j]);
				let t29 = splat(t25[j]);
				let t30 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t28, t29);
				t26[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs8(t26);
		} else {
			t22 = i2c2ad28c3ac66fa3(l, lid0, t14, t16, t21);
		}
		t12 = bsl_r(t14, t22, t12);
	}
	res = t12;
	return res;
}

/// `drop_part`.
#[inline(never)]
pub(super) unsafe fn iabeca27d059d8407(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: i32) -> [uint32x4_t; 8] {
	let mut x6: [[uint32x4_t; 8]; 65] = [[Z; 8]; 65];
	let mut x7: [[uint32x4_t; 8]; 65] = [[Z; 8]; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [[Z; 8]; 5];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x8 = [Z; 8];
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (x1))) { break; }
		let t0 = id9b66d3adb80867a(l, lid0, live, (x0b).wrapping_add(((((x9) as u64)).wrapping_mul(64u64)) as usize), x0i, x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = ((((x9) as u64)).wrapping_mul(4u64)) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = ((((x9) as u64)).wrapping_mul(4u64)) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = (x9).wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		// Lanes part: each its own rounds.
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = and_r(t7, t8);
		if !(any(&t7)) { break; }
		let mut t9 = [Z; 8];
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x12) < (x1))) { break; }
			let t11 = ((((x12) as u64)).wrapping_mul(4u64)) as usize / 4;
			let t12 = ((((x12) as u64)).wrapping_mul(4u64)) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = and_r(t7, t13);
			let mut t15: [uint32x4_t; 8] = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = bic_r(t14, t16);
				let mut t18: [uint32x4_t; 8] = t16;
				if any(&t17) {
					let t19 = ((((x12) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t20 = iota(x0i);
					let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(4160)));
					let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(4160)));
					let t23 = cat_w(lo(t21), lo(t22));
					let t24 = add64(splat64(((x0b) as usize as u64)), t23);
					let t25 = cat_w(lo(t24), hi(t24));
					let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
					let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
					let t28 = cat_w(t26, t27);
					let t29 = add64(t25, t28);
					let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t32 = cat_w(t30, t31);
					let t33: [u32; 32] = words8(t17);
					let t34: [u32; 32] = core::array::from_fn(|j| if t33[j] != 0 { let e = words8(lo(t32))[j] / 4; assert!(e < 65); e } else { 0 });
					let t35 = regs8(core::array::from_fn(|j| *((x6).as_ptr() as *const u32).add(t34[j] as usize * 32 + j)));
					let t36 = ieb12ebb08297ed08(l, lid0, t17, (x0b).wrapping_add(((((x12) as u64)).wrapping_mul(64u64)) as usize), x0i, x6[t19], t29, t35);
					t18 = bsl_r(t17, t36, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t37 = and_r(t7, t15);
			{
				let t38 = splat(x12);
				x11 = bsl_r(t37, t38, x11);
			}
			let t39 = x12;
			x12 = (x12).wrapping_add(1u32);
		}
		let t40 = ceq_r(x11, t10);
		let t41 = and_r(t7, t40);
		{
			res = bsl_r(t41, x8, res);
			live = bic_r(live, t41);
		}
		let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r]));
		if any(&t42) {
			let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
			let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
			let t45 = cat_w(t43, t44);
			let t46: [u32; 32] = words8(t42);
			let t47: [u32; 32] = core::array::from_fn(|j| if t46[j] != 0 { let e = words8(lo(t45))[j] / 4; assert!(e < 65); e } else { 0 });
			let t48 = regs8(core::array::from_fn(|j| *((x6).as_ptr() as *const u32).add(t47[j] as usize * 32 + j)));
			let t49 = t48;
			let t50 = splat(1u32);
			let t51 = add_r(t48, t50);
			let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
			let t54 = cat_w(t52, t53);
			let t55: [u32; 32] = words8(t42);
			let t56: [u32; 32] = core::array::from_fn(|j| if t55[j] != 0 { let e = words8(lo(t54))[j] / 4; assert!(e < 65); e } else { 0 });
			let t57: [u32; 32] = words8(t42);
			let t58 = words8(t51);
			for j in 0..32 { if t57[j] != 0 { for h in 0..1 { *((x6).as_mut_ptr() as *mut u32).add(t56[j] as usize * 32 + h * 32 + j) = t58[h * 32 + j]; } } }
			x13 = t49;
			let t59 = ie22636926cbb934d(l, lid0, t42, x0b, x0i, x11, x2, x13);
			let t60 = and_r(t42, t59);
			if any(&t60) {
				t9 = orr_r(t9, t60);
			}
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t9[r]));
			if any(&t61) {
				let t62 = ne64(x3, splat64(0u64));
				let t63 = and_r(t62, t61);
				if any(&t63) {
					x14 = 0u32;
					let mut t64 = t61;
					loop {
						// Lanes part: each its own rounds.
						let t65 = iota(x0i);
						let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160)));
						let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160)));
						let t68 = cat_w(lo(t66), lo(t67));
						let t69 = add64(splat64(((x0b) as usize as u64)), t68);
						let t70 = cat_w(lo(t69), hi(t69));
						let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
						let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
						let t73 = cat_w(t71, t72);
						let t74 = add64(t70, t73);
						let t75 = add64(t74, splat64(44u64));
						let t76 = lda_u32(t75, t64);
						let t77 = splat(x14);
						let t78 = clt_r(t77, t76);
						t64 = and_r(t64, t78);
						if !(any(&t64)) { break; }
						let t79 = add_r(x4, x8);
						let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160)));
						let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160)));
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = add64(splat64(((x0b) as usize as u64)), t82);
						let t84 = cat_w(lo(t83), hi(t83));
						let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
						let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
						let t87 = cat_w(t85, t86);
						let t88 = add64(t84, t87);
						let t89 = splat(x14);
						let t90 = i261b1478fc95092d(l, lid0, t64, t88, x13, t89);
						i7849c5cca2f2af3c(l, lid0, t64, x3, t79, x14, t90);
						let t91 = and_r(t64, live);
						let t92 = x14;
						x14 = (x14).wrapping_add(1u32);
					}
					let t93 = add_r(x4, x8);
					let t94 = splat(((x5) as u32));
					i8354c0011105e940(l, lid0, t61, x3, t93, t94);
				}
				let t95 = x8;
				x8 = sub_r(x8, t61);
			}
		}
		let t96 = and_r(t7, live);
		t7 = and_r(t7, live);
	}
	res
}

/// `k0_pass_scan_items_n`.
#[inline(always)]
pub(super) unsafe fn iabf8a19d797feadd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_nodes`.
#[inline(never)]
pub(super) unsafe fn iacf08d2b2463a6c2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x2);
	let t2 = splat(3u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x1, cat_w(t7, [Z; 8]));
	let t9 = lda_u64(t8, live);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = if7427150a26a82ee(l, lid0, live, t11, t10);
	let t13 = add64(t12, splat64(328u64));
	let t14 = lda_u64(t13, live);
	res = lo(t14);
	return res;
}

/// `clif_f16_number`.
#[inline(never)]
pub(super) unsafe fn iad81d0833781dc49(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = i5e6d587efb31dd87(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = and_r(live, t5);
	{
		res = bsl_r(t6, x3, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t7 = i3b03f44e20957b99(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = sub_r(x3, x4);
		let t9 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = mul_r(t8, t9);
		let t11 = add_r(x4, t10);
		let t12 = add_r(t11, x5);
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_stats_items_inner`.
#[inline(never)]
pub(super) unsafe fn iadaa6687efec9d64(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i90a86e4b62283e86(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_sg_shuffle_up_u64`.
#[inline(never)]
pub(super) unsafe fn iadf79724ebd4bb05(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	x2 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, ((32u64) as u32));
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), t2, x1);
	let t3: [uint32x4_t; 8] = lo(x3);
	let t4 = shl64(cat_w(t3, [Z; 8]), ((32u64) as u32));
	let t5: [uint32x4_t; 8] = lo(x2);
	res = orr_r(t4, cat_w(t5, [Z; 8]));
	return res;
}

/// `replace_rows_replace_items_inner`.
#[inline(never)]
pub(super) unsafe fn iae5dc1d17ff8f2c6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i064c35ef319d2115(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn iae7982b2505b1af1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x10 = [Z; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [[Z; 16]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 32u32);
	x4 = add64(x3, t0);
	x5 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 48u32);
	x6 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, x5);
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = mul64(splat64(8u64), x8);
		let t7 = add64(x6, t6);
		let t8 = add64(t5, t7);
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = and_r(t1, t9);
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t1, live);
		if any(&t12) {
			let t13: [uint32x4_t; 8] = lo(x9);
			let t14 = splat(1u32);
			x10 = sub_r(t13, t14);
			let t15 = and_r(x9, splat64(18446744069414584320u64));
			let t16 = eq64(t15, x7);
			let t17: [uint32x4_t; 8] = lo(x10);
			let t18 = ge64(cat_w(t17, [Z; 8]), x3);
			let t19 = and_r(t16, t18);
			let t20: [uint32x4_t; 8] = lo(x10);
			let t21 = lt64(cat_w(t20, [Z; 8]), x4);
			let t22 = and_r(t19, t21);
			let t23 = and_r(t12, t22);
			let mut t24: [uint32x4_t; 8] = t22;
			if any(&t23) {
				let t25: [uint32x4_t; 8] = lo(x10);
				let t26 = sub64(cat_w(t25, [Z; 8]), x3);
				let t27 = ife2980b2005b82f9(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = and_r(t12, t24);
			{
				res = bsl_r(t28, x10, res);
				live = bic_r(live, t28);
			}
		}
		let t29 = and_r(t1, live);
		let t30 = add64(x8, splat64(1u64));
		x8 = and_r(t30, x5);
		t1 = and_r(t1, live);
	}
	res
}

/// `rel_put`.
#[inline(always)]
pub(super) unsafe fn iaec0528b6f648116(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4: [uint32x4_t; 16]) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	let t3 = iccf51d6c2c99c6bd(l, lid0, live, x0, t2, x2, x3, x4);
}

/// `k0_item`.
#[inline(never)]
pub(super) unsafe fn iaf03e1f6f270ce3f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: [uint32x4_t; 8], x4b: *const u8, x4i: u32, x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = if7427150a26a82ee(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i8e0ded937e120bda(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = if7427150a26a82ee(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	let t7 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t8 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = mul_r(t9, t8);
	let t11 = add_r(t7, t10);
	let t12 = splat(2u32);
	let t13 = mul_r(t12, x3);
	let t14 = [Z; 8];
	let t15 = add_r(t13, t14);
	let t16 = splat(4u32);
	let t17 = mul_r(t16, t15);
	let t18 = add_r(t11, t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20 = add64(x6, cat_w(t19, [Z; 8]));
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t22 = if776546995c2e081(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t23 = words8(live);
	for j in 0..32 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((((x4i).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t24 = ie796b11575408d11(l, lid0, live, x7, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t25 = iota(x4i);
	let t26 = words8(t25);
	stj_u64(live, t24, |j| ((x4b).wrapping_add((168u64) as usize) as *mut u8).add(t26[j] as usize * 200));
	let t27 = add64(x6, splat64(384u64));
	let t28: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((384u64) as u64 as usize));
	let t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t30 = cat_w(lo(t29), [Z; 8]);
	let t31 = words8(t25);
	stj_u64(live, t30, |j| ((x4b).wrapping_add((176u64) as usize) as *mut u8).add(t31[j] as usize * 200));
	let t32 = add64(x6, splat64(388u64));
	let t33: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((388u64) as u64 as usize));
	let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
	let t35 = cat_w(lo(t34), [Z; 8]);
	let t36 = words8(t25);
	stj_u64(live, t35, |j| ((x4b).wrapping_add((184u64) as usize) as *mut u8).add(t36[j] as usize * 200));
	let t37 = add64(x6, splat64(392u64));
	let t38: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((392u64) as u64 as usize));
	let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
	let t40 = cat_w(lo(t39), [Z; 8]);
	let t41 = words8(t25);
	stj_u64(live, t40, |j| ((x4b).wrapping_add((192u64) as usize) as *mut u8).add(t41[j] as usize * 200));
	let t42 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t43 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t44 = mul_r(t9, t43);
	let t45 = add_r(t42, t44);
	let t46 = mul_r(t12, x3);
	let t47 = splat(1u32);
	let t48 = add_r(t46, t47);
	let t49 = mul_r(t16, t48);
	let t50 = add_r(t45, t49);
	let t51: [uint32x4_t; 8] = lo(t50);
	let t52 = add64(x6, cat_w(t51, [Z; 8]));
	res = lda_u32(t52, live);
	return res;
}

/// `sk_clear_form`.
#[inline(never)]
pub(super) unsafe fn ib0292892afb2e7a1(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32, x5: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x6 = [Z; 8];
	let mut live = splat(u32::MAX);
	let t0 = sub_r(x3, x2);
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = mvn_r(t2);
	{
		let t5 = splat(1u32);
		let t6 = add_r(x2, t5);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = add64(x1, cat_w(t7, [Z; 8]));
		let t9 = lda_u8(t8, t2);
		t3 = bsl_r(t2, t9, t3);
	}
	{
		let t10 = splat(4294967295u32);
		t3 = bsl_r(t4, t10, t3);
	}
	x6 = t3;
	let t11 = splat(1u32);
	let t12 = ceq_r(x6, t11);
	if any(&t12) {
		x7 = x4;
		loop {
			// Full rounds: every lane goes on.
			let t13 = iota(x7);
			let t14 = splat(4096u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = add64(x0, splat64(2384u64));
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r]));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r]));
			let t19 = cat_w(t17, t18);
			let t20 = add64(t16, t19);
			let t21 = [Z; 8];
			staf_u32(t20, t21);
			x7 = x7.wrapping_add(x5);
		}
		let mut t22 = live;
		loop {
			// Lanes part: each its own rounds.
			let t23 = iota(x7);
			let t24 = splat(4096u32);
			let t25 = clt_r(t23, t24);
			t22 = and_r(t22, t25);
			if !(any(&t22)) { break; }
			let t26 = add64(x0, splat64(2384u64));
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t23[r]));
			let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t23[r]));
			let t29 = cat_w(t27, t28);
			let t30 = add64(t26, t29);
			let t31 = [Z; 8];
			sta_u32(t30, t22, t31);
			let t32 = and_r(t22, live);
			x7 = x7.wrapping_add(x5);
		}
	}
	let t33 = splat(3u32);
	let t34 = ceq_r(x6, t33);
	if any(&t34) {
		x8 = x4;
		loop {
			// Full rounds: every lane goes on.
			let t35 = iota(x8);
			let t36 = splat(8192u32);
			let t37 = clt_r(t35, t36);
			if !all(&t37) { break; }
			let t38 = add64(x0, splat64(51536u64));
			let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t35[r]));
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t35[r]));
			let t41 = cat_w(t39, t40);
			let t42 = add64(t38, t41);
			let t43 = [Z; 8];
			staf_u32(t42, t43);
			x8 = x8.wrapping_add(x5);
		}
		let mut t44 = live;
		loop {
			// Lanes part: each its own rounds.
			let t45 = iota(x8);
			let t46 = splat(8192u32);
			let t47 = clt_r(t45, t46);
			t44 = and_r(t44, t47);
			if !(any(&t44)) { break; }
			let t48 = add64(x0, splat64(51536u64));
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r]));
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r]));
			let t51 = cat_w(t49, t50);
			let t52 = add64(t48, t51);
			let t53 = [Z; 8];
			sta_u32(t52, t44, t53);
			let t54 = and_r(t44, live);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `delta_set_grid`.
#[inline(never)]
pub(super) unsafe fn ib0c3144fc9ed2ef8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    (x0.wrapping_add(((((0u32).wrapping_add((x1 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x2)[j]);
	}
	let t1: u32;
	if (((x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (0u32)) {
		let t2 = (bits(&live).trailing_zeros() as usize).min(31);
		let t3 = words8(x2);
		t1 = { let j = t2; t3[j] };
	} else {
		let t4 = splat(32u32);
		let t5 = add_r(x2, t4);
		let t6 = splat(1u32);
		let t7 = sub_r(t5, t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-5)));
		let t9 = (bits(&live).trailing_zeros() as usize).min(31);
		let t10 = words8(t8);
		t1 = { let j = t9; t10[j] };
	}
	(x0.wrapping_add(((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_xpasses_more`.
#[inline(never)]
pub(super) unsafe fn ib135dc1c6a9887dd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = splat64(((arg0) as usize as u64));
	let t2 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i335cdf2d5e145d93(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(((t0.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 40);
	let t7 = i07cae3d296f5f096(l, lid0, live, t3, t6);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let t12 = and_r(t11, live);
	if any(&t12) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i8f5c2dc3a8947b95(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let t16 = splat(24u32);
	x9 = i1841cd4003c69111(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = ia870210322eed996(l, lid0, live, (t0.as_ptr() as *const u8), 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = i700a268a2eaa4296(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let t23 = mul_r(t21, t22);
	let t24 = splat(32u32);
	x10 = i1841cd4003c69111(l, lid0, live, t18, t24, t23);
	res = orr_r(x9, x10);
	return res;
}


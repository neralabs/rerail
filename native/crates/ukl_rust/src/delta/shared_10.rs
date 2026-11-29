//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_xpasses_inner`.
#[inline(never)]
pub(super) unsafe fn i83f53fae5158d3fa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x14] = [[Z; 8]; 4];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((0i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t51: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
			let t53 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t53, t52);
			let t54 = addrs_w(x12, live);
			let t55 = add64(arg1_w, splat64((2u64).wrapping_mul(4u64)));
			let t56: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let t57 = ldj_u32(|j| (t56[j] as *const u8) as *const u8);
			let t58 = splat64(((arg0) as usize as u64));
			let t59 = if7427150a26a82ee(l, lid0, live, t58, t57);
			let t60 = ix_on(live, t46);
			let t61 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t60, 40);
			let t62 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t63 = ix_on(live, t46);
			let t64 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 184);
			let t65 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t66 = mul_r(t64, t65);
			let t67 = i543239df0bdaf391(l, lid0, live, t59, t61, t66);
			let t68 = ix_on(live, t46);
			let t69 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t68, 64);
			let t70 = i8f5c2dc3a8947b95(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t71 = splat(24u32);
			x14 = ief2a7f47b6ddd250(l, lid0, live, t69, t71, t70);
			let t72 = clt_r(x9, x14);
			let t73 = and_r(live, t72);
			if any(&t73) {
				let t74 = ieea71350138890cb(l, lid0, t73, (t49.as_ptr() as *const u8), 0u32);
				let t75 = ix_on(t73, t46);
				let t76 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t75, 64);
				let t77 = ix_on(t73, t46);
				let t78 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t77, 64);
				let t79 = ix_on(t73, t46);
				let t80 = ld_u32(((t49.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t79, 64);
				let t81 = ix_on(t73, t46);
				let t82 = ld_u32(((t49.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t81, 64);
				let t83 = i8f5c2dc3a8947b95(l, lid0, t73, (t49.as_ptr() as *const u8), 0u32);
				i89000fd6eb4fcef9(l, lid0, t73, (t74.as_ptr() as *const u8), 0u32, t76, 24u32, t78, t80, t82, t83, x9);
			}
			let t84 = bic_r(live, t72);
			if any(&t84) {
				let t85 = i1f937ad230ade49f(l, lid0, t84, (t40.as_ptr() as *const u8), 0u32, x12);
				let t86 = i0e149bdfb55197f2(l, lid0, t84, (t67.as_ptr() as *const u8), 0u32, (t85.as_ptr() as *const u8), 0u32);
				let t87 = ix_on(t84, t46);
				let t88 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t87, 64);
				let t89 = ix_on(t84, t46);
				let t90 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t89, 40);
				let t91 = ix_on(t84, t46);
				let t92 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t91, 40);
				let t93 = ix_on(t84, t46);
				let t94 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t93, 40);
				let t95 = i59cad0beffe4ce0c(l, lid0, t84, (t40.as_ptr() as *const u8), 0u32);
				let t96 = ix_on(t84, t46);
				let t97 = ld_u32((t95.as_ptr() as *const u8) as *const u8, t96, 184);
				let t98 = i700a268a2eaa4296(l, lid0, t84, (t49.as_ptr() as *const u8), 0u32);
				let t99 = mul_r(t97, t98);
				let t100 = sub_r(x9, x14);
				i2860ca4a605641d4(l, lid0, t84, (t86.as_ptr() as *const u8), 0u32, t88, 32u32, t90, t92, t94, t99, t100);
			}
		}
	}
}

/// `drop_parts_drop_items_n`.
#[inline(always)]
pub(super) unsafe fn i83f6766475c279f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i8472aaf2028e7d63(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	i6ec9e45baf2c6f17(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = ic1149f1f04a29b47(l, lid0, live, t4, x1, x2);
	return res;
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn i8496cafe75f9d9c3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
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
						let mut t19: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t19 {
							t19 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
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
			let t23 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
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
		let t36 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t35, 32);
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
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 32);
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
		let t52 = ld_u64(x0b as *const u8, t51, 32);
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
			let t64 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t63, 32);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 32);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(((92i32) as u32));
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 32);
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
				let t86 = ld_u64(x0b as *const u8, t85, 32);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t89, 32);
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
					let t96 = ld_u64(x0b as *const u8, t95, 32);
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

/// `consolidate_sketch_inner`.
#[inline(never)]
pub(super) unsafe fn i84b399adc5a67003(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg1) as usize as u64));
	let t28 = splat64(((arg2) as usize as u64));
	let t29 = ib8fc55fb9ed5af71(l, lid0, splat(u32::MAX), arg0, t27, t28, ((1i32) != 0));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = iota(0u32);
	let t34 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t35 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t32, t34);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	let t39 = splat64(((arg0) as usize as u64));
	let t40 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t41 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t39, t40);
	ie4df052e24c40353(l, lid0, (t29.as_ptr() as *const u8), 0u32, x17, t41, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `consolidate_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn i84ce8bdf91725a62(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = ib41bc70139ba6a39(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = ib41bc70139ba6a39(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = ib41bc70139ba6a39(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = ib41bc70139ba6a39(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `cache_open_open_items_inner`.
#[inline(never)]
pub(super) unsafe fn i85911bae5faf0a19(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i14fa43374e97afce(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = i14fa43374e97afce(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = i14fa43374e97afce(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = i14fa43374e97afce(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_word_at`.
#[inline(always)]
pub(super) unsafe fn i859f495cc828a1fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = add64(x0, x1);
	return res;
}

/// `square_map_items_inner`.
#[inline(never)]
pub(super) unsafe fn i864060f9a2e8e3fd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i49cede52022dae08(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i49cede52022dae08(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i49cede52022dae08(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i49cede52022dae08(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `state_first`.
#[inline(never)]
pub(super) unsafe fn i87646a3b86105015(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, x2, x3);
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	res = i92188b4c0cf2cf9b(l, lid0, live, t6);
	return res;
}

/// `order_fences_inner`.
#[inline(never)]
pub(super) unsafe fn i87d5cc2b11e9981b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = i3d60db828b02a516(l, lid0, live, arg0, arg1_w, arg2_w);
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			x11 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t45 = addrs_w(x11, live);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t47, 128);
			let t49 = splat(4u32);
			let t50 = mul_r(t49, x9);
			let t51 = splat(64u32);
			let t52 = mul_r(t50, t51);
			let t53 = add_r(t48, t52);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55 = add64(x11, cat_w(t54, [Z; 8]));
			let t56 = lda_u32(t55, live);
			let t57 = ix_on(live, t46);
			let t58 = ld_u32((((t40.as_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t57, 128);
			let t59 = i58cb83c53a42fa8b(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, t56, t58);
			let t60 = ix_on(live, t46);
			let t61 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t60, 128);
			let t62 = splat(8u32);
			let t63 = mul_r(t62, x9);
			let t64 = add_r(t61, t63);
			let t65: [uint32x4_t; 8] = lo(t64);
			let t66 = add64(x11, cat_w(t65, [Z; 8]));
			sta_u64(t66, live, t59);
		}
	}
}

/// `clif_f16_ld`.
#[inline(always)]
pub(super) unsafe fn i885df60e8180445f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i107bf8d4a6a77064(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `rr_next`.
#[inline(never)]
pub(super) unsafe fn i887486117567ae7f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = id495752ca59917b2(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = id495752ca59917b2(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t3 = clt_r(x3, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_r(t5, x3, t4);
	}
	{
		let t7 = splat(4294967295u32);
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `part_of`.
#[inline(never)]
pub(super) unsafe fn i888135a2398bf175(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(4u64));
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat64(((0i64) as u64));
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = mul_r(t15, x2);
		let t17 = add_r(t14, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(t12, cat_w(t18, [Z; 8]));
		let t20 = lda_u32(t19, t8);
		let t21 = ic48c5e11a7c1426e(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `rr_sym_value`.
#[inline(never)]
pub(super) unsafe fn i88a389af1c06711e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i02002c7a33a06b8c(l, lid0, live, &mut (*x0), x1);
	let t1 = add64(t0, splat64(4u64));
	let t2 = add64((*x0)[2], t1);
	res = lda_u32(t2, live);
	return res;
}

/// `rel_open`.
#[inline(never)]
pub(super) unsafe fn i88aad404a4fe4313(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: bool) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x13] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = add_r(x3, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x6 = lda_u32(t3, live);
	let t4 = splat(1u32);
	let t5 = cgt_r(x6, t4);
	let mut t6 = [Z; 8];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		t6 = bsl_r(t7, x6, t6);
	}
	{
		t6 = bsl_r(t8, t4, t6);
	}
	x7 = t6;
	let t9 = splat(16u32);
	let t10 = cgt_r(x4, t9);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		t11 = bsl_r(t12, x4, t11);
	}
	{
		t11 = bsl_r(t13, t9, t11);
	}
	x8 = t11;
	let t14 = mul_r(t9, x7);
	let t15 = splat(8u32);
	x9 = i0c719edf2f668735(l, lid0, live, arg5, x2, t14, t15);
	let t16 = splat(120u32);
	let t17 = mul_r(t16, x8);
	x10 = i0c719edf2f668735(l, lid0, live, arg5, x2, t17, t15);
	let t18 = splat(4294967295u32);
	let t19 = ceq_r(x9, t18);
	let t20 = ceq_r(x10, t18);
	let t21 = orr_r(t19, t20);
	let t22 = and_r(live, t21);
	{
		let t23 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = bic_r(live, t22);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t24 = live;
		loop {
			// Lanes part: each its own rounds.
			let t25 = splat(x11);
			let t26 = clt_r(t25, x6);
			t24 = and_r(t24, t26);
			if !(any(&t24)) { break; }
			let t27 = splat((16u32).wrapping_mul(x11));
			let t28 = add_r(x9, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = add64(x0, cat_w(t29, [Z; 8]));
			let t31 = splat64(((9223372036854775807i64) as u64));
			sta_u64(t30, t24, t31);
			let t32 = splat((16u32).wrapping_mul(x11));
			let t33 = add_r(x9, t32);
			let t34 = add_r(t33, t15);
			let t35: [uint32x4_t; 8] = lo(t34);
			let t36 = add64(x0, cat_w(t35, [Z; 8]));
			let t37 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
			sta_u64(t36, t24, t37);
			let t38 = and_r(t24, live);
			let t39 = x11;
			x11 = (x11).wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t40 = mul_r(t16, x8);
			let t41 = splat(x12);
			let t42 = clt_r(t41, t40);
			let t43 = and_r(t42, live);
			if !(any(&t43)) { break; }
			let t44 = splat(x12);
			let t45 = add_r(x10, t44);
			let t46: [uint32x4_t; 8] = lo(t45);
			let t47 = add64(x0, cat_w(t46, [Z; 8]));
			let t48 = splat64(0u64);
			sta_u64(t47, live, t48);
			x12 = (x12).wrapping_add(8u32);
		}
		let t49 = add_r(x3, t16);
		i4dd4f7cf869276c5(l, lid0, live, x0, t49, x9, x6, 8u32);
		let t50 = splat(112u32);
		let t51 = add_r(x3, t50);
		i4dd4f7cf869276c5(l, lid0, live, x0, t51, x10, x8, 8u32);
		if x5 {
			let t52 = mul_r(t15, x7);
			x13 = i0c719edf2f668735(l, lid0, live, arg5, x2, t52, t15);
			let t53 = ceq_r(x13, t18);
			let t54 = and_r(live, t53);
			{
				let t55 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t54, t55, res);
				live = bic_r(live, t54);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t56 = live;
				loop {
					// Lanes part: each its own rounds.
					let t57 = splat(x14);
					let t58 = clt_r(t57, x7);
					t56 = and_r(t56, t58);
					if !(any(&t56)) { break; }
					let t59 = splat((8u32).wrapping_mul(x14));
					let t60 = add_r(x13, t59);
					let t61: [uint32x4_t; 8] = lo(t60);
					let t62 = add64(x0, cat_w(t61, [Z; 8]));
					let t63 = splat64(0u64);
					sta_u64(t62, t56, t63);
					let t64 = and_r(t56, live);
					let t65 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				let t66 = splat(216u32);
				let t67 = add_r(x3, t66);
				let t68 = mul_r(t15, x6);
				i4dd4f7cf869276c5(l, lid0, live, x0, t67, x13, t68, 1u32);
			}
		}
		if any(&live) {
			let t69 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t69, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `phase_gone`.
#[inline(never)]
pub(super) unsafe fn i88ea56770d9906b2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) {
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
		let t34 = i888135a2398bf175(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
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

/// `kill_place_pass`.
#[inline(never)]
pub(super) unsafe fn i89000fd6eb4fcef9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i2f55bcabb67d7702(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7576c41317915b29(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x7);
	let t4 = add_r(x8, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x3, cat_w(t5, [Z; 8]));
	let t7 = lda_u32(t6, live);
	let t8 = add64(x1, splat64(((x2) as u64)));
	let t9 = lda_u32(t8, live);
	let t10 = i470fb7775e1d9bf9(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `phase_open`.
#[inline(never)]
pub(super) unsafe fn i892f787e3b40d840(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3b: *const u8, x3i: u32, x4: u32, arg5: *const u8) {
	let mut x10: [[uint32x4_t; 8]; 16] = [[Z; 8]; 16];
	let mut x12 = [[0u8; 24]; 32];
	let mut x13 = [[0u8; 8]; 32];
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x14, mut x15, mut x16, mut x17_36] = [[Z; 8]; 8];
	let mut live = k;
	if !any(&live) { return; }
	x6 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	x7 = i8f5c2dc3a8947b95(l, lid0, live, x1b, x1i);
	x8 = i700a268a2eaa4296(l, lid0, live, x1b, x1i);
	x9 = sub_r(x7, x8);
	x11 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x11);
		let t1 = clt_r(t0, x6);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64((((32u32).wrapping_add(x11)) as u64)));
		let t7 = lda_u8(t6, live);
		let t8 = splat(1u32);
		let t9 = ceq_r(t7, t8);
		let mut t10 = [Z; 8];
		let t11 = and_r(live, t9);
		let t12 = bic_r(live, t9);
		{
			let t13 = splat(8u32);
			t10 = bsl_r(t11, t13, t10);
		}
		{
			let t14 = splat(65540u32);
			t10 = bsl_r(t12, t14, t10);
		}
		let t15 = ((((x11) as u64)).wrapping_mul(4u64)) as usize / 4;
		x10[t15] = bsl_r(live, t10, x10[t15]);
		let t16 = x11;
		x11 = (x11).wrapping_add(1u32);
	}
	let t17 = words8(live);
	for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t18 = splat(65540u32);
	let t19 = iota(0u32);
	let t20 = words8(t19);
	stj_u32(live, t18, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t20[j] as usize * 24));
	let t21 = splat(8u32);
	let t22 = words8(t19);
	stj_u32(live, t21, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t22[j] as usize * 24));
	let t23 = splat(4u32);
	let t24 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t24[j] as usize * 24));
	let t25 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t25[j] as usize * 24));
	let t26 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 24));
	let t27 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t27[j] as usize * 24));
	let t28 = words8(live);
	for j in 0..32 { if t28[j] != 0 { core::ptr::write_bytes(((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *mut u8, 0, 8); } }
	let t29 = words8(t19);
	stj_u32(live, t18, |j| ((x13.as_mut_ptr() as *const u8) as *mut u8).add(t29[j] as usize * 8));
	let t30 = words8(t19);
	stj_u32(live, t23, |j| ((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t30[j] as usize * 8));
	let t31 = iota(x0i);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t32, 40);
	let t34 = add64(t33, splat64(48u64));
	let t35 = lda_u8(t34, live);
	x14 = i63b2efd026121198(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t35, x8);
	let t36 = splat(6u32);
	let t37 = [Z; 8];
	x15 = if2a28c9b4447e710(l, lid0, live, x2, arg5, 1u32, (x12.as_mut_ptr() as *const u8), 0u32, t36, t37, x7);
	let t38 = splat(2u32);
	x16 = if50177ae6240741d(l, lid0, live, x2, arg5, 1u32, (x13.as_mut_ptr() as *const u8), 0u32, t38, t37, x9);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x14, t39);
	let t41 = ceq_r(x15, t39);
	let t42 = orr_r(t40, t41);
	let t43 = ceq_r(x16, t39);
	let t44 = orr_r(t42, t43);
	let t45 = and_r(live, t44);
	{
		live = bic_r(live, t45);
	}
	if any(&live) {
		let t46 = ix_on(live, t31);
		let t47 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t46, 40);
		let t48 = cne_r(t47, t39);
		let t49 = and_r(t48, live);
		if any(&t49) {
			let t50 = ix_on(live, t31);
			let t51 = ld_u64(x0b as *const u8, t50, 40);
			let t52 = ix_on(live, t31);
			let t53 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t52, 40);
			let t54 = if8422deec4cd9356(l, lid0, live, t51, t53);
			let t55 = ix_on(live, t19);
			x17_36 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(36) as *const u8, t55, 64);
			let t56 = ix_on(live, t31);
			let t57 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t56, 40);
			let t58 = ix_on(live, t31);
			let t59 = ld_u64(x0b as *const u8, t58, 40);
			let t60 = ix_on(live, t31);
			let t61 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t60, 40);
			let t62 = i335cdf2d5e145d93(l, lid0, live, t59, t61);
			let t63 = add64(t62, splat64(336u64));
			let t64 = lda_u64(t63, live);
			let t65: [uint32x4_t; 8] = lo(t64);
			i68d3929c0d4545d6(l, lid0, live, x2, x14, t57, t65, x17_36);
		}
		let t66 = ia870210322eed996(l, lid0, live, x0b, x0i);
		let t67 = ix_on(live, t19);
		let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
		let t69 = i88aad404a4fe4313(l, lid0, live, x2, arg5, 1u32, x14, t68, ((1i32) != 0));
		let t70 = mvn_r(t69);
		let t71 = bic_r(live, t70);
		let mut t72: [uint32x4_t; 8] = t70;
		if any(&t71) {
			let t73 = i88aad404a4fe4313(l, lid0, t71, x2, arg5, 1u32, x15, t37, ((0i32) != 0));
			let t74 = mvn_r(t73);
			t72 = bsl_r(t71, t74, t72);
		}
		let t75 = bic_r(live, t72);
		let mut t76: [uint32x4_t; 8] = t72;
		if any(&t75) {
			let t77 = i88aad404a4fe4313(l, lid0, t75, x2, arg5, 1u32, x16, t37, ((0i32) != 0));
			let t78 = mvn_r(t77);
			t76 = bsl_r(t75, t78, t76);
		}
		let t79 = and_r(live, t76);
		{
			live = bic_r(live, t79);
		}
		if any(&live) {
			let t80 = if1c5b7da6caea84c(l, lid0, live, x2, arg5, 1u32, x14, x8);
			let t81 = mvn_r(t80);
			let t82 = bic_r(live, t81);
			let mut t83: [uint32x4_t; 8] = t81;
			if any(&t82) {
				let t84 = if1c5b7da6caea84c(l, lid0, t82, x2, arg5, 1u32, x16, x9);
				let t85 = mvn_r(t84);
				t83 = bsl_r(t82, t85, t83);
			}
			let t86 = and_r(live, t83);
			{
				live = bic_r(live, t86);
			}
			if any(&live) {
				let t87 = add64(x2, splat64(320u64));
				let t88 = splat64(232u64);
				sta_u64(t87, live, t88);
				let t89 = add64(x2, splat64(328u64));
				let t90 = splat(811155788u32);
				sta_u32(t89, live, t90);
				let t91 = add64(x2, splat64(332u64));
				let t92 = splat(1u32);
				sta_u32(t91, live, t92);
				let t93 = add64(x2, splat64(336u64));
				let t94 = cat_w(lo(x14), [Z; 8]);
				sta_u64(t93, live, t94);
				let t95 = add64(x2, splat64(344u64));
				let t96 = cat_w(lo(x15), [Z; 8]);
				sta_u64(t95, live, t96);
				let t97 = add64(x2, splat64(352u64));
				let t98 = cat_w(lo(x16), [Z; 8]);
				sta_u64(t97, live, t98);
				x18 = 360u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x18) < (424u32))) { break; }
					let t99 = add64(x2, splat64(((x18) as u64)));
					sta_u32(t99, live, t37);
					x18 = (x18).wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x19) < (128u32))) { break; }
					let t100 = ix_on(live, t31);
					let t101 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t100, 40);
					let t102 = add64(t101, splat64(((x19) as u64)));
					let t103 = lda_u32(t102, live);
					let t104 = add64(x2, splat64((((424u32).wrapping_add(x19)) as u64)));
					sta_u32(t104, live, t103);
					x19 = (x19).wrapping_add(4u32);
				}
				let t105 = iota(x3i);
				let t106 = ix_on(live, t105);
				let t107 = ld_u32((x3b).wrapping_add((32u64) as usize) as *const u8, t106, 40);
				let t108 = splat64(((arg5) as usize as u64));
				let t109 = cat_w(lo(t107), [Z; 8]);
				let t110 = i00c949f16db3b92a(l, lid0, live, t108, x4, t109);
			}
		}
	}
}

/// `square_map_inner`.
#[inline(never)]
pub(super) unsafe fn i8931de79112567f5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let [mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = add64(arg1_w, splat64((0u64).wrapping_mul(4u64)));
			let t41: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((0u64).wrapping_mul(4u64)) as u64 as usize));
			let t42 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
			let t43 = splat64(((arg0) as usize as u64));
			x10 = if7427150a26a82ee(l, lid0, live, t43, t42);
			let t44 = addrs_w(x10, live);
			let t45 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t46: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
			let t48 = splat64(((arg0) as usize as u64));
			x11 = if7427150a26a82ee(l, lid0, live, t48, t47);
			let t49 = addrs_w(x11, live);
			let t50 = add64(x10, splat64(328u64));
			let t51: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((328u64) as u64 as usize));
			x12 = ldj_u64(|j| (t51[j] as *const u8) as *const u8);
			let t52 = mul64(splat64(8u64), x12);
			let t53 = add64(splat64(16u64), t52);
			let t54 = add64(x11, splat64(320u64));
			let t55: [usize; 32] = core::array::from_fn(|j| t49[j].wrapping_add((320u64) as u64 as usize));
			sta_u64(t54, live, t53);
			let t56 = add64(x11, splat64(328u64));
			let t57: [usize; 32] = core::array::from_fn(|j| t49[j].wrapping_add((328u64) as u64 as usize));
			sta_u64(t56, live, x12);
			let t58 = add64(x10, splat64(336u64));
			let t59: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((336u64) as u64 as usize));
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
			let t62 = cat_w(t60, t61);
			let t63 = add64(t58, t62);
			x13 = lda_u64(t63, live);
			let t64 = mul64(x13, x13);
			let t65 = mul64(t64, x13);
			let t66 = add64(x11, splat64(336u64));
			let t67: [usize; 32] = core::array::from_fn(|j| t49[j].wrapping_add((336u64) as u64 as usize));
			let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
			let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
			let t70 = cat_w(t68, t69);
			let t71 = add64(t66, t70);
			sta_u64(t71, live, t65);
		}
	}
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn i898b837044fbdd8b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ib2726b959b786bfe(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 64);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i541d022b206bafb5(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i541d022b206bafb5(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			// Lanes part: each its own rounds.
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !(any(&t17)) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t20, 64);
			i6ec9e45baf2c6f17(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i541d022b206bafb5(l, lid0, t17, t23, x8, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = and_r(t17, t27);
			{
				let t29 = add_r(x8, t24);
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = bic_r(t17, t27);
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = add_r(x4, x5);
		let t32 = clt_r(x6, t31);
		let t33 = and_r(live, t32);
		let mut t34: [uint32x4_t; 8] = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i541d022b206bafb5(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `phase_pscan`.
#[inline(never)]
pub(super) unsafe fn i8a7f71fe75c8d1ad(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11_0, mut x11_4] = [[Z; 8]; 5];
	let mut live = splat(u32::MAX);
	x6 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x0b, x0i);
	let t0 = [Z; 8];
	x7 = t0;
	x8 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x8);
		let t2 = clt_r(t1, x6);
		if !(any(&t2)) { break; }
		x9 = x2.wrapping_add(x8);
		let t3 = iota(x9);
		let t4 = clt_r(t3, x6);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		if any(&t4) {
			let t7 = iota(x0i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 64);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32((x0b).wrapping_add((52u64) as usize) as *const u8, t10, 64);
			let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t13 = add_r(t11, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(t9, cat_w(t14, [Z; 8]));
			let t16 = lda_u32(t15, t4);
			t5 = bsl_r(t4, t16, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x10 = t5;
		let t17 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t18 = iota(0u32);
		x11_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 8);
		x11_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 8);
		let t19 = clt_r(t3, x6);
		if any(&t19) {
			let t20 = cne_r(x10, t0);
			let t21 = and_r(t19, t20);
			if any(&t21) {
				let t22 = iota(x0i);
				let t23 = ix_on(t21, t22);
				let t24 = ld_u64(x0b as *const u8, t23, 64);
				let t25 = ix_on(t21, t22);
				let t26 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t25, 64);
				let t27 = add_r(x7, x11_0);
				let t28 = splat(4u32);
				let t29 = mul_r(t28, t27);
				let t30 = add_r(t26, t29);
				let t31: [uint32x4_t; 8] = lo(t30);
				let t32 = add64(t24, cat_w(t31, [Z; 8]));
				sta_u32(t32, t21, t3);
			}
			let t33 = add_r(x7, x11_0);
			let t34 = add_r(t33, x10);
			let t35 = splat(1u32);
			let t36 = sub_r(t34, t35);
			let t37 = iota(x0i);
			let t38 = ix_on(t19, t37);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(t19, t37);
			let t41 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t40, 64);
			let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t43 = add_r(t41, t42);
			let t44: [uint32x4_t; 8] = lo(t43);
			let t45 = add64(t39, cat_w(t44, [Z; 8]));
			sta_u32(t45, t19, t36);
		}
		x7 = add_r(x7, x11_4);
		x8 = (x8).wrapping_add(x3);
	}
	if false {
		let t46 = iota(x0i);
		let t47 = ld_u64(x0b as *const u8, t46, 64);
		let t48 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t46, 64);
		let t49 = splat(4u32);
		let t50 = mul_r(t49, x7);
		let t51 = add_r(t48, t50);
		let t52: [uint32x4_t; 8] = lo(t51);
		let t53 = add64(t47, cat_w(t52, [Z; 8]));
		staf_u32(t53, x6);
		let t54 = ld_u64(x0b as *const u8, t46, 64);
		let t55 = add64(t54, splat64(20u64));
		staf_u32(t55, x7);
		let t56 = i336ea059f4954a88(l, lid0, splat(u32::MAX), x1);
		let t57 = if1c5b7da6caea84c(l, lid0, splat(u32::MAX), x1, arg5, 1u32, t56, x7);
	} else if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t58 = iota(x2);
		let t59 = cne_r(t58, t0);
		let t60 = and_r(live, t59);
		{
			live = bic_r(live, t60);
		}
		if any(&live) {
			let t61 = iota(x0i);
			let t62 = ix_on(live, t61);
			let t63 = ld_u64(x0b as *const u8, t62, 64);
			let t64 = ix_on(live, t61);
			let t65 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t64, 64);
			let t66 = splat(4u32);
			let t67 = mul_r(t66, x7);
			let t68 = add_r(t65, t67);
			let t69: [uint32x4_t; 8] = lo(t68);
			let t70 = add64(t63, cat_w(t69, [Z; 8]));
			sta_u32(t70, live, x6);
			let t71 = ix_on(live, t61);
			let t72 = ld_u64(x0b as *const u8, t71, 64);
			let t73 = add64(t72, splat64(20u64));
			sta_u32(t73, live, x7);
			let t74 = i336ea059f4954a88(l, lid0, live, x1);
			let t75 = if1c5b7da6caea84c(l, lid0, live, x1, arg5, 1u32, t74, x7);
		}
	}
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

/// `item_digest`.
#[inline(never)]
pub(super) unsafe fn i8b09904e6595bcaa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut x2 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = splat(x3);
		let t4 = i0d7e08ef7e60d8b1(l, lid0, t0, x0b, x0i, x1, t3);
		let t5 = splat64(0u64);
		let t6 = i3a185f5d84a3618b(l, lid0, t0, t5, 0u64, x2, t4);
		x2 = bsl_w(t0, t6, x2);
		let t7 = and_r(t0, live);
		let t8 = x3;
		x3 = (x3).wrapping_add(1u32);
	}
	let t9 = splat64(0u64);
	let t10 = splat64(24301u64);
	res = i3a185f5d84a3618b(l, lid0, live, t9, 0u64, x2, t10);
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

/// `rr_sym_text`.
#[inline(always)]
pub(super) unsafe fn i8c32ce7d867d2f19(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i02002c7a33a06b8c(l, lid0, live, &mut (*x0), x1);
	let t1 = add64((*x0)[2], t0);
	res = lda_u32(t1, live);
	return res;
}

/// `sk_rank_put`.
#[inline(never)]
pub(super) unsafe fn i8c54232eb05d9dc9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i819cc91ca6ba0719(l, lid0, live, x1);
	let t0 = add64(x0, splat64(51536u64));
	let t1 = icf173f8932790d5f(l, lid0, live, x3);
	let t2 = if87e9d37db1b46a0(l, lid0, live, x3);
	let t3 = i2de9ff3b0177a601(l, lid0, live, t1, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t0, t6);
	let t8 = lda_u32(t7, live);
	let t9: [uint32x4_t; 8] = lo(x2);
	let t10 = add_r(t8, t9);
	sta_u32(t7, live, t10);
}

/// `k0_atom`.
#[inline(never)]
pub(super) unsafe fn i8cbacf1fa71bbdec(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i9605653f572ce159(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = and_r(t0, t2);
		{
			res = bsl_r(t3, x8, res);
			live = bic_r(live, t3);
		}
		t0 = and_r(t0, live);
		if any(&t0) {
			let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			t0 = and_r(t0, t4);
		}
		if !(any(&t0)) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(0u32);
			let t7 = words8(t6);
			stj_u64(live, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t7[j] as usize * 48));
			let t8 = cat_w(lo(x2), [Z; 8]);
			let t9 = words8(t6);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t9[j] as usize * 48));
			let t10 = words8(t6);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t10[j] as usize * 48));
			let t11 = splat64(((((-1i32) as i64)) as u64));
			let t12 = words8(t6);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t6);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t13[j] as usize * 48));
			let t14 = words8(t6);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t14[j] as usize * 48));
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t6[r], vdupq_n_u32(48)));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t6[r], vdupq_n_u32(48)));
			let t17 = cat_w(lo(t15), lo(t16));
			let t18 = add64(splat64((((x9.as_mut_ptr() as *const u8)) as usize as u64)), t17);
			let t19 = cat_w(lo(t18), hi(t18));
			ib4accc27c4548351(l, lid0, live, x1b, x1i, 1u32, t19);
			if !(((0i32) != 0)) { break; }
		}
		x10 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x5, 30u32);
		let t20 = splat(4294967295u32);
		let t21 = ceq_r(x10, t20);
		let mut t22 = [Z; 8];
		let t23 = and_r(live, t21);
		let t24 = bic_r(live, t21);
		{
			t22 = bsl_r(t23, t20, t22);
		}
		if any(&t24) {
			let t25 = i9bea13e838ca8449(l, lid0, t24, &mut (*x0), x1b, x1i, x2, x3, x10, &mut (*x6));
			t22 = bsl_r(t24, t25, t22);
		}
		res = bsl_r(live, t22, res);
		live = bic_r(live, live);
	}
	res
}

/// `atoms_end`.
#[inline(never)]
pub(super) unsafe fn i8d115fcb7cad6494(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 64u32, 8u32);
	let t4 = mul64(splat64(8u64), x1);
	let t5 = add64(t3, t4);
	let t6 = add64(t2, t5);
	res = lda_u64(t6, live);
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

/// `delta_work`.
#[inline(never)]
pub(super) unsafe fn i8d90988cbf443f8a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	let t3 = sub64(x1, splat64(1u64));
	let t4 = mul64(t3, splat64(32u64));
	x2 = add64(t1, t4);
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = and_r(t6, t9);
	let mut t11 = [Z; 16];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = add64(x2, splat64(16u64));
		let t15: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add((16u64) as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = add64(t16, splat64(320u64));
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `docs_of_docs_of_inner`.
#[inline(never)]
pub(super) unsafe fn i8f3037f6abd5c154(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26 = [[0u8; 24]; 32];
	let mut x27 = [[0u8; 24]; 32];
	let mut x28 = [[0u8; 24]; 32];
	let mut x34 = [[0u8; 64]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x35: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x29, mut x30, mut x33, mut x31_0, mut x31_4] = [[Z; 8]; 9];
	let [mut x16, mut x17, mut x18, mut x22, mut x23, mut x32] = [[Z; 16]; 6];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	let t27 = splat64(((arg0) as usize as u64));
	let t28 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x16, splat(u32::MAX));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t30, t31);
	let t32 = addrs_w(x17, splat(u32::MAX));
	let t33 = splat64(((arg0) as usize as u64));
	let t34 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t33, t34);
	let t35 = addrs_w(x18, splat(u32::MAX));
	x19 = ((x15_0) as u32);
	x20 = t0;
	x21 = i2a3b7ca4d8c93477(l, lid0, splat(u32::MAX), x16);
	x22 = splat64(9223372036854775807u64);
	let t36 = splat64(0u64);
	x23 = t36;
	x24 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t37 = splat(x24);
		let t38 = clt_r(t37, x21);
		if !(any(&t38)) { break; }
		x25 = x9.wrapping_add(x24);
		let t39 = iota(x25);
		let t40 = clt_r(t39, x21);
		let mut t41: [uint32x4_t; 8] = t40;
		if any(&t40) {
			let t42 = i1bcaf7f851e93a68(l, lid0, t40, x16, t39);
			let t43 = splat(((0i32) as u32));
			let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t42[r]), vreinterpretq_s32_u32(t43[r])));
			t41 = bsl_r(t40, t44, t41);
		}
		x29 = t41;
		x30 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		if any(&x29) {
			let t45 = i77ef04e4d6a3e75f(l, lid0, x29, arg0, x19, x16, t39, x15_12, (x26.as_mut_ptr() as *const u8), 0u32);
			x30 = bsl_r(x29, t45, x30);
			let t46 = i77ef04e4d6a3e75f(l, lid0, x29, arg0, x19, x16, t39, x15_16, (x27.as_mut_ptr() as *const u8), 0u32);
			let t47 = and_r(t46, x30);
			x30 = bsl_r(x29, t47, x30);
			let t48 = i77ef04e4d6a3e75f(l, lid0, x29, arg0, x19, x16, t39, x15_20, (x28.as_mut_ptr() as *const u8), 0u32);
			let t49 = and_r(t48, x30);
			x30 = bsl_r(x29, t49, x30);
		}
		let mut t50 = [Z; 8];
		let t51 = mvn_r(x30);
		{
			let t52 = splat(1u32);
			t50 = bsl_r(x30, t52, t50);
		}
		{
			t50 = bsl_r(t51, t0, t50);
		}
		let t53 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), t50, x9, x10, arg8);
		let t54 = iota(0u32);
		x31_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x31_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55 = mvn_r(x30);
		let t56 = and_r(x29, t55);
		let mut t57 = [Z; 16];
		let t58 = mvn_r(t56);
		{
			let t59 = cat_w(lo(t39), [Z; 8]);
			t57 = bsl_w(t56, t59, t57);
		}
		{
			let t60 = splat64(9223372036854775807u64);
			t57 = bsl_w(t58, t60, t57);
		}
		x32 = i22254226292b0afd(l, lid0, 1u32, t57, x9, x10, arg8);
		let t61 = lt64(x32, x22);
		let mut t62 = [Z; 16];
		let t63 = mvn_r(t61);
		{
			t62 = bsl_w(t61, x32, t62);
		}
		{
			t62 = bsl_w(t63, x22, t62);
		}
		x22 = t62;
		let mut t64 = [Z; 16];
		let t65 = mvn_r(x30);
		if any(&x30) {
			let t66 = ix_on(x30, t54);
			let t67 = ld_u64(((x28.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t66, 24);
			let t68 = splat(8u32);
			let (mut t69xl, mut t69xh, mut t69yl, mut t69yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
			vst1q_u32(t69xl.as_mut_ptr().add(0), t67[0]); vst1q_u32(t69xh.as_mut_ptr().add(0), t67[8]); vst1q_u32(t69yl.as_mut_ptr().add(0), t68[0]); vst1q_u32(t69yh.as_mut_ptr().add(0), Z);
			vst1q_u32(t69xl.as_mut_ptr().add(4), t67[1]); vst1q_u32(t69xh.as_mut_ptr().add(4), t67[9]); vst1q_u32(t69yl.as_mut_ptr().add(4), t68[1]); vst1q_u32(t69yh.as_mut_ptr().add(4), Z);
			vst1q_u32(t69xl.as_mut_ptr().add(8), t67[2]); vst1q_u32(t69xh.as_mut_ptr().add(8), t67[10]); vst1q_u32(t69yl.as_mut_ptr().add(8), t68[2]); vst1q_u32(t69yh.as_mut_ptr().add(8), Z);
			vst1q_u32(t69xl.as_mut_ptr().add(12), t67[3]); vst1q_u32(t69xh.as_mut_ptr().add(12), t67[11]); vst1q_u32(t69yl.as_mut_ptr().add(12), t68[3]); vst1q_u32(t69yh.as_mut_ptr().add(12), Z);
			vst1q_u32(t69xl.as_mut_ptr().add(16), t67[4]); vst1q_u32(t69xh.as_mut_ptr().add(16), t67[12]); vst1q_u32(t69yl.as_mut_ptr().add(16), t68[4]); vst1q_u32(t69yh.as_mut_ptr().add(16), Z);
			vst1q_u32(t69xl.as_mut_ptr().add(20), t67[5]); vst1q_u32(t69xh.as_mut_ptr().add(20), t67[13]); vst1q_u32(t69yl.as_mut_ptr().add(20), t68[5]); vst1q_u32(t69yh.as_mut_ptr().add(20), Z);
			vst1q_u32(t69xl.as_mut_ptr().add(24), t67[6]); vst1q_u32(t69xh.as_mut_ptr().add(24), t67[14]); vst1q_u32(t69yl.as_mut_ptr().add(24), t68[6]); vst1q_u32(t69yh.as_mut_ptr().add(24), Z);
			vst1q_u32(t69xl.as_mut_ptr().add(28), t67[7]); vst1q_u32(t69xh.as_mut_ptr().add(28), t67[15]); vst1q_u32(t69yl.as_mut_ptr().add(28), t68[7]); vst1q_u32(t69yh.as_mut_ptr().add(28), Z);
			for j in 0..32 { let q = (((t69xh[j] as u64) << 32 | t69xl[j] as u64) as u64).checked_div(((t69yh[j] as u64) << 32 | t69yl[j] as u64) as u64).unwrap_or(0) as u64; t69xl[j] = q as u32; t69xh[j] = (q >> 32) as u32; }
			let t70: [uint32x4_t; 8] = [vld1q_u32(t69xl.as_ptr().add(0)), vld1q_u32(t69xl.as_ptr().add(4)), vld1q_u32(t69xl.as_ptr().add(8)), vld1q_u32(t69xl.as_ptr().add(12)), vld1q_u32(t69xl.as_ptr().add(16)), vld1q_u32(t69xl.as_ptr().add(20)), vld1q_u32(t69xl.as_ptr().add(24)), vld1q_u32(t69xl.as_ptr().add(28))];
			let t71: [uint32x4_t; 8] = [vld1q_u32(t69xh.as_ptr().add(0)), vld1q_u32(t69xh.as_ptr().add(4)), vld1q_u32(t69xh.as_ptr().add(8)), vld1q_u32(t69xh.as_ptr().add(12)), vld1q_u32(t69xh.as_ptr().add(16)), vld1q_u32(t69xh.as_ptr().add(20)), vld1q_u32(t69xh.as_ptr().add(24)), vld1q_u32(t69xh.as_ptr().add(28))];
			let t72 = cat_w(t70, t71);
			t64 = bsl_w(x30, t72, t64);
		}
		{
			t64 = bsl_w(t65, t36, t64);
		}
		let t73 = i22254226292b0afd(l, lid0, 0u32, t64, x9, x10, arg8);
		x23 = add64(x23, t73);
		if any(&x30) {
			x33 = add_r(x20, x31_0);
			let t74 = words8(x30);
			for j in 0..32 { if t74[j] != 0 { core::ptr::write_bytes(((x34.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *mut u8, 0, 64); } }
			let t75 = splat(x15_8);
			let t76 = i660936b70cfa89db(l, lid0, x30, x16, t39, t75);
			let t77 = words8(t54);
			stj_u64(x30, t76, |j| ((x34.as_mut_ptr() as *const u8) as *mut u8).add(t77[j] as usize * 64));
			let t78 = ix_on(x30, t54);
			let t79 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t78, 24);
			let t80 = cat_w(lo(t79), [Z; 8]);
			let t81 = words8(t54);
			stj_u64(x30, t80, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t81[j] as usize * 64));
			let t82 = ix_on(x30, t54);
			let t83 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t82, 24);
			let t84 = cat_w(lo(t83), [Z; 8]);
			let t85 = words8(t54);
			stj_u64(x30, t84, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t85[j] as usize * 64));
			let t86 = ix_on(x30, t54);
			let t87 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t86, 24);
			let t88 = cat_w(lo(t87), [Z; 8]);
			let t89 = words8(t54);
			stj_u64(x30, t88, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t89[j] as usize * 64));
			let t90 = ix_on(x30, t54);
			let t91 = ld_u64(((x26.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t90, 24);
			let t92 = words8(t54);
			stj_u64(x30, t91, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t92[j] as usize * 64));
			let t93 = ix_on(x30, t54);
			let t94 = ld_u64(((x26.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t93, 24);
			let t95 = words8(t54);
			stj_u64(x30, t94, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t95[j] as usize * 64));
			let t96 = ix_on(x30, t54);
			let t97 = ld_u64(((x27.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t96, 24);
			let t98 = words8(t54);
			stj_u64(x30, t97, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u8).add(t98[j] as usize * 64));
			let t99 = ix_on(x30, t54);
			let t100 = ld_u64(((x27.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t99, 24);
			let t101 = words8(t54);
			stj_u64(x30, t100, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u8).add(t101[j] as usize * 64));
			x35 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x35) < (8u32))) { break; }
				let t102 = ix_on(x30, t54);
				let t103 = ld_u64(((x34.as_mut_ptr() as *const u8)).wrapping_add(((((x35) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t102, 64);
				let t104 = splat(8u32);
				let t105 = mul_r(t104, x33);
				let t106 = splat(x35);
				let t107 = add_r(t105, t106);
				let t108 = mul_r(t104, t107);
				let t109 = splat(352u32);
				let t110 = add_r(t109, t108);
				let t111: [uint32x4_t; 8] = lo(t110);
				let t112 = add64(x17, cat_w(t111, [Z; 8]));
				sta_u64(t112, x30, t103);
				let t113 = x35;
				x35 = (x35).wrapping_add(1u32);
			}
			let t114 = splat(3u32);
			let t115 = mul_r(t114, x33);
			let t116 = ix_on(x30, t54);
			let t117 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t116, 24);
			let t118: [uint32x4_t; 8] = lo(t117);
			let t119 = shl64(cat_w(t118, [Z; 8]), ((32u64) as u32));
			let t120 = ix_on(x30, t54);
			let t121 = ld_u64(((x26.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t120, 24);
			let t122 = orr_r(t119, t121);
			i570362f56da570fd(l, lid0, x30, x18, t115, t122);
			let t123 = mul_r(t114, x33);
			let t124 = splat(1u32);
			let t125 = add_r(t123, t124);
			let t126 = ix_on(x30, t54);
			let t127 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t126, 24);
			let t128: [uint32x4_t; 8] = lo(t127);
			let t129 = shl64(cat_w(t128, [Z; 8]), ((32u64) as u32));
			let t130 = ix_on(x30, t54);
			let t131 = ld_u64(((x27.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t130, 24);
			let t132 = orr_r(t129, t131);
			i570362f56da570fd(l, lid0, x30, x18, t125, t132);
			let t133 = mul_r(t114, x33);
			let t134 = splat(2u32);
			let t135 = add_r(t133, t134);
			let t136 = ix_on(x30, t54);
			let t137 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t136, 24);
			let t138: [uint32x4_t; 8] = lo(t137);
			let t139 = shl64(cat_w(t138, [Z; 8]), ((32u64) as u32));
			let t140 = orr_r(t139, splat64(320u64));
			i570362f56da570fd(l, lid0, x30, x18, t135, t140);
		}
		x20 = add_r(x20, x31_4);
		x24 = (x24).wrapping_add(x10);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if false {
		let t141 = ne64(x22, splat64(9223372036854775807u64));
		let t142 = add64(x17, splat64(336u64));
		let t143: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((336u64) as u64 as usize));
		let t144 = ldj_u64(|j| (t143[j] as *const u8) as *const u8);
		let t145 = eq64(t144, splat64(((((9223372036854775808u64) as i64)) as u64)));
		let t146 = and_r(t141, t145);
		{
			let t147: [uint32x4_t; 8] = lo(x22);
			let t148 = splat(x15_8);
			let t149 = i660936b70cfa89db(l, lid0, t146, x16, t147, t148);
			let t150 = add64(x17, splat64(336u64));
			let t151: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((336u64) as u64 as usize));
			sta_u64(t150, t146, t149);
		}
		ic1b8cb801d310eeb(l, lid0, splat(u32::MAX), x17, x20);
		let t152 = add64(x17, splat64(344u64));
		let t153: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((344u64) as u64 as usize));
		staf_u64(t152, x23);
		let t154 = splat(3u32);
		let t155 = mul_r(t154, x20);
		let t156 = icfad14f70f956f27(l, lid0, splat(u32::MAX), x18, t155);
	} else if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t157 = iota(x9);
		let t158 = cne_r(t157, t0);
		let t159 = and_r(live, t158);
		{
			live = bic_r(live, t159);
		}
		if any(&live) {
			let t160 = ne64(x22, splat64(9223372036854775807u64));
			let t161 = add64(x17, splat64(336u64));
			let t162: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((336u64) as u64 as usize));
			let t163 = ldj_u64(|j| (t162[j] as *const u8) as *const u8);
			let t164 = eq64(t163, splat64(((((9223372036854775808u64) as i64)) as u64)));
			let t165 = and_r(t160, t164);
			let t166 = and_r(live, t165);
			{
				let t167: [uint32x4_t; 8] = lo(x22);
				let t168 = splat(x15_8);
				let t169 = i660936b70cfa89db(l, lid0, t166, x16, t167, t168);
				let t170 = add64(x17, splat64(336u64));
				let t171: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((336u64) as u64 as usize));
				sta_u64(t170, t166, t169);
			}
			ic1b8cb801d310eeb(l, lid0, live, x17, x20);
			let t172 = add64(x17, splat64(344u64));
			let t173: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((344u64) as u64 as usize));
			sta_u64(t172, live, x23);
			let t174 = splat(3u32);
			let t175 = mul_r(t174, x20);
			let t176 = icfad14f70f956f27(l, lid0, live, x18, t175);
		}
	}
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

/// `rows_init`.
#[inline(never)]
pub(super) unsafe fn i8f69ab107e58b32d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: &mut [[uint32x4_t; 8]; 16], x4: [uint32x4_t; 8], x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t4 = splat(255u32);
		let t5 = and_r((*x3)[t3], t4);
		let t6 = splat((x6).wrapping_mul(776u32));
		let t7 = add_r(x2, t6);
		let t8 = [Z; 8];
		let t9 = add_r(t7, t8);
		let t10: [uint32x4_t; 8] = lo(t9);
		let t11 = add64(x0, cat_w(t10, [Z; 8]));
		sta_u32(t11, live, t5);
		let t12 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*x3)[t12], t13);
		let mut t15 = [Z; 8];
		let t16 = and_r(live, t14);
		let t17 = bic_r(live, t14);
		{
			let t18 = splat(((-2147483648i32) as u32));
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(((0i32) as u32));
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat((x6).wrapping_mul(776u32));
		let t21 = add_r(x2, t20);
		let t22 = splat(4u32);
		let t23 = add_r(t21, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(x0, cat_w(t24, [Z; 8]));
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = add_r(x1, t27);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = add64(x0, cat_w(t29, [Z; 8]));
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = add_r(x1, t32);
	let t34: [uint32x4_t; 8] = lo(t33);
	let t35 = add64(x0, cat_w(t34, [Z; 8]));
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = add_r(x1, t36);
	i4dd4f7cf869276c5(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `clif_col_at`.
#[inline(never)]
pub(super) unsafe fn i8f7e2b042a67635c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x14: u64 = 0;
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [[Z; 16]; 26];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x0, x4);
	x7 = lda_u32(t1, live);
	x8 = cat_w(lo(x5), [Z; 8]);
	x9 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x8);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x10 = shrv64(x9, t5);
	x11 = add64(x10, splat64(1u64));
	let t6 = i9dbcb51de1196870(l, lid0, live, x11);
	x12 = cat_w(lo(t6), [Z; 8]);
	x13 = sub64(splat64(63u64), x12);
	x14 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x13);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x15 = shlv64(splat64(x14), t9);
	x16 = add64(x15, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x8);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x17 = shlv64(x16, t12);
	x18 = sub64(x9, x17);
	x19 = add64(x8, x13);
	x20 = add64(x19, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x20);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x21 = shrv64(x18, t15);
	x22 = shl64(x13, ((2u64) as u32));
	x23 = add64(x22, x21);
	let t16: [uint32x4_t; 8] = lo(x20);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x24 = shlv64(splat64(x14), t18);
	x25 = add64(x24, splat64(18446744073709551615u64));
	x26 = and_r(x18, x25);
	x27 = shl64(x23, ((3u64) as u32));
	x28 = add64(x4, x27);
	let t19 = add64(x28, splat64(8u64));
	let t20 = add64(x0, t19);
	x29 = lda_u64(t20, live);
	x30 = add64(x4, x29);
	x31 = cat_w(lo(x7), [Z; 8]);
	x32 = mul64(x26, x31);
	x33 = add64(x30, x32);
	res = x33;
	return res;
}

/// `own_row`.
#[inline(never)]
pub(super) unsafe fn i90df1006cd6043b5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [[Z; 8]; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t3, 64);
	let t5 = ceq_r(t2, t4);
	let t6 = and_r(live, t5);
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 64);
		let t10 = add64(t9, splat64(36u64));
		let t11 = lda_u32(t10, live);
		let t12 = [Z; 8];
		let t13 = ceq_r(t11, t12);
		let t14 = and_r(live, t13);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t15, 64);
			let mut t16 = t14;
			loop {
				// Lanes part: each its own rounds.
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t17, 64);
				let t19 = clt_r(x3, t18);
				t16 = and_r(t16, t19);
				if !(any(&t16)) { break; }
				let t20 = ib0a3335e3e759aa0(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21 = and_r(t16, t20);
				{
					res = bsl_r(t21, x3, res);
					live = bic_r(live, t21);
				}
				let t22 = and_r(t16, live);
				let t23 = splat(1u32);
				let t24 = add_r(x3, t23);
				let t25 = x3;
				x3 = t24;
				t16 = and_r(t16, live);
			}
			let t26 = and_r(t14, live);
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = bsl_r(t26, t27, res);
				live = bic_r(live, t26);
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 64);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 64);
			let t32 = splat(112u32);
			let t33 = i1983d2922802057f(l, lid0, live, t31, t32, 8u32);
			let t34: [uint32x4_t; 8] = lo(t33);
			x4 = add64(t29, cat_w(t34, [Z; 8]));
			let t35 = addrs_w(x4, live);
			let t36 = add64(x4, splat64(0u64));
			let t37: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((0u64) as u64 as usize));
			x5 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
			let t38 = add64(x4, splat64(4u64));
			let t39: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((4u64) as u64 as usize));
			let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
			let t41 = cne_r(t40, t12);
			let t42 = and_r(live, t41);
			if any(&t42) {
				let t43 = add64(x4, splat64(8u64));
				let t44: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((8u64) as u64 as usize));
				x6 = ldj_u16(|j| (t44[j] as *const u8) as *const u8);
				x7 = i0d7e08ef7e60d8b1(l, lid0, t42, x0b, x0i, x2, x6);
				let t45 = ix_on(t42, t0);
				x8 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t45, 64);
				let t46 = ix_on(t42, t0);
				x9 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t46, 64);
				let mut t47 = t42;
				loop {
					// Lanes part: each its own rounds.
					let t48 = clt_r(x8, x9);
					t47 = and_r(t47, t48);
					if !(any(&t47)) { break; }
					let t49 = add_r(x8, x9);
					x10 = core::array::from_fn(|r| vshlq_u32(t49[r], vdupq_n_s32(-1)));
					let t50 = ifd15e5b3859e8699(l, lid0, t47, x1b, x1i, x10, x6);
					let t51 = lt64s(t50, x7);
					let t52 = and_r(t47, t51);
					{
						let t53 = splat(1u32);
						let t54 = add_r(x10, t53);
						x8 = bsl_r(t52, t54, x8);
					}
					let t55 = bic_r(t47, t51);
					{
						x9 = bsl_r(t55, x10, x9);
					}
				}
				let mut t56 = t42;
				loop {
					// Lanes part: each its own rounds.
					let t57 = ix_on(t56, t0);
					let t58 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t57, 64);
					let t59 = clt_r(x8, t58);
					let t60 = and_r(t56, t59);
					let mut t61: [uint32x4_t; 8] = t59;
					if any(&t60) {
						let t62 = ifd15e5b3859e8699(l, lid0, t60, x1b, x1i, x8, x6);
						let t63 = eq64(t62, x7);
						t61 = bsl_r(t60, t63, t61);
					}
					t56 = and_r(t56, t61);
					if !(any(&t56)) { break; }
					let t64 = ib0a3335e3e759aa0(l, lid0, t56, x0b, x0i, x1b, x1i, x8, x2);
					let t65 = and_r(t56, t64);
					{
						res = bsl_r(t65, x8, res);
						live = bic_r(live, t65);
					}
					let t66 = and_r(t56, live);
					let t67 = splat(1u32);
					let t68 = add_r(x8, t67);
					let t69 = x8;
					x8 = t68;
					t56 = and_r(t56, live);
				}
				let t70 = and_r(t42, live);
				if any(&t70) {
					let t71 = splat(4294967295u32);
					res = bsl_r(t70, t71, res);
					live = bic_r(live, t70);
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t72 = live;
				loop {
					// Lanes part: each its own rounds.
					let t73 = splat(x12);
					let t74 = clt_r(t73, x5);
					t72 = and_r(t72, t74);
					if !(any(&t72)) { break; }
					let t75 = ix_on(t72, t0);
					let t76 = ld_u64(x1b as *const u8, t75, 64);
					let t77 = add64(x4, splat64(8u64));
					let t78: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((8u64) as u64 as usize));
					let t79 = add64(t77, splat64((((2u32).wrapping_mul(x12)) as u64)));
					let t80: [usize; 32] = core::array::from_fn(|j| t78[j].wrapping_add(((((2u32).wrapping_mul(x12)) as u64)) as u64 as usize));
					let t81 = ldj_u16(|j| (t80[j] as *const u8) as *const u8);
					let t82 = i0d7e08ef7e60d8b1(l, lid0, t72, x0b, x0i, x2, t81);
					let t83 = i3a185f5d84a3618b(l, lid0, t72, t76, 0u64, x11, t82);
					x11 = bsl_w(t72, t83, x11);
					let t84 = and_r(t72, live);
					let t85 = x12;
					x12 = (x12).wrapping_add(1u32);
				}
				let t86 = ix_on(live, t0);
				let t87 = ld_u64(x1b as *const u8, t86, 64);
				x13 = ic15f29c3462690ea(l, lid0, live, t87, 0u64, t12, x11);
				x14 = 0u32;
				let mut t88 = live;
				loop {
					// Lanes part: each its own rounds.
					let t89: [uint32x4_t; 8] = lo(x13);
					let t90 = splat(x14);
					let t91 = clt_r(t90, t89);
					t88 = and_r(t88, t91);
					if !(any(&t88)) { break; }
					let t92 = ix_on(t88, t0);
					let t93 = ld_u64(x1b as *const u8, t92, 64);
					let t94 = shr64(x13, ((32u64) as u32));
					let t95: [uint32x4_t; 8] = lo(t94);
					let t96 = splat(x14);
					let t97 = add_r(t95, t96);
					x15 = ide8276048e29f591(l, lid0, t88, t93, 0u64, t12, t97);
					let t98 = ib0a3335e3e759aa0(l, lid0, t88, x0b, x0i, x1b, x1i, x15, x2);
					let t99 = and_r(t88, t98);
					{
						res = bsl_r(t99, x15, res);
						live = bic_r(live, t99);
					}
					let t100 = and_r(t88, live);
					let t101 = x14;
					x14 = (x14).wrapping_add(1u32);
					t88 = and_r(t88, live);
				}
				if any(&live) {
					let t102 = splat(4294967295u32);
					res = bsl_r(live, t102, res);
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}


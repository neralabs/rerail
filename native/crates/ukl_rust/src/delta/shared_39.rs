//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_unicode`.
pub(super) unsafe fn ibaef8ffa532c78a1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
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
					let t18 = words2(x4);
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
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 24);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47: R<2>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = words4(t44);
			let t50 = words2(x2);
			let t51 = words2(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = regs2(t52);
		} else {
			t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t55 = splat(4294967295u32);
		let t56 = ceq_r(x4, t55);
		let t57 = t42 & t56;
		{
			res = bsl_r(t57, t55, res);
			live = live & !t57;
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 24);
		let t60: R<2>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = words4(t59);
			let t63 = words2(x3);
			let t64 = words2(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = regs2(t65);
		} else {
			t60 = i3e28a35b8784092f(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t68 = splat(4294967295u32);
		let t69 = ceq_r(x6, t68);
		let t70 = live & t69;
		{
			res = bsl_r(t70, t68, res);
			live = live & !t70;
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72 = cge_r(x6, t71);
			let t73 = splat(56320u32);
			let t74 = clt_r(x6, t73);
			let t75 = t72 & t74;
			let t76 = splat(1u32);
			let t77 = x5 + t76;
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 24);
			let t80 = clt_r(t77, t79);
			let t81 = t75 & t80;
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 24);
			let t84: R<2> = lo(x5);
			let t85 = t83 + cat_w(t84, Z2);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88 = ceq_r(t86, t87);
			let t89 = t81 & t88;
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 24);
			let t92 = x5 + t76;
			let t93: R<2> = lo(t92);
			let t94 = t91 + cat_w(t93, Z2);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97 = ceq_r(t95, t96);
			let t98 = t89 & t97;
			let t99 = live & t98;
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 24);
				let t102 = splat(2u32);
				let t103 = x5 + t102;
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 24);
				let t106: R<2>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = words4(t101);
					let t109 = words2(t103);
					let t110 = words2(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = regs2(t111);
				} else {
					t106 = ia06205cb649db67e(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114 = ceq_r(x7, t68);
				let mut t115 = Z2;
				let t116 = t99 & t114;
				let t117 = t99 & !t114;
				{
					t115 = bsl_r(t116, t68, t115);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 24);
					let t120 = x5 + t102;
					let t121: R<2>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = words4(t119);
						let t124 = words2(t120);
						let t125 = words2(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = regs2(t126);
					} else {
						t121 = i3e28a35b8784092f(l, lid0, t117, t119, t120, x7);
					}
					t115 = bsl_r(t117, t121, t115);
				}
				x8 = t115;
				let t129 = cge_r(x8, t73);
				let t130 = splat(57344u32);
				let t131 = clt_r(x8, t130);
				let t132 = t129 & t131;
				let t133 = t99 & t132;
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t133, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t134 = x6 - t71;
					let t135: R<2> = R(core::array::from_fn(|r| vshlq_u32(t134[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t136 = splat(65536u32);
					let t137 = t136 + t135;
					let t138 = x8 - t73;
					let t139 = t137 + t138;
					res = bsl_r(t133, t139, res);
					live = live & !t133;
				}
			}
			if any(&live) {
				let t140: R<2>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = words2(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = regs2(t143);
				} else {
					t140 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t146 = Z2;
				let t147 = live & t140;
				let t148 = live & !t140;
				{
					t146 = bsl_r(t147, x6, t146);
				}
				{
					t146 = bsl_r(t148, t68, t146);
				}
				res = bsl_r(live, t146, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `delta_unfold`.
#[inline]
pub(super) unsafe fn ibb0a623198241905(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i10f8f4ce6b9f29da(l, lid0, live, x0.wrapping_add(2u64.wrapping_mul(4u64) as usize), x1);
	}
}

/// `enc_run_start`.
pub(super) unsafe fn ibb170065219a765a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11] = [Z2; 7];
	let [mut x3, mut x10, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t1, 192);
	let t2 = addrs_w(x3, live);
	let t3 = Z2;
	x4 = t3;
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 32);
	let t7 = splat(128u32);
	let t8 = t6 + t7;
	let t9 = splat(1u32);
	let t10 = t8 - t9;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-7))));
	let mut t11 = live;
	loop {
		let t12 = bits(&t11);
		if t12.count_ones() <= 2 {
			let mut t13 = t12;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = words2(x2);
				let mut x2_j: u32 = t14[j];
				let t15 = words4(x3);
				let mut x3_j: *const u8 = ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8;
				let t16 = words2(x4);
				let mut x4_j: u32 = t16[j];
				let t17 = words2(x5);
				let mut x5_j: u32 = t17[j];
				let t18 = words2(x6);
				let mut x6_j: u32 = t18[j];
				loop {
					if !(x5_j.wrapping_sub(x4_j) > 1u32) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x6_j).wrapping_mul((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(60u32)) as u64) as usize) as *const u32).read_unaligned()) <= (x2_j)) {
						x4_j = x6_j;
					} else {
						x5_j = x6_j;
					}
				}
				let mut t19 = words2(x4);
				t19[j] = x4_j as u32;
				x4 = regs2(t19);
				let mut t20 = words2(x5);
				t20[j] = x5_j as u32;
				x5 = regs2(t20);
				let mut t21 = words2(x6);
				t21[j] = x6_j as u32;
				x6 = regs2(t21);
			}
			break;
		}
		let t22 = x5 - x4;
		let t23 = cgt_r(t22, t9);
		t11 = t11 & t23;
		if !any(&t11) { break; }
		let t24 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t24[r], vdupq_n_s32(-1))));
		let t25 = ix_on(t11, t4);
		let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 32);
		let t27 = ix_on(t11, t4);
		let t28 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t27, 32);
		let t29 = x6 * t28;
		let t30 = t26 + t29;
		let t31 = splat(60u32);
		let t32 = t30 + t31;
		let t33: R<2> = lo(t32);
		let t34 = x3 + cat_w(t33, Z2);
		let t35 = lda_u32(t34, t11);
		let t36 = cle_r(t35, x2);
		let t37 = t11 & t36;
		{
			x4 = bsl_r(t37, x6, x4);
		}
		let t38 = t11 & !t36;
		{
			x5 = bsl_r(t38, x6, x5);
		}
	}
	x7 = x4 * t7;
	let t39 = ix_on(live, t4);
	let t40 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t39, 32);
	let t41 = x7 + t7;
	x8 = i3fbb7c903d16894b(l, lid0, live, t40, t41);
	let t42 = ix_on(live, t4);
	let t43 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 32);
	let t44 = ix_on(live, t4);
	let t45 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t44, 32);
	let t46 = x4 * t45;
	let t47 = t43 + t46;
	let t48 = splat(60u32);
	let t49 = t47 + t48;
	let t50: R<2> = lo(t49);
	let t51 = x3 + cat_w(t50, Z2);
	x9 = lda_u32(t51, live);
	let t52 = cgt_r(x7, t3);
	let mut t53 = Z4;
	let t54 = live & t52;
	let t55 = live & !t52;
	if any(&t54) {
		let t56 = x7 - t9;
		let t57 = i9968910a84b4550e(l, lid0, t54, x0b, x0i, x1b, x1i, t56);
		t53 = bsl_w(t54, t57, t53);
	}
	{
		let t58 = splat64(0i64 as u64);
		t53 = bsl_w(t55, t58, t53);
	}
	x10 = t53;
	x11 = x7;
	let mut t59 = live;
	loop {
		let t60 = clt_r(x11, x8);
		t59 = t59 & t60;
		if !any(&t59) { break; }
		x12 = i9968910a84b4550e(l, lid0, t59, x0b, x0i, x1b, x1i, x11);
		let t61 = ceq_r(x11, t3);
		let t62 = ne64(x12, x10);
		let t63 = t61 | t62;
		let t64 = t59 & t63;
		if any(&t64) {
			let t65 = ceq_r(x9, x2);
			let t66 = t64 & t65;
			{
				res = bsl_r(t66, x11, res);
				live = live & !t66;
			}
			let t67 = t64 & live;
			if any(&t67) {
				let t68 = x9;
				x9 = x9 - t67;
			}
		}
		let t69 = t59 & live;
		if any(&t69) {
			x10 = x12;
		}
		let t70 = t59 & live;
		let t71 = x11 + t9;
		let t72 = x11;
		x11 = t71;
		t59 = t59 & live;
	}
	if any(&live) {
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `runs_diff`.
pub(super) unsafe fn ibb48788fdacf9211(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	i7f36615dcdab47b1(l, lid0, live, x0, x1, x2);
}

/// `wv_xemit`.
pub(super) unsafe fn ibb76d9f04fa9ab38(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i32, x4: *const u8, x5: u32, x6: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x4) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia8c1ceacce0f0c69(l, lid0, live, a2, x1);
		i801f0b8e448c8dac(l, lid0, live, a0, a1, x4, x5.wrapping_add(x6), x3, t0, x2);
	}
	res = x6.wrapping_add(1u32);
	return res;
}

/// `rl_head`.
pub(super) unsafe fn ibb919bbb73ddef64(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = splat(4u32);
	let t3 = ceq_r(x2, t2);
	let t4 = t1 | t3;
	let t5 = live & t4;
	if any(&t5) {
		let t6: R<2>;
		let t7 = bits(&t5);
		if t7.count_ones() <= 2 {
			let t8 = words4(x0);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 3u32);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = iac98e9ce7091c25a(l, lid0, t5, x0, x1, 3u32);
		}
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t13 = splat(1u32);
		let t14 = ceq_r(x2, t13);
		let t15 = live & t14;
		if any(&t15) {
			let t16: R<2>;
			let t17 = bits(&t15);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words2(x1);
				let mut t20 = [0u32; 8];
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
					t20[j] = t22;
				}
				t16 = regs2(t20);
			} else {
				t16 = iac98e9ce7091c25a(l, lid0, t15, x0, x1, 2u32);
			}
			res = bsl_r(t15, t16, res);
			live = live & !t15;
		}
		if any(&live) {
			let t23 = splat(0i32 as u32);
			let t24: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t23[r]))));
			let mut t25 = Z2;
			let t26 = live & t24;
			let t27 = live & !t24;
			if any(&t26) {
				let t28: R<2>;
				let t29 = bits(&t26);
				if t29.count_ones() <= 2 {
					let t30 = words4(x0);
					let t31 = words2(x1);
					let mut t32 = [0u32; 8];
					let mut t33 = t29;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 3u32);
						t32[j] = t34;
					}
					t28 = regs2(t32);
				} else {
					t28 = iac98e9ce7091c25a(l, lid0, t26, x0, x1, 3u32);
				}
				t25 = bsl_r(t26, t28, t25);
			}
			if any(&t27) {
				let t35: R<2>;
				let t36 = bits(&t27);
				if t36.count_ones() <= 2 {
					let t37 = words4(x0);
					let t38 = words2(x1);
					let mut t39 = [0u32; 8];
					let mut t40 = t36;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], 2u32);
						t39[j] = t41;
					}
					t35 = regs2(t39);
				} else {
					t35 = iac98e9ce7091c25a(l, lid0, t27, x0, x1, 2u32);
				}
				t25 = bsl_r(t27, t35, t25);
			}
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_rank_put`.
#[inline]
pub(super) unsafe fn ibbc77d3b7a0c1334(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i82d5e9f9a24ae36f(l, lid0, live, x1);
	let t0 = i9c95cad1ff42e2de(l, lid0, live, x3);
	let t1 = i57e3d928ef3cb995(l, lid0, live, x3);
	let t2 = i1e17bc04b79df553(l, lid0, live, t0, t1);
	(x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
}

/// `wv_xfits`.
#[inline]
pub(super) unsafe fn ibbd8566de4ae0561(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4294967295u32);
	res = if2a2b2c2af3e7d83(l, lid0, live, x0b, x0i, x1, x2, x3, x4, t0);
	return res;
}

/// `clif_bloom_mask`.
pub(super) unsafe fn ibbfc0a44cf8a69a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	x6 = x4.wrapping_shr(0u64 as u32) as u32;
	x7 = x6 & 63u32;
	x8 = 1u64;
	x9 = x8.wrapping_shl(((x7 & 63u32) as u64) as u32);
	x10 = x5 | x9;
	x11 = x4.wrapping_shr(6u64 as u32) as u32;
	x12 = x11 & 63u32;
	x13 = 1u64;
	x14 = x13.wrapping_shl(((x12 & 63u32) as u64) as u32);
	x15 = x10 | x14;
	x16 = x4.wrapping_shr(12u64 as u32) as u32;
	x17 = x16 & 63u32;
	x18 = 1u64;
	x19 = x18.wrapping_shl(((x17 & 63u32) as u64) as u32);
	x20 = x15 | x19;
	x21 = x4.wrapping_shr(18u64 as u32) as u32;
	x22 = x21 & 63u32;
	x23 = 1u64;
	x24 = x23.wrapping_shl(((x22 & 63u32) as u64) as u32);
	x25 = x20 | x24;
	x26 = x4.wrapping_shr(24u64 as u32) as u32;
	x27 = x26 & 63u32;
	x28 = 1u64;
	x29 = x28.wrapping_shl(((x27 & 63u32) as u64) as u32);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ibc47929f9d0a8856(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iba0bd80d9d113f35(l, lid0, live, x0, x1, x2);
	let t1 = ib9ad02f920ed03d6(l, lid0, live, x0, t0);
	res = i5cc1bed2d3229447(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `wave_gate_gate_inner`.
pub(super) unsafe fn ibc79f2377f77deca(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: bool = false;
	let mut x16: bool = false;
	let mut x17: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23, mut x24] = [Z2; 5];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let mut t11 = live;
		let mut t12 = Z2;
		loop {
			let mut t13 = Z2;
			x11 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
			x12 = (arg2 as *const u32).read_unaligned();
			let mut t14: bool = x12 == 4u32;
			if !t14 {
				t14 = x12 == 3u32;
			}
			if t14 {
				let t15: R<4>;
				let t16 = bits(&t11);
				if t16.count_ones() <= 2 {
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t20: u64 = t19 as usize as u64;
						t17[j] = t20 as u32;
						t17[8 + j] = (t20 >> 32) as u32;
					}
					t15 = regs4(t17);
				} else {
					let t21 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t15 = splat64(t21 as usize as u64);
				}
				let t22: R<2>;
				let t23 = bits(&t11);
				if t23.count_ones() <= 2 {
					let t24 = words4(t15);
					let mut t25 = [0u32; 8];
					let mut t26 = t23;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = id97af64fc56f8a79(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
						t25[j] = t27;
					}
					t22 = regs2(t25);
				} else {
					t22 = i4ced0396fb2023ef(l, lid0, t11, t15);
				}
				let t28 = splat(4u32);
				let t29 = t28 * t22;
				let t30 = splat(384u32);
				let t31 = t30 + t29;
				let t32 = cat_w(lo(t31), Z2);
				let t33 = ic39b5577d2f0ba3d(l, lid0, t11, arg5, 10u32, t32);
				if !(t33) {
					t12 = t12 | t11;
				}
				let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t34) {
					let t35: R<4>;
					let t36 = bits(&t11);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 16];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[8 + j] = (t40 >> 32) as u32;
						}
						t35 = regs4(t37);
					} else {
						let t41 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					let t42 = t35 + splat64(320u64);
					let t43 = Z2;
					sta_u32(t42, t11, t43);
					if ((x12) == (3u32)) {
						t12 = t12 | t11;
					}
				}
			}
			let t44: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
			if any(&t44) {
				let t45: R<4>;
				let t46 = bits(&t11);
				if t46.count_ones() <= 2 {
					let mut t47 = [0u32; 16];
					let mut t48 = t46;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t50: u64 = t49 as usize as u64;
						t47[j] = t50 as u32;
						t47[8 + j] = (t50 >> 32) as u32;
					}
					t45 = regs4(t47);
				} else {
					let t51 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t45 = splat64(t51 as usize as u64);
				}
				x13 = t45;
				let t52 = addrs_w(x13, t11);
				let t53: R<4>;
				let t54 = bits(&t11);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = regs4(t55);
				} else {
					let t59 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t53 = splat64(t59 as usize as u64);
				}
				x14 = t53;
				let t60 = addrs_w(x14, t11);
				let t61 = x14 + splat64(352u64);
				let t62: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
				let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
				let t64 = Z2;
				let t65 = ceq_r(t63, t64);
				let t66 = x14 + splat64(356u64);
				let t67: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
				let t68 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
				let t69 = cne_r(t68, t64);
				let t70 = t65 | t69;
				let t71 = t70 & t11;
				if any(&t71) {
					t12 = t12 | t11;
				}
				let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t72) {
					let t73 = x14 + splat64(324u64);
					let t74: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(324u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = cne_r(t75, t64);
					let t77 = t76 & t11;
					if any(&t77) {
						let t78 = x14 + splat64(356u64);
						let t79: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
						let t80 = splat(1u32);
						sta_u32(t78, t11, t80);
						t12 = t12 | t11;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
					if any(&t81) {
						x15 = 0i32 != 0;
						x16 = 0i32 != 0;
						x17 = 0u32;
						't82: loop {
							if !(x17 < 8u32) { break; }
							't83: {
								let t84: R<2>;
								let t85 = bits(&t11);
								if t85.count_ones() <= 2 {
									let t86 = words4(x13);
									let mut t87 = [0u32; 8];
									let mut t88 = t85;
									while t88 != 0 {
										let j = t88.trailing_zeros() as usize;
										t88 &= t88 - 1;
										let t89 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, x11.wrapping_mul(8u32).wrapping_add(x17));
										t87[j] = if t89 { u32::MAX } else { 0 };
									}
									t84 = regs2(t87);
								} else {
									let t90 = splat(x11.wrapping_mul(8u32).wrapping_add(x17));
									t84 = i8012ae76150c141c(l, lid0, t11, x13, t90);
								}
								let t91 = !t84;
								let t92 = t91 & t11;
								if any(&t92) {
									break 't83;
								}
								let t93: R<4>;
								let t94 = bits(&t11);
								if t94.count_ones() <= 2 {
									let mut t95 = [0u32; 16];
									let mut t96 = t94;
									while t96 != 0 {
										let j = t96.trailing_zeros() as usize;
										t96 &= t96 - 1;
										let t97: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
										let t98 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t97);
										let t99: u64 = t98 as usize as u64;
										t95[j] = t99 as u32;
										t95[8 + j] = (t99 >> 32) as u32;
									}
									t93 = regs4(t95);
								} else {
									let t100: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
									let t101 = if760e5411abc21d8(l, lid0, t11, arg0, t100);
									t93 = splat64(t101 as usize as u64);
								}
								x18 = t93;
								let t102 = addrs_w(x18, t11);
								let t103: R<2>;
								let t104 = bits(&t11);
								if t104.count_ones() <= 2 {
									let t105 = words4(x18);
									let mut t106 = [0u32; 8];
									let mut t107 = t104;
									while t107 != 0 {
										let j = t107.trailing_zeros() as usize;
										t107 &= t107 - 1;
										let t108 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
										t106[j] = if t108 { u32::MAX } else { 0 };
									}
									t103 = regs2(t106);
								} else {
									t103 = idf1bf0d3e4699a50(l, lid0, t11, x18);
								}
								x19 = t103;
								let mut t109 = Z2;
								let t110 = t11 & x19;
								let t111 = t11 & !x19;
								if any(&t110) {
									let t112: R<2>;
									let t113 = bits(&t110);
									if t113.count_ones() <= 2 {
										let t114 = words4(x18);
										let mut t115 = [0u32; 8];
										let mut t116 = t113;
										while t116 != 0 {
											let j = t116.trailing_zeros() as usize;
											t116 &= t116 - 1;
											let t117 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8);
											t115[j] = t117;
										}
										t112 = regs2(t115);
									} else {
										t112 = ibac6f3f262721009(l, lid0, t110, x18);
									}
									t109 = bsl_r(t110, t112, t109);
								}
								{
									t109 = bsl_r(t111, t64, t109);
								}
								x20 = t109;
								let mut t118 = Z2;
								let t119 = t11 & x19;
								let t120 = t11 & !x19;
								{
									let t121 = x18 + splat64(340u64);
									let t122: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(340u64 as u64 as usize));
									let t123 = ldj_u32(|j| (t122[j] as *const u8) as *const u8);
									t118 = bsl_r(t119, t123, t118);
								}
								{
									t118 = bsl_r(t120, t64, t118);
								}
								x21 = t118;
								x22 = 384u32.wrapping_add(8u32.wrapping_mul(x17));
								let t124 = x14 + splat64(x22.wrapping_add(4u32) as u64);
								let t125: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
								x23 = ldj_u32(|j| (t125[j] as *const u8) as *const u8);
								let t126 = cgt_r(x21, t64);
								let t127 = t126 & t11;
								if any(&t127) {
									x16 = 1i32 != 0;
								}
								let t128 = cgt_r(x20, x23);
								let t129 = t128 & t11;
								if any(&t129) {
									x15 = 1i32 != 0;
								}
								if ((x12) == (2u32)) {
									let t130 = x14 + splat64(x22 as u64);
									let t131: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22 as u64) as u64 as usize));
									sta_u32(t130, t11, x23);
									let t132 = x14 + splat64(x22.wrapping_add(4u32) as u64);
									let t133: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
									sta_u32(t132, t11, x20);
								}
							}
							let t134 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						if ((x12) == (2u32)) {
							t12 = t12 | t11;
						}
						let t135: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
						if any(&t135) {
							if x16 {
								let t136 = x14 + splat64(356u64);
								let t137: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
								let t138 = splat(2u32);
								sta_u32(t136, t11, t138);
								t12 = t12 | t11;
							}
							let t139: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
							if any(&t139) {
								let t140 = x14 + splat64(364u64);
								let t141: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
								let t142 = ldj_u32(|j| (t141[j] as *const u8) as *const u8);
								let t143 = splat(1u32);
								let t144 = ceq_r(t142, t143);
								let t145 = t144 & t11;
								if any(&t145) {
									let t146 = x14 + splat64(372u64);
									let t147: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									x24 = ldj_u32(|j| (t147[j] as *const u8) as *const u8);
									let t148 = x14 + splat64(372u64);
									let t149: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									sta_u32(t148, t11, t64);
									let t150 = cne_r(x24, t64);
									let t151 = t150 & t11;
									if any(&t151) {
										let t152 = splat(4294967295u32);
										let t153 = t152 - x24;
										let t154 = x14 + splat64(368u64);
										let t155: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(368u64 as u64 as usize));
										sta_u32(t154, t11, t153);
									} else {
										let t156 = x14 + splat64(364u64);
										let t157: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
										let t158 = splat(2u32);
										sta_u32(t156, t11, t158);
									}
								} else {
									let t159 = x14 + splat64(364u64);
									let t160: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
									sta_u32(t159, t11, t64);
									if !(x15) {
										let t161 = x14 + splat64(356u64);
										let t162: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t161, t11, t143);
										t12 = t12 | t11;
									}
								}
								let t163: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
								if any(&t163) {
									let t164 = x14 + splat64(352u64);
									let t165: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
									let t166 = ldj_u32(|j| (t165[j] as *const u8) as *const u8);
									let t167 = splat(1024u32);
									let t168 = cge_r(t166, t167);
									let t169 = t168 & t11;
									if any(&t169) {
										let t170 = x14 + splat64(356u64);
										let t171: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t170, t11, t143);
										i2329d7a816eb4e40(l, lid0, t11, x14, arg5, 6u32);
										t12 = t12 | t11;
									}
									let t172: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
									if any(&t172) {
										let t173 = x14 + splat64(352u64);
										let t174: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										let t175 = ldj_u32(|j| (t174[j] as *const u8) as *const u8);
										let t176 = t175 + t143;
										let t177 = x14 + splat64(352u64);
										let t178: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										sta_u32(t177, t11, t176);
									}
								}
							}
						}
					}
				}
			}
			t11 = t11 & !t12;
			if any(&t11) {
				let t179 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t11 = t11 & t179;
			}
			if !any(&t11) { break; }
		}
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = 320u32.wrapping_add(4u32.wrapping_mul((arg2.wrapping_add(8usize) as *const u32).read_unaligned()));
		if (((x26).wrapping_add(4u32)) <= ((arg5.wrapping_add((11u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			let mut t180: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t180 {
				t180 = (x25.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
			}
			let t181: u32;
			if t180 {
				t181 = 1u32;
			} else {
				t181 = 0u32;
			}
			let t182 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add((x26 as u64) as usize) as *mut u32).write_unaligned(t181);
		}
	}
}

/// `r64`.
#[inline]
pub(super) unsafe fn ibcacd1d7ecc3da61(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(63u32);
	let t1 = x0 + t0;
	let t2 = splat(!63u32);
	res = t1 & t2;
	return res;
}

/// `wv_port`.
pub(super) unsafe fn ibd4cbb44d4f2d2e3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i64a8b1a91d7758ef(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x2 as *const u8, t3, 1);
	let t5 = splat64(x0 as usize as u64);
	let t6 = splat(x4);
	x7 = iff65a2ae1240dfca(l, lid0, live, t5, t4, t6);
	let t7 = splat64(x2 as usize as u64);
	let t8 = splat(2u32);
	let t9 = i3440cf059c1b5924(l, lid0, live, t7, x3, t8);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x2 as *const u8, t10, 1);
	let t12 = splat(0i32 as u32);
	let t13: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t11[r]), vreinterpretq_s32_u32(t12[r]))));
	let t14 = live & t13;
	let mut t15: R<2> = t13;
	if any(&t14) {
		let t16: R<2>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let t18 = words2(x3);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = if6d0b7c9467fa1c3(l, lid0, splat(u32::MAX), x0, x1, x2, t18[j], x4);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t16 = regs2(t19);
		} else {
			t16 = i455e74f9c43bc077(l, lid0, t14, x0, x1, x2, x3, x4);
		}
		let t22 = splat(4294967295u32);
		let t23 = ceq_r(t16, t22);
		t15 = bsl_r(t14, t23, t15);
	}
	let t24 = live & t15;
	let mut t25: R<2> = t15;
	if any(&t24) {
		let t26: R<2>;
		let t27 = bits(&t24);
		if t27.count_ones() <= 2 {
			let t28 = words2(x7);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = ifa672fa33a2f1002(l, lid0, splat(u32::MAX), x0, t28[j]);
				t29[j] = if t31 { u32::MAX } else { 0 };
			}
			t26 = regs2(t29);
		} else {
			t26 = ib8b2640ec058dfff(l, lid0, t24, x0, x7);
		}
		let t32 = !t26;
		t25 = bsl_r(t24, t32, t25);
	}
	let t33 = live & t25;
	let mut t34: R<2> = t25;
	if any(&t33) {
		let t35: R<2>;
		let t36 = bits(&t33);
		if t36.count_ones() <= 2 {
			let t37 = words2(x7);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = i283980a6afa5ba60(l, lid0, splat(u32::MAX), x0, t37[j]);
				t38[j] = if t40 { u32::MAX } else { 0 };
			}
			t35 = regs2(t38);
		} else {
			t35 = i967fdf03d8304e3e(l, lid0, t33, x0, x7);
		}
		let t41 = !t35;
		t34 = bsl_r(t33, t41, t34);
	}
	x8 = t34;
	let mut t42 = Z2;
	let t43 = live & x8;
	let t44 = live & !x8;
	{
		let t45 = splat(2147483648u32);
		t42 = bsl_r(t43, t45, t42);
	}
	{
		t42 = bsl_r(t44, t1, t42);
	}
	res = x6 | t42;
	return res;
}

/// `wv_ours`.
pub(super) unsafe fn ibd4f8481fb585b67(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2 as *const u8, t4, 1);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any(&live) {
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = splat64(x2 as usize as u64);
			t9 = i3440cf059c1b5924(l, lid0, live, t14, t1, t2);
		}
		let t15 = ix_on(live, t9);
		let t16 = ld_u32(x2 as *const u8, t15, 1);
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words2(t16);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x0, t19[j], x4);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x0 as usize as u64);
			let t24 = splat(x4);
			t17 = iff65a2ae1240dfca(l, lid0, live, t23, t16, t24);
		}
		x7 = t17;
		let mut t25 = splat(if x5 == 6u32 { u32::MAX } else { 0 });
		if !(((x5) == (6u32))) {
			let t26: R<2>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = words2(x7);
				let mut t29 = [0u32; 8];
				let mut t30 = t27;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i8651d39cc92f5b48(l, lid0, splat(u32::MAX), x0, t28[j]);
					t29[j] = t31;
				}
				t26 = regs2(t29);
			} else {
				t26 = i17e9c53fa921bb74(l, lid0, live, x0, x7);
			}
			let t32 = splat(x5);
			t25 = cne_r(t26, t32);
		}
		let t33 = live & !t25;
		let mut t34: R<2> = t25;
		if any(&t33) {
			let t35: R<2>;
			let t36 = bits(&t33);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
					t37[j] = t39;
				}
				t35 = regs2(t37);
			} else {
				let t40 = splat64(x2 as usize as u64);
				t35 = i3440cf059c1b5924(l, lid0, t33, t40, t1, t2);
			}
			let t41 = ix_on(t33, t35);
			let t42 = ld_u32(x2 as *const u8, t41, 1);
			let t43: R<2>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = words2(t42);
				let mut t46 = [0u32; 8];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ie450819d16dccec9(l, lid0, splat(u32::MAX), x0, x1, t45[j], x6);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t43 = regs2(t46);
			} else {
				t43 = ib2b6bda9336becd4(l, lid0, t33, x0, x1, t42, x6);
			}
			let t49 = !t43;
			t34 = bsl_r(t33, t49, t34);
		}
		let t50 = live & t34;
		{
			res = bsl_r(t50, t6, res);
			live = live & !t50;
		}
		if any(&live) {
			res = bsl_r(live, x7, res);
			live = live & !live;
		}
	}
	res
}

/// `enc_slope`.
pub(super) unsafe fn ibd7d757c3beef502(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: u32) -> i64 {
	let mut x4: bool = false;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((x2) < (2u32)) {
		res = 0i64;
		return res;
	}
	let t0 = ic5cb638050d1e405(l, lid0, live, x1);
	let t1 = ic5cb638050d1e405(l, lid0, live, x0);
	let t2 = i15aca34bda10e412(l, lid0, live, t0.as_ptr(), t1.as_ptr());
	x3_0 = (t2.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t2.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x4 = x3_8 < 0i64;
	let t3 = ic5cb638050d1e405(l, lid0, live, 0i64);
	let mut t4 = [0u8; 16];
	(t4.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t4.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t5 = i15aca34bda10e412(l, lid0, live, t3.as_ptr(), t4.as_ptr());
	let mut t6 = [0u8; 16];
	(t6.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t6.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t7 = i20c3674eb50ee109(l, lid0, live, x4, t5.as_ptr(), t6.as_ptr());
	x3_0 = (t7.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t7.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = x2.wrapping_sub(1u32) as u64;
	x6 = x3_0.wrapping_shl(16u64 as u32);
	x7 = x3_0.wrapping_shr(48u64 as u32);
	x8 = x7.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | x6.wrapping_shr(32u64 as u32);
	x10 = x9.checked_div(x5).unwrap_or(0);
	x8 = x9.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | (x6 & 4294967295u64);
	x11 = x10.wrapping_shl(32u64 as u32) | x9.checked_div(x5).unwrap_or(0);
	let t8: i64;
	if x4 {
		t8 = 0u64.wrapping_sub(x11) as i64;
	} else {
		t8 = x11 as i64;
	}
	res = t8;
	return res;
}

/// `hp_up_near`.
pub(super) unsafe fn ibd95189914c12346(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-1))));
		let t3 = Z2;
		let t4 = cgt_r(t2, t3);
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t4[r])));
		if !any(&t0) { break; }
		let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-1))));
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8: R<2> = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t9 = splat(2u32);
		x3 = t9 * t8;
		let t10 = iota(x1i);
		let t11 = ix_on(t0, t10);
		let t12 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t11, 8);
		let t13 = ix_on(t0, t10);
		let t14 = ld_u32(x1b as *const u8, t13, 8);
		let t15 = splat(8u32);
		let t16 = t15 * x2;
		let t17 = t14 + t16;
		let t18 = ix_on(t0, t17);
		let t19 = ld_u64(x0 as *const u8, t18, 1);
		let t20 = ix_on(t0, t10);
		let t21 = ld_u32(x1b as *const u8, t20, 8);
		let t22 = t15 * x3;
		let t23 = t21 + t22;
		let t24 = ix_on(t0, t23);
		let t25 = ld_u64(x0 as *const u8, t24, 1);
		let t26: R<2>;
		let t27 = bits(&t0);
		if t27.count_ones() <= 2 {
			let t28 = words2(t12);
			let t29 = words4(t19);
			let t30 = words4(t25);
			let mut t31 = [0u32; 8];
			let mut t32 = t27;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i088676441a878bd2(l, lid0, splat(u32::MAX), t28[j], ((t29[8 + j] as u64) << 32 | t29[j] as u64) as i64, ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64);
				t31[j] = if t33 { u32::MAX } else { 0 };
			}
			t26 = regs2(t31);
		} else {
			t26 = i1a17f54535bbaa2f(l, lid0, t0, t12, t19, t25);
		}
		let t34 = !t26;
		let t35 = t0 & t34;
		if any(&t35) {
			t1 = t1 | t35;
		}
		let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t36) {
			let t37 = bits(&t36);
			if t37.count_ones() <= 2 {
				let t38 = words2(x2);
				let t39 = words2(x3);
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					ifdceafa231460336(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t38[j], t39[j]);
				}
			} else {
				i27f3d0f591f912af(l, lid0, t36, x0, x1b, x1i, x2, x3);
			}
			x2 = x3;
		}
	}
}

/// `fx_of`.
pub(super) unsafe fn ibd9704073a446717(l: &Launch, lid0: u32, k: R<2>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8) -> [u8; 56] {
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x7_8: *const u8 = core::ptr::null();
	let mut x7_16: *const u8 = core::ptr::null();
	let mut x7_24: *const u8 = core::ptr::null();
	let mut x7_32: u32 = 0;
	let mut x7_36: u32 = 0;
	let mut x7_40: u32 = 0;
	let mut x7_44: u32 = 0;
	let mut x7_48: u32 = 0;
	let mut x7_52: u32 = 0;
	let mut live = k;
	let mut res: [u8; 56] = [0u8; 56];
	if !any(&live) { return res; }
	x7_0 = arg1;
	x7_8 = x1;
	x7_16 = x2;
	x7_24 = x6;
	x7_32 = x3;
	x7_36 = x4;
	x7_40 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x7_44 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x7_48 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x7_52 = x5;
	let mut t0 = [0u8; 56];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x7_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x7_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x7_16);
	(t0.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x7_24);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x7_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x7_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x7_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x7_44);
	(t0.as_mut_ptr().add(48) as *mut u32).write_unaligned(x7_48);
	(t0.as_mut_ptr().add(52) as *mut u32).write_unaligned(x7_52);
	res = (t0.as_ptr() as *const [u8; 56]).read_unaligned();
	return res;
}

/// `drop_parts_drop_inner`.
pub(super) unsafe fn ibddae1269ca54daa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 5200];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z2; 5];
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
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i442181224e1dc581(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z2;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18 = clt_r(t16, t17);
		if !all(&t18) { break; }
		let t19 = i5b44927bd5e820af(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i4ab90d71ea33b646(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = x21 + t20;
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24 = clt_r(t22, t23);
		t21 = t21 & t24;
		if !any(&t21) { break; }
		let t25: R<4>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t25 = regs4(t27);
		} else {
			t25 = i5b44927bd5e820af(l, lid0, t21, x16, x22);
		}
		let t31 = i4ab90d71ea33b646(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32 = x21 + t31;
		x21 = bsl_r(t21, t32, x21);
		let t33 = t21 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36 = ceq_r(t35, t15);
		let t37 = live & t36;
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = ifdd8b38b53c3bef1(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t39)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43 = clt_r(t41, t42);
		let mut t44 = Z2;
		let t45 = !t43;
		if any(&t43) {
			let t46: R<4>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t46 = regs4(t48);
			} else {
				t46 = i5b44927bd5e820af(l, lid0, t43, x16, x26);
			}
			let t52 = i4ab90d71ea33b646(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = bsl_r(t43, t52, t44);
		}
		{
			t44 = bsl_r(t45, t15, t44);
		}
		x27 = t44;
		let t53 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55 = cne_r(x27, t15);
		if any(&t55) {
			let t56: R<4>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t56 = regs4(t58);
			} else {
				t56 = i5b44927bd5e820af(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63 = t62 + x24;
			let t64 = t63 + x28_0;
			let t65 = i4ab90d71ea33b646(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `clif_rel_get`.
pub(super) unsafe fn ibddd6bdb488dd3d3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = t5 & live;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = splat(8u32);
				let t10 = x10 + t9;
				let t11: R<2> = lo(t10);
				let t12 = x0 + cat_w(t11, Z2);
				x17 = lda_u32(t12, live);
				let t13 = splat(144u32);
				let t14 = x10 + t13;
				let t15: R<2> = lo(t14);
				let t16 = x0 + cat_w(t15, Z2);
				x13 = lda_u64(t16, live);
				let t17 = clt_r(x6, x17);
				x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t17[r])));
				let t18 = ne64(x13, splat64(0u64));
				x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
				let t19 = x18 & x19;
				x20 = R(core::array::from_fn(|r| vandq_u32(t19[r], vdupq_n_u32(255))));
				let t20 = cne_r(x20, t4);
				let t21 = t20 & live;
				if any(&t21) {
					let t22 = splat(4u32);
					let t23 = x10 + t22;
					let t24: R<2> = lo(t23);
					let t25 = x0 + cat_w(t24, Z2);
					x21 = lda_u32(t25, live);
					let t26 = splat(64u32);
					x22 = x21 & t26;
					let t27 = cne_r(x22, t0);
					let mut t28 = Z2;
					let t29 = live & t27;
					let t30 = live & !t27;
					{
						let t31 = splat(x8);
						t28 = bsl_r(t29, t31, t28);
					}
					{
						t28 = bsl_r(t30, x10, t28);
					}
					x23 = t28;
					let t32: R<2> = lo(x13);
					x24 = x23 + t32;
					let t33 = splat(152u32);
					let t34 = x10 + t33;
					let t35: R<2> = lo(t34);
					let t36 = x0 + cat_w(t35, Z2);
					x25 = lda_u64(t36, live);
					let t37 = splat(160u32);
					let t38 = x10 + t37;
					let t39: R<2> = lo(t38);
					let t40 = x0 + cat_w(t39, Z2);
					x26 = lda_u32(t40, live);
					let t41 = ne64(x25, splat64(0u64));
					x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t41[r])));
					let t42 = clt_r(x6, x26);
					x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t42[r])));
					let t43 = x27 & x28;
					x29 = R(core::array::from_fn(|r| vandq_u32(t43[r], vdupq_n_u32(255))));
					let t44: R<2> = lo(x25);
					x30 = x10 + t44;
					let t45 = cne_r(x29, t4);
					let mut t46 = Z2;
					let t47 = live & t45;
					let t48 = live & !t45;
					{
						t46 = bsl_r(t47, x30, t46);
					}
					{
						t46 = bsl_r(t48, x24, t46);
					}
					x31 = t46;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = x6 - x12;
		let t49 = splat(40u32);
		x36 = x11 + t49;
		x37 = id99151583d553e8f(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t50 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t50, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t51 = splat(x41);
		x42 = id99151583d553e8f(l, lid0, live, x0, t51, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn ibde5ee060acccb09(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x2);
	let t0 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	let t1 = clt_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, x3, t2);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `wv_claimant`.
pub(super) unsafe fn ibdf06bcf656ee879(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<2> {
	let [mut x11, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = iota(x8);
	let t2 = splat(3u32);
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x6 as *const u8, t4, 1);
	let t6: R<2> = R(core::array::from_fn(|r| vshlq_u32(t5[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
	let t7 = splat(6u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & !t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = if6d0b7c9467fa1c3(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t11 = regs2(t13);
		} else {
			t11 = i455e74f9c43bc077(l, lid0, t9, x1, x4, x6, t1, x9);
		}
		let t16 = splat(4294967295u32);
		let t17 = ceq_r(t11, t16);
		t10 = bsl_r(t9, t17, t10);
	}
	let t18 = live & t10;
	{
		let t19 = splat(4294967295u32);
		res = bsl_r(t18, t19, res);
		live = live & !t18;
	}
	if any(&live) {
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, x8.wrapping_add(j as u32), 0u32);
				t22[j] = t24;
			}
			t20 = regs2(t22);
		} else {
			let t25 = splat64(x6 as usize as u64);
			let t26 = Z2;
			t20 = i3440cf059c1b5924(l, lid0, live, t25, t1, t26);
		}
		let t27 = ix_on(live, t20);
		let t28 = ld_u32(x6 as *const u8, t27, 1);
		let t29: R<2>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = words2(t28);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x1, t31[j], x9);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			let t36 = splat(x9);
			t29 = iff65a2ae1240dfca(l, lid0, live, t35, t28, t36);
		}
		x11 = t29;
		let t37: R<2>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let mut t39 = [0u32; 8];
			let mut t40 = t38;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = if08d461076d4e639(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9, x10);
				t39[j] = vgetq_lane_u32::<0>(t41[0]);
			}
			t37 = regs2(t39);
		} else {
			t37 = ibd4cbb44d4f2d2e3(l, lid0, live, x1, x4, x6, t1, x9, x10);
		}
		x12 = i4b3876089d034568(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t1, x11, t37, x9, x10);
		let t42 = splat(4294967295u32);
		let t43 = cne_r(x12, t42);
		let t44 = splat(4u32);
		let t45 = t44 * x12;
		let t46 = Z2;
		let t47 = t45 + t46;
		let t48 = t44 * t47;
		let t49 = splat(384u32);
		let t50 = t49 + t48;
		let t51 = ix_on(live, t50);
		let t52 = ld_u32(x7 as *const u8, t51, 1);
		let t53 = iota(x8.wrapping_add(1u32));
		let t54 = ceq_r(t52, t53);
		let t55 = t43 & t54;
		let mut t56 = Z2;
		let t57 = live & t55;
		let t58 = live & !t55;
		{
			t56 = bsl_r(t57, x12, t56);
		}
		{
			t56 = bsl_r(t58, t42, t56);
		}
		res = bsl_r(live, t56, res);
		live = live & !live;
	}
	res
}

/// `rec_b`.
pub(super) unsafe fn ibea17162546cb275(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 192);
	let t3 = splat(2u32);
	let t4 = t3 * x1;
	let t5 = t4 + x2;
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 192);
	let t8 = t5 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `clif_f16_size`.
pub(super) unsafe fn ibf112e3fa33cf74c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = ib442099aa52bd358(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i510e486e7e244b00(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn ibf12e0dfc47d0513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `text_same`.
pub(super) unsafe fn ibf2d62e05d846b20(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x2 = [[0u8; 40]; 8];
	let mut x3 = [[0u8; 40]; 8];
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i84e508317d5a7390(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let t2 = i84e508317d5a7390(l, lid0, live, x1b, x1i);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10: *const u8 = ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t11 = i3f8c6069bb6b026a(l, lid0, t10);
				t8[j] = t11 as u32;
			}
			t6 = regs2(t8);
		} else {
			t6 = i19d308f22aa905f3(l, lid0, t4, x2.as_mut_ptr() as *const u8, 0u32);
		}
		x4 = t6;
		let t12: R<2>;
		let t13 = bits(&t4);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t17 = i3f8c6069bb6b026a(l, lid0, t16);
				t14[j] = t17 as u32;
			}
			t12 = regs2(t14);
		} else {
			t12 = i19d308f22aa905f3(l, lid0, t4, x3.as_mut_ptr() as *const u8, 0u32);
		}
		x5 = t12;
		let t18 = cne_r(x4, x5);
		let t19 = t4 & t18;
		{
			let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		let t21 = t4 & live;
		if any(&t21) {
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t21 & t23;
			{
				let t25 = splat((-1i32) as u32);
				let t26 = ceq_r(x4, t25);
				res = bsl_r(t24, t26, res);
				live = live & !t24;
			}
		}
		let t27 = t4 & live;
		t4 = t4 & live;
	}
	res
}

/// `merge_digests_inner`.
pub(super) unsafe fn ibf52394449453769(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i31dbde9244ca8182(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	if42df3193fc9e619(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `ch_pv_step`.
#[inline(never)]
pub(super) unsafe fn ibf5c35ea65c5f29a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = x3;
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = splat(2u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t7, 56);
		let t9: R<2>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = words4(x1);
			let t12 = words2(t8);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 20u32);
				t13[j] = t15;
			}
			t9 = regs2(t13);
		} else {
			t9 = i1d6107b802806e0e(l, lid0, t5, x1, t8, 20u32);
		}
		let t16 = Z2;
		let t17 = cne_r(t9, t16);
		t6 = bsl_r(t5, t17, t6);
	}
	let t18 = live & t6;
	if any(&t18) {
		let t19 = Z2;
		let t20 = ceq_r(x3, t19);
		let t21 = t18 & t20;
		{
			let t22 = splat(4294967294u32);
			res = bsl_r(t21, t22, res);
			live = live & !t21;
		}
		let t23 = t18 & live;
		if any(&t23) {
			let t24 = splat(1u32);
			let t25 = x3 - t24;
			x4 = bsl_r(t23, t25, x4);
		}
	}
	if any(&live) {
		let t26 = ix_on(live, t0);
		let t27 = ld_u64(x2b as *const u8, t26, 56);
		let t28 = ix_on(live, t0);
		let t29 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t28, 56);
		let t30 = splat64(0i64 as u64);
		x5 = i7dbdae0436ccd8e1(l, lid0, live, x0, t27, t29, 1i32 != 0, t30, t30);
		let mut t31 = live;
		loop {
			let t32 = splat(4294967295u32);
			let t33 = cne_r(x5, t32);
			t31 = t31 & t33;
			if !any(&t31) { break; }
			let mut t34 = Z2;
			let t35 = ix_on(t31, t0);
			let t36 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t35, 56);
			let t37 = ix_on(t31, t0);
			let t38 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t37, 56);
			let t39 = icf626096bdf400eb(l, lid0, t31, x0, x1, t36, t38, x5);
			let t40 = !t39;
			let t41 = t31 & t40;
			if any(&t41) {
				t34 = t34 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t34[r])));
			if any(&t42) {
				let t43 = Z2;
				let t44 = ceq_r(x4, t43);
				let t45 = t42 & t44;
				{
					res = bsl_r(t45, x5, res);
					live = live & !t45;
				}
				let t46: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t34[r])));
				if any(&t46) {
					let t47 = x4;
					x4 = x4 + t46;
				}
			}
			let t48 = t31 & live;
			if any(&t48) {
				let t49 = ix_on(t48, t0);
				let t50 = ld_u64(x2b as *const u8, t49, 56);
				let t51 = ix_on(t48, t0);
				let t52 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t51, 56);
				let t53 = i13051206617fb895(l, lid0, t48, x0, x5);
				let t54 = i01879d3765351561(l, lid0, t48, x0, x5);
				let t55 = i7dbdae0436ccd8e1(l, lid0, t48, x0, t50, t52, 0i32 != 0, t53, t54);
				x5 = bsl_r(t48, t55, x5);
			}
			t31 = t31 & live;
		}
		if any(&live) {
			let t56 = splat(4294967295u32);
			res = bsl_r(live, t56, res);
			live = live & !live;
		}
	}
	res
}

/// `enc_join`.
pub(super) unsafe fn ibf85660c8c9149d4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0.wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 88];
	let mut x3: *const u8 = core::ptr::null();
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: i64 = 0;
	let mut x10: i64 = 0;
	let mut x13: u32 = 0;
	let mut x11_0: u64 = 0;
	let mut x12_0: u64 = 0;
	let mut x11_8: i64 = 0;
	let mut x12_8: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = a0;
	((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(9223372036854775807i64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((-9223372036854775807i64).wrapping_sub(1i64));
	((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	let t0 = i2cd832293d347ab1(l, lid0, live);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
	let t1 = i49603c8a2b0ca8f2(l, lid0, live);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(a1);
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6.wrapping_mul(128u32) < a1) { break; }
		x7 = a2.wrapping_add(x6.wrapping_mul(a3));
		x8 = i5448c2ef59dd0f74(l, lid0, live, 128u32, a1.wrapping_sub(x6.wrapping_mul(128u32)));
		x9 = (x3.wrapping_add((x7 as u64) as usize) as *const i64).read_unaligned();
		x10 = (x3.wrapping_add((x7.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		x11_0 = (x3.wrapping_add((x7.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned();
		x11_8 = (x3.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned();
		x12_0 = (x3.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
		x12_8 = (x3.wrapping_add((x7.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned();
		x13 = (x3.wrapping_add((x7.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
		(x3.wrapping_add((x7.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
		(x3.wrapping_add((x7.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		let t2: i64;
		if ((x9) < (((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned())) {
			t2 = x9;
		} else {
			t2 = ((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(t2);
		let t3: i64;
		if ((x10) > (((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned())) {
			t3 = x10;
		} else {
			t3 = ((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(t3);
		let t4: i64;
		if ((x9) > (((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned())) {
			t4 = x9;
		} else {
			t4 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(t4);
		let mut t5 = [0u8; 16];
		(t5.as_mut_ptr().add(0) as *mut u64).write_unaligned(x11_0);
		(t5.as_mut_ptr().add(8) as *mut i64).write_unaligned(x11_8);
		let t6 = icd06b74128c6fbb7(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(40usize), t5.as_ptr());
		if any(&live) { core::ptr::copy(t6.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
		let mut t7 = [0u8; 16];
		(t7.as_mut_ptr().add(0) as *mut u64).write_unaligned(x12_0);
		(t7.as_mut_ptr().add(8) as *mut i64).write_unaligned(x12_8);
		let t8 = i6ace19d42906bf5d(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(56usize), t7.as_ptr());
		if any(&live) { core::ptr::copy(t8.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
		((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned().wrapping_add(x13 & 65535u32));
		let t9 = i5dff316fc1db7073(l, lid0, live, (x10 as u64).wrapping_sub(x9 as u64));
		((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add((x8 as u64).wrapping_mul(t9 as u64)));
		let mut t10: bool = x5;
		if !t10 {
			t10 = x13.wrapping_shr(16u32 as u32) != 0u32;
		}
		x5 = t10;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12: i64;
	if ((a1) == (0u32)) {
		t12 = 0i64;
	} else {
		t12 = i6243ec1188c272d6(l, lid0, live, x0, x1, 0u32);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(t12);
	let t13: i64;
	if ((a1) == (0u32)) {
		t13 = 0i64;
	} else {
		let t14 = i6243ec1188c272d6(l, lid0, live, x0, x1, a1.wrapping_sub(1u32));
		t13 = ibd7d757c3beef502(l, lid0, live, ((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned(), t14, a1);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(t13);
	(x3.wrapping_add((x2 as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(56u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(64u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(72u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(80u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const i64).read_unaligned());
	let t15: u32;
	if x5 {
		t15 = 1u32;
	} else {
		t15 = 0u32;
	}
	(x3.wrapping_add((x2.wrapping_add(88u32) as u64) as usize) as *mut u32).write_unaligned(t15);
}

/// `layer_get`.
pub(super) unsafe fn ibf8fc4f6b8ebd9bd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i44c231b308580042(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = words4(t7);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t5, t7, t11, x2);
		}
		res = bsl_w(t5, t12, res);
		live = live & !t5;
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<4>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t24, t25, x1, x2);
			}
			res = bsl_w(t24, t26, res);
			live = live & !t24;
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i80d994ca27dbd6c7(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i65892bd76409583f(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_map_holds`.
pub(super) unsafe fn ibf9365fc8c2ac328(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 120);
		let t11 = splat(8u32);
		let t12 = t11 * x7;
		let t13 = t12 + t5;
		let t14 = splat(4u32);
		let t15 = t14 * t13;
		let t16 = splat(480u32);
		let t17 = t16 + t15;
		let t18: R<2> = lo(t17);
		let t19 = t10 + cat_w(t18, Z2);
		x8 = lda_u32(t19, t7);
		let t20: R<2>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = words4(x1);
			let t23 = words2(x8);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 120);
		let t29 = t11 * x7;
		let t30 = t29 + t2;
		let t31 = t14 * t30;
		let t32 = t16 + t31;
		let t33: R<2> = lo(t32);
		let t34 = t28 + cat_w(t33, Z2);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37 = clt_r(t36, x6);
			t35 = t35 & t37;
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = iea76f0c8991c66be(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42 = t35 & t41;
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t42, t43, res);
				live = live & !t42;
			}
			let t44 = t35 & live;
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = t35 & live;
		}
		let t46 = t7 & live;
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t46, t47, res);
			live = live & !t46;
		}
	}
	if any(&live) {
		let t48: R<4>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words4(x0);
			let t51 = words2(x3);
			let mut t52 = [0u32; 16];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[8 + j] = (t55 >> 32) as u32;
			}
			t48 = regs4(t52);
		} else {
			t48 = i267111b96051d50f(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59 = clt_r(t58, x6);
			t57 = t57 & t59;
			if !any(&t57) { break; }
			let t60: R<4>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = words4(x12);
				let t63 = words2(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[8 + j] = (t67 >> 32) as u32;
				}
				t60 = regs4(t64);
			} else {
				let t68 = splat(x13);
				t60 = i1c5ec8f209decd30(l, lid0, t57, x12, x7, t68);
			}
			let t69 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71 = t57 & t70;
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t71, t72, res);
				live = live & !t71;
			}
			let t73 = t57 & live;
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = t57 & live;
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t75, res);
			live = live & !live;
		}
	}
	res
}

/// `uglycl_op`.
pub(super) unsafe fn ibfa86a326b842668(l: &Launch, lid0: u32, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = x1.wrapping_add(x2);
			return res;
		}
		if t0 <= 1u32 {
			res = x1.wrapping_sub(x2);
			return res;
		}
		if t0 <= 2u32 {
			res = x1.wrapping_mul(x2);
			return res;
		}
		if t0 <= 3u32 {
			let t2: u32;
			if ((x2) == (0u32)) {
				t2 = 0u32;
			} else {
				t2 = x1.checked_div(x2).unwrap_or(0);
			}
			res = t2;
			return res;
		}
		if t0 <= 4u32 {
			let t3: u32;
			if ((x2) == (0u32)) {
				t3 = 0u32;
			} else {
				let t4: u32;
				if (((x1).checked_rem(x2).unwrap_or(0)) != (0u32)) {
					t4 = 1u32;
				} else {
					t4 = 0u32;
				}
				t3 = x1.checked_div(x2).unwrap_or(0).wrapping_add(t4);
			}
			res = t3;
			return res;
		}
		if t0 <= 5u32 {
			let t5: u32;
			if ((x1) < (x2)) {
				t5 = x1;
			} else {
				t5 = x2;
			}
			res = t5;
			return res;
		}
		if t0 <= 6u32 {
			let t6: u32;
			if ((x1) > (x2)) {
				t6 = x1;
			} else {
				t6 = x2;
			}
			res = t6;
			return res;
		}
		if t0 <= 7u32 {
			let t7: u32;
			if ((x1) < (x2)) {
				t7 = 1u32;
			} else {
				t7 = 0u32;
			}
			res = t7;
			return res;
		}
		if t0 <= 8u32 {
			let t8: u32;
			if ((x1) <= (x2)) {
				t8 = 1u32;
			} else {
				t8 = 0u32;
			}
			res = t8;
			return res;
		}
		if t0 <= 9u32 {
			let t9: u32;
			if ((x1) == (x2)) {
				t9 = 1u32;
			} else {
				t9 = 0u32;
			}
			res = t9;
			return res;
		}
		if t0 <= 10u32 {
			let t10: u32;
			if ((x1) != (x2)) {
				t10 = 1u32;
			} else {
				t10 = 0u32;
			}
			res = t10;
			return res;
		}
		if t0 <= 11u32 {
			let t11: u32;
			if ((x1) > (x2)) {
				t11 = 1u32;
			} else {
				t11 = 0u32;
			}
			res = t11;
			return res;
		}
		if t0 <= 12u32 {
			let t12: u32;
			if ((x1) >= (x2)) {
				t12 = 1u32;
			} else {
				t12 = 0u32;
			}
			res = t12;
			return res;
		}
		if t0 <= 13u32 {
			let mut t13: bool = x1 != 0u32;
			if t13 {
				t13 = x2 != 0u32;
			}
			let t14: u32;
			if t13 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			res = t14;
			return res;
		}
		if t0 <= 14u32 {
			let mut t15: bool = x1 != 0u32;
			if !t15 {
				t15 = x2 != 0u32;
			}
			let t16: u32;
			if t15 {
				t16 = 1u32;
			} else {
				t16 = 0u32;
			}
			res = t16;
			return res;
		}
		if t0 <= 15u32 {
			res = 0u32;
			return res;
		}
	}
	res
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn ibfda68b2bf394744(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z2; 4];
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
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	x19 = i73aee4535311dec9(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(44u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z2;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = x20 + t19;
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = ib28306d6ee9446db(l, lid0, arg0, x16, x17, x13);
	x23 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24 = clt_r(t22, t23);
		let mut t25: R<2> = t24;
		if any(&t24) {
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = iec229073dafd6695(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = regs2(t28);
			} else {
				t26 = i741d2d3e57ad0b95(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = bsl_r(t24, t26, t25);
		}
		x26 = t25;
		let mut t31 = Z2;
		let t32 = !x26;
		{
			let t33 = splat(1u32);
			t31 = bsl_r(x26, t33, t31);
		}
		{
			t31 = bsl_r(t32, t18, t31);
		}
		let t34 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<2>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = i447ab9bd3e9051b0(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<2>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 8];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i73aee4535311dec9(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = regs2(t44);
			} else {
				let t47 = i73aee4535311dec9(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(36u32);
			let t49 = t48 * t42;
			let t50 = t36 + t49;
			let t51 = x20 + x27_0;
			let t52 = splat(2u32);
			let t53 = t52 * t51;
			let t54 = t53 + t18;
			let t55 = splat(4u32);
			let t56 = t55 * t54;
			let t57 = t50 + t56;
			let t58 = splat(x13);
			let t59 = words2(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<2>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = regs2(t62);
			} else {
				let t65 = i447ab9bd3e9051b0(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<2>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i73aee4535311dec9(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = regs2(t68);
			} else {
				let t71 = i73aee4535311dec9(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72 = t48 * t66;
			let t73 = t60 + t72;
			let t74 = x20 + x27_0;
			let t75 = t52 * t74;
			let t76 = splat(1u32);
			let t77 = t75 + t76;
			let t78 = t55 * t77;
			let t79 = t73 + t78;
			let t80 = words2(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

/// `semi_key`.
pub(super) unsafe fn ibfeee6dd5ca29fd9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: &mut R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 1i32 != 0;
	let t1 = i471ac3324321d44d(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i471ac3324321d44d(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}


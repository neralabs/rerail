//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_size_inner`.
pub(super) unsafe fn i676c896996d1fabe(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x15, mut x20, mut x21, mut x22] = [Z2; 4];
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = 0u32;
		x14 = 16u32;
		let t11 = Z2;
		x15 = t11;
		x16 = 0u32;
		x17 = 0u32;
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		let mut t12 = live;
		loop {
			let t13: R<2>;
			let t14 = bits(&t12);
			if t14.count_ones() <= 2 {
				let mut t15 = [0u32; 8];
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = ib088d4c63183690b(l, lid0, splat(u32::MAX), x11);
					t15[j] = t17;
				}
				t13 = regs2(t15);
			} else {
				let t18 = ib088d4c63183690b(l, lid0, t12, x11);
				t13 = splat(t18);
			}
			let t19 = splat(x19);
			let t20 = clt_r(t19, t13);
			t12 = t12 & t20;
			if !any(&t12) { break; }
			let t21: R<2>;
			let t22 = bits(&t12);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 8];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x19, 3u32);
					t23[j] = t25;
				}
				t21 = regs2(t23);
			} else {
				let t26 = i42df9b8a8d868343(l, lid0, t12, x11, x19, 3u32);
				t21 = splat(t26);
			}
			let t27 = ix_on(t12, t21);
			let t28 = ld_u32(x11 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(t28[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t30 = splat(6u32);
			let t31 = ceq_r(t29, t30);
			let t32 = t31 & t12;
			if any(&t32) {
				let t33: R<2>;
				let t34 = bits(&t12);
				if t34.count_ones() <= 2 {
					let mut t35 = [0u32; 8];
					let mut t36 = t34;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x19, 0u32);
						t35[j] = t37;
					}
					t33 = regs2(t35);
				} else {
					let t38 = i42df9b8a8d868343(l, lid0, t12, x11, x19, 0u32);
					t33 = splat(t38);
				}
				let t39 = ix_on(t12, t33);
				let t40 = ld_u32(x11 as *const u8, t39, 1);
				let t41: R<2>;
				let t42 = bits(&t12);
				if t42.count_ones() <= 2 {
					let t43 = words2(t40);
					let mut t44 = [0u32; 8];
					let mut t45 = t42;
					while t45 != 0 {
						let j = t45.trailing_zeros() as usize;
						t45 &= t45 - 1;
						let t46 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x12, t43[j], x18);
						t44[j] = t46;
					}
					t41 = regs2(t44);
				} else {
					let t47 = splat64(x12 as usize as u64);
					let t48 = splat(x18);
					t41 = if1e211e0d53d5bda(l, lid0, t12, t47, t40, t48);
				}
				x20 = t41;
				let t49: R<2>;
				let t50 = bits(&t12);
				if t50.count_ones() <= 2 {
					let t51 = words2(x20);
					let mut t52 = [0u32; 8];
					let mut t53 = t50;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x12, t51[j]);
						t52[j] = t54;
					}
					t49 = regs2(t52);
				} else {
					let t55 = splat64(x12 as usize as u64);
					t49 = icbe997ebadc373c4(l, lid0, t12, t55, x20);
				}
				x21 = t49;
				let t56 = x13;
				x13 = x13.wrapping_add(1u32);
				let t57: R<2>;
				let t58 = bits(&t12);
				if t58.count_ones() <= 2 {
					let t59 = words2(x20);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = i283980a6afa5ba60(l, lid0, splat(u32::MAX), x12, t59[j]);
						t60[j] = if t62 { u32::MAX } else { 0 };
					}
					t57 = regs2(t60);
				} else {
					t57 = i967fdf03d8304e3e(l, lid0, t12, x12, x20);
				}
				let t63 = t57 & t12;
				if any(&t63) {
					let t64 = x16;
					x16 = x16.wrapping_add(1u32);
					let t65 = splat(2u32);
					let t66 = x21 + t65;
					let t67 = cgt_r(t66, x15);
					let t68 = t67 & t12;
					if any(&t68) {
						let t69 = x21 + t65;
						x15 = bsl_r(t12, t69, x15);
					}
					let t70 = splat(1u32);
					let t71 = x21 - t70;
					let t72 = splat(11u32);
					let t73 = t71 + t72;
					let t74 = cgt_r(t73, x15);
					let t75 = t74 & t12;
					if any(&t75) {
						let t76 = x21 - t70;
						let t77 = t76 + t72;
						x15 = bsl_r(t12, t77, x15);
					}
				} else {
					let t78 = cgt_r(x21, x15);
					let t79 = t78 & t12;
					if any(&t79) {
						x15 = bsl_r(t12, x21, x15);
					}
				}
			}
			let t80 = t12 & live;
			let t81 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		loop {
			if !(x14 < 2u32.wrapping_mul(x13)) { break; }
			x14 = x14.wrapping_mul(2u32);
		}
		if ((x16) > (0u32)) {
			x17 = ie17c5245cd2672f2(l, lid0, live, 2u32.wrapping_mul(x16));
		}
		let t82 = splat(8u32);
		let t83 = t82 * x15;
		let t84 = splat(x14);
		let t85 = t83 * t84;
		let t86 = splat(384u32.wrapping_add(16u32.wrapping_mul(x14)));
		x22 = t86 + t85;
		let t87 = t82 * x15;
		let t88 = splat(16u32);
		let t89 = t88 + t87;
		let t90 = splat(x17);
		let t91 = t90 * t89;
		let t92 = x22 + t91;
		let t93 = cat_w(lo(t92), Z2);
		let t94 = ic39b5577d2f0ba3d(l, lid0, live, arg5, 4u32, t93);
		if !(t94) {
			return;
		}
		x23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x14);
		let t95 = bits(&live);
		if t95 != 0 {
		    let j = 31 - t95.leading_zeros() as usize;
		    (x23.wrapping_add(324usize) as *mut u32).write_unaligned(words2(x15)[j]);
		}
		(x23.wrapping_add(328usize) as *mut u32).write_unaligned(x17);
		x24 = 0u32;
		loop {
			if !(x24 < 4u32.wrapping_mul(x14)) { break; }
			(x23.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t96 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		x25 = 0u32;
		loop {
			if !(x25 < 4u32.wrapping_mul(x17)) { break; }
			let t97 = splat(4u32.wrapping_mul(x25));
			let t98 = x22 + t97;
			let t99 = words2(t98);
			stj_u32(live, t11, |j| (x23 as *mut u8).add(t99[j] as usize * 1));
			let t100 = x25;
			x25 = x25.wrapping_add(1u32);
		}
	}
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i67a59793b4c671ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i37d8bae8a687f37a(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `ukl_sg_sum`.
#[inline]
pub(super) unsafe fn i67b9bdc4ea8e86ce(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i07894f43a3499c32(l, lid0, live, x0);
	return res;
}

/// `px_word`.
pub(super) unsafe fn i67c4fd54a45ab1bb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i74cc5bcae0ac2465(l, lid0, live, x1);
	let t1 = splat(4u32);
	let t2 = t0 + t1;
	let t3 = splat(5u32);
	let t4 = t3 * x2;
	let t5 = splat(x3);
	let t6 = t4 + t5;
	let t7 = t1 * t6;
	let t8 = t2 + t7;
	let t9: R<2> = lo(t8);
	let t10 = x0 + cat_w(t9, Z2);
	res = lda_u32(t10, live);
	return res;
}

/// `ch_pv_head_arity`.
pub(super) unsafe fn i67d6709163d48ef0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x2b as *const u8, t6, 56);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t8, 56);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		let t12 = icfb3d2082cf714c9(l, lid0, t5, x0, t7, t9, t10, t11);
		res = bsl_r(t5, t12, res);
		live = live & !t5;
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t13, 56);
		let t15 = splat(1u32);
		let t16 = ceq_r(t14, t15);
		let t17 = live & t16;
		if any(&t17) {
			let t18 = ix_on(t17, t0);
			let t19 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t18, 56);
			let t20: R<2>;
			let t21 = bits(&t17);
			if t21.count_ones() <= 2 {
				let t22 = words2(t19);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t22[j], 16u32);
					t23[j] = t25;
				}
				t20 = regs2(t23);
			} else {
				let t26 = splat64(x1 as usize as u64);
				t20 = i1d6107b802806e0e(l, lid0, t17, t26, t19, 16u32);
			}
			let t27: R<2>;
			let t28 = bits(&t17);
			if t28.count_ones() <= 2 {
				let t29 = words2(t20);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = iad66f4e48ed3ecd0(l, lid0, splat(u32::MAX), t29[j]);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				t27 = i61ffaba85f7e2bd3(l, lid0, t17, t20);
			}
			res = bsl_r(t17, t27, res);
			live = live & !t17;
		}
		if any(&live) {
			let t33 = ix_on(live, t0);
			let t34 = ld_u32(x2b.wrapping_add(52u64 as usize) as *const u8, t33, 56);
			let t35 = ceq_r(t34, t15);
			let t36 = live & t35;
			if any(&t36) {
				let t37 = ix_on(t36, t0);
				let t38 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t37, 56);
				let t39: R<2>;
				let t40 = bits(&t36);
				if t40.count_ones() <= 2 {
					let t41 = words2(t38);
					let mut t42 = [0u32; 8];
					let mut t43 = t40;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t41[j], 44u32);
						t42[j] = t44;
					}
					t39 = regs2(t42);
				} else {
					let t45 = splat64(x1 as usize as u64);
					t39 = i1d6107b802806e0e(l, lid0, t36, t45, t38, 44u32);
				}
				let t46 = splat(16711680u32);
				let t47 = t39 & t46;
				let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(t47[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				res = bsl_r(t36, t48, res);
				live = live & !t36;
			}
			if any(&live) {
				let t49 = ix_on(live, t0);
				let t50 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t49, 56);
				let t51: R<2>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = words2(t50);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t53[j], 12u32);
						t54[j] = t56;
					}
					t51 = regs2(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i1d6107b802806e0e(l, lid0, live, t57, t50, 12u32);
				}
				let t58 = t51 + t15;
				res = bsl_r(live, t58, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `probe_val`.
pub(super) unsafe fn i67f0783701390ef3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = eq64(t1, splat64(0u64));
	let t3 = live & t2;
	{
		let t4: R<4>;
		if ((x1) == (0u32)) {
			let t5 = x0 + splat64(96u64);
			t4 = lda_u64(t5, t3);
		} else {
			let t6 = x0 + splat64(104u64);
			t4 = lda_u64(t6, t3);
		}
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t7 = x0 + splat64(132u64);
		let t8 = lda_u32(t7, live);
		let t9 = splat(4294967295u32);
		let t10 = cne_r(t8, t9);
		let t11 = live & t10;
		{
			let t12 = x0 + splat64(8u64);
			let t13 = lda_u64(t12, t11);
			let t14 = x0 + splat64(132u64);
			let t15 = lda_u32(t14, t11);
			let t16 = splat(8u32.wrapping_mul(x1));
			let t17 = t15 + t16;
			let t18: R<2> = lo(t17);
			let t19 = t13 + cat_w(t18, Z2);
			let t20 = lda_u64(t19, t11);
			res = bsl_w(t11, t20, res);
			live = live & !t11;
		}
		if any(&live) {
			let t21 = x0 + splat64(8u64);
			let t22 = lda_u64(t21, live);
			let t23 = x0 + splat64(128u64);
			let t24 = lda_u32(t23, live);
			let t25 = x0 + splat64(120u64);
			let t26 = lda_u64(t25, live);
			let t27 = shr64(t26, (4u32.wrapping_mul(x1) as u64) as u32);
			let t28: R<2> = lo(t27);
			let t29 = splat(15u32);
			let t30 = t28 & t29;
			let t31: R<4>;
			let t32 = bits(&live);
			if t32.count_ones() <= 2 {
				let t33 = words4(t22);
				let t34 = words2(t24);
				let t35 = words2(t30);
				let mut t36 = [0u32; 16];
				let mut t37 = t32;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j]);
					let t39: u64 = t38 as u64;
					t36[j] = t39 as u32;
					t36[8 + j] = (t39 >> 32) as u32;
				}
				t31 = regs4(t36);
			} else {
				t31 = i1c5ec8f209decd30(l, lid0, live, t22, t24, t30);
			}
			res = bsl_w(live, t31, res);
			live = live & !live;
		}
	}
	res
}

/// `enc_of`.
pub(super) unsafe fn i67fb54258533faf9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3b: *const u8, x3i: u32) -> [[u8; 192]; 8] {
	let mut x4 = [[0u8; 192]; 8];
	let mut live = k;
	let mut res: [[u8; 192]; 8] = [[0u8; 192]; 8];
	if !any(&live) { return res; }
	let t0 = ia03c8e1ff5d46667(l, lid0, live, x0b, x0i, x2);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 80); } }
	let t2 = words2(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy((x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(104)), ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 104); } }
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = iota(x3i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t7, 104);
	let t9 = ix_on(live, t6);
	let t10 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t9, 104);
	let t11 = ic7aab19cdb1ec431(l, lid0, live, t5, 32u32, t8, t10);
	let t12 = iota(0u32);
	let t13 = words2(t12);
	stj_u32(live, t11, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t13[j] as usize * 192));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *const [u8; 192]).read_unaligned(); } }
	return res;
}

/// `phase_bloom_open`.
pub(super) unsafe fn i68316b089353d6af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, arg5: *const u8) {
    let a0: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	x4 = 0u32;
	x5 = ie887d30dd9d84611(l, lid0, live, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i86be5c68b4e5ff9a(l, lid0, splat(u32::MAX), a0);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = i86be5c68b4e5ff9a(l, lid0, t0, a0);
			t2 = splat(t7);
		}
		x6 = t2;
		x7 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 64u32, 64u32);
		let t8 = splat(8u32);
		let t9 = t8 * x6;
		let t10 = splat(64u32);
		x8 = i9768c76b245be2e4(l, lid0, t0, arg5, 1u32, t9, t10);
		let t11 = splat(4294967295u32);
		let t12 = ceq_r(x7, t11);
		let t13 = ceq_r(x8, t11);
		let t14 = t12 | t13;
		let t15 = t0 & t14;
		{
			live = live & !t15;
		}
		let t16 = t0 & live;
		if any(&t16) {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let t18 = words2(x7);
				let t19 = words2(x8);
				let t20 = words2(x6);
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t18[j], t19[j], t20[j], 8u32);
				}
			} else {
				i56bee6919b727b41(l, lid0, t16, x1, x7, x8, x6, 8u32);
			}
			let t22: R<2>;
			let t23 = bits(&t16);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i189b1b28db1003b4(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
					t24[j] = t26;
				}
				t22 = regs2(t24);
			} else {
				let t27 = i189b1b28db1003b4(l, lid0, t16, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
				t22 = splat(t27);
			}
			let t28 = t8 * t22;
			let t29 = splat(400u32);
			let t30 = t29 + t28;
			let t31 = cat_w(lo(x7), Z2);
			let t32 = words2(t30);
			stj_u64(t16, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
		}
		let t33 = t0 & live;
		let t34 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `wv_xsame`.
pub(super) unsafe fn i686f2273488517ad(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>, x12: u32, x13: u32) -> R<2> {
	let mut x14: [R<2>; 6] = [Z2; 6];
	let mut x17: u32 = 0;
	let [mut x15, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i6f5a55b25f716dd4(l, lid0, live, x1, x4, x6, x11, x12, x13, &mut x14);
	let t1 = !t0;
	let t2 = cne_r(x14[4], x10);
	let t3 = t1 | t2;
	let t4 = cne_r(x14[1], x9);
	let t5 = t3 | t4;
	let t6 = live & t5;
	{
		let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8: R<2>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = words2(x11);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t10[j], 0u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x6 as usize as u64);
			let t15 = Z2;
			t8 = i3440cf059c1b5924(l, lid0, live, t14, x11, t15);
		}
		let t16 = ix_on(live, t8);
		let t17 = ld_u32(x6 as *const u8, t16, 1);
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = words2(t17);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x1, t20[j], x12);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			let t25 = splat(x12);
			t18 = iff65a2ae1240dfca(l, lid0, live, t24, t17, t25);
		}
		x15 = t18;
		x16 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x17 = 0u32;
		let mut t26 = live;
		loop {
			let t27 = splat(x17);
			let t28 = clt_r(t27, x9);
			let t29 = t28 & x16;
			t26 = t26 & t29;
			if !any(&t26) { break; }
			let t30 = splat(x17);
			let t31 = idac7af308089433b(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t30);
			let t32 = splat(x17);
			let t33 = idac7af308089433b(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x11, x15, t32);
			let t34 = eq64(t31, t33);
			x16 = bsl_r(t26, t34, x16);
			let t35 = t26 & live;
			let t36 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		res = bsl_r(live, x16, res);
		live = live & !live;
	}
	res
}

/// `enc_region`.
pub(super) unsafe fn i68732970d93581a7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: R<2>, x5: u32, x6: R<2>, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(words2(x1)[j]);
	}
	let t1 = bits(&live);
	if t1 != 0 {
	    let j = 31 - t1.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(words2(x2)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(words2(x4)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(words2(x6)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	let t4 = splat(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t5 = t4 + x2;
	let t6 = bits(&live);
	if t6 != 0 {
	    let j = 31 - t6.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
	}
}

/// `sk_page_at`.
pub(super) unsafe fn i68763132ef77cfc5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2 = t0 & t1;
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4 = t2 & t3;
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8: R<2> = lo(x2);
		t5 = bsl_r(t6, t8, t5);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = bsl_r(t7, t9, t5);
	}
	res = t5;
	return res;
}

/// `wn_gadd`.
#[inline(never)]
pub(super) unsafe fn i6894f63751cb6378(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x6 = [[0u8; 136]; 8];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat64(0i64 as u64);
	x7 = i341be2a7d728cccc(l, lid0, live, t0, x1, x2, x4, 0i32 != 0, t1, x6.as_mut_ptr() as *const u8, 0u32);
	x8 = ib27756f799afaf3c(l, lid0, live, x0, 0u32, x3, x6.as_mut_ptr() as *const u8, 0u32, x7);
	let t2 = splat(8u32);
	let t3 = x8 + t2;
	let t4 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t5 = splat(8u32.wrapping_mul(t4));
	let t6 = t3 + t5;
	let t7 = Z2;
	let t8 = t6 + t7;
	let t9 = words2(t8);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t9[j] as usize * 1));
	let t10 = x8 + t2;
	let t11 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t12 = splat(8u32.wrapping_mul(t11));
	let t13 = t10 + t12;
	let t14 = splat(4u32);
	let t15 = t13 + t14;
	let t16 = words2(t15);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t16[j] as usize * 1));
	let t17 = x8 + t2;
	let t18 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t19 = splat(8u32.wrapping_mul(t18));
	let t20 = t17 + t19;
	let t21 = t20 + t2;
	let t22 = words2(t21);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
	let t23 = x8 + t2;
	let t24 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t25 = splat(8u32.wrapping_mul(t24));
	let t26 = t23 + t25;
	let t27 = splat(20u32);
	let t28 = t26 + t27;
	let t29 = words2(t28);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	let t30 = x8 + t2;
	let t31 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t32 = splat(8u32.wrapping_mul(t31));
	let t33 = t30 + t32;
	let t34 = splat(24u32);
	let t35 = t33 + t34;
	let t36 = words2(t35);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t36[j] as usize * 1));
	let t37 = x8 + t2;
	let t38 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t39 = splat(8u32.wrapping_mul(t38));
	let t40 = t37 + t39;
	let t41 = splat(32u32);
	let t42 = t40 + t41;
	let t43 = words2(t42);
	stj_u64(live, t1, |j| (x0 as *mut u8).add(t43[j] as usize * 1));
	let t44 = x8 + t2;
	let t45 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t46 = splat(8u32.wrapping_mul(t45));
	let t47 = t44 + t46;
	let t48 = splat(40u32);
	let t49 = t47 + t48;
	let t50 = words2(t49);
	stj_u64(live, t1, |j| (x0 as *mut u8).add(t50[j] as usize * 1));
	let t51 = splat(2u32);
	let t52 = t51 * x5;
	let t53 = i7c05d21403e3b800(l, lid0, live, x0, t52);
	let t54 = x8 + t2;
	let t55 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t56 = splat(8u32.wrapping_mul(t55));
	let t57 = t54 + t56;
	let t58 = splat(12u32);
	let t59 = t57 + t58;
	let t60 = words2(t59);
	stj_u32(live, t53, |j| (x0 as *mut u8).add(t60[j] as usize * 1));
	let t61 = t51 * x5;
	let t62 = x8 + t2;
	let t63 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t64 = splat(8u32.wrapping_mul(t63));
	let t65 = t62 + t64;
	let t66 = splat(16u32);
	let t67 = t65 + t66;
	let t68 = words2(t67);
	stj_u32(live, t61, |j| (x0 as *mut u8).add(t68[j] as usize * 1));
	res = x8;
	return res;
}

/// `uglycl_gate_run_inner`.
pub(super) unsafe fn i68b323057e6cc612(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16: [R<2>; 16] = [Z2; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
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
		x11 = (arg2 as *const u32).read_unaligned();
		x12 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
		x13 = 0u32;
		let mut t11: bool = 320u32.wrapping_add(4u32.wrapping_mul(x11)) > (arg5.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t11 {
			t11 = 320u32.wrapping_add(4u32.wrapping_mul(x12)) > (arg5.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		if t11 {
			x13 = 4u32;
		} else {
			x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t12 = live;
			let mut t13 = Z2;
			loop {
				let mut t14 = Z2;
				x17 = 0u32;
				x18 = 0u32;
				x13 = 0u32;
				't15: loop {
					if !(x18 < x11) { break; }
					't16: {
						x19 = (x14.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned();
						let mut t17: bool = x19 == 1u32;
						if !t17 {
							t17 = x19 == 2u32;
						}
						let mut t18: bool = t17;
						if !t18 {
							t18 = x19 == 3u32;
						}
						if t18 {
							if (((x18).wrapping_add(1u32)) >= (x11)) {
								x13 = 2u32;
								break 't15;
							}
							x20 = (x14.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x18.wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned();
							x18 = x18.wrapping_add(2u32);
							if ((x19) == (3u32)) {
								if ((x17) == (0u32)) {
									x13 = 3u32;
									break 't15;
								}
								x17 = x17.wrapping_sub(1u32);
								if ((x20) >= (x12)) {
									x13 = 4u32;
									break 't15;
								}
								let t19 = (x17 as u64).wrapping_mul(4u64) as usize / 4;
								let t20 = bits(&t12);
								if t20 != 0 {
								    let j = 31 - t20.leading_zeros() as usize;
								    (x15.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(words2(x16[t19])[j]);
								}
							} else {
								if ((x17) == (16u32)) {
									x13 = 3u32;
									break 't15;
								}
								let mut t21: bool = x19 == 2u32;
								if t21 {
									t21 = x20 >= x12;
								}
								if t21 {
									x13 = 4u32;
									break 't15;
								}
								let t22: u32;
								if ((x19) == (1u32)) {
									t22 = x20;
								} else {
									t22 = (x15.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned();
								}
								let t23 = (x17 as u64).wrapping_mul(4u64) as usize / 4;
								let t24 = splat(t22);
								x16[t23] = bsl_r(t12, t24, x16[t23]);
								x17 = x17.wrapping_add(1u32);
							}
							break 't16;
						}
						x18 = x18.wrapping_add(1u32);
						if ((x19) == (19u32)) {
							if ((x17) == (0u32)) {
								x13 = 3u32;
								break 't15;
							}
							let t25 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
							let t26 = Z2;
							let t27 = ceq_r(x16[t25], t26);
							let mut t28 = Z2;
							let t29 = t12 & t27;
							let t30 = t12 & !t27;
							{
								let t31 = splat(1u32);
								t28 = bsl_r(t29, t31, t28);
							}
							{
								t28 = bsl_r(t30, t26, t28);
							}
							let t32 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
							x16[t32] = bsl_r(t12, t28, x16[t32]);
						} else {
							let mut t33: bool = x19 >= 4u32;
							if t33 {
								t33 = x19 <= 18u32;
							}
							if t33 {
								if ((x17) < (2u32)) {
									x13 = 3u32;
									break 't15;
								}
								x17 = x17.wrapping_sub(1u32);
								let t34 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
								let t35 = (x17 as u64).wrapping_mul(4u64) as usize / 4;
								let t36: R<2>;
								let t37 = bits(&t12);
								if t37.count_ones() <= 2 {
									let t38 = words2(x16[t34]);
									let t39 = words2(x16[t35]);
									let mut t40 = [0u32; 8];
									let mut t41 = t37;
									while t41 != 0 {
										let j = t41.trailing_zeros() as usize;
										t41 &= t41 - 1;
										let t42 = ibfa86a326b842668(l, lid0, x19, t38[j], t39[j]);
										t40[j] = t42;
									}
									t36 = regs2(t40);
								} else {
									t36 = ib822cb8e5903bb85(l, lid0, t12, x19, x16[t34], x16[t35]);
								}
								let t43 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
								x16[t43] = bsl_r(t12, t36, x16[t43]);
							} else {
								x13 = 1u32;
								break 't15;
							}
						}
					}
				}
				t12 = t12 & !t13;
				if any(&t12) {
					let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t12 = t12 & t44;
				}
				if !any(&t12) { break; }
			}
		}
		if ((x13) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x13);
		}
	}
}

/// `merge_seal_items_inner`.
pub(super) unsafe fn i68dc39d6751bd531(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = iefa17ee6a8d06f1b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iefa17ee6a8d06f1b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `wv_ent_v`.
pub(super) unsafe fn i68dc6404d0003d94(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x1 - t0;
	let t2 = i398b978bd722342d(l, lid0, live, x0, t1);
	let t3 = splat(8u32);
	let t4 = t3 * x2;
	let t5 = t2 + t4;
	let t6 = ix_on(live, t5);
	res = ld_u64(x0 as *const u8, t6, 1);
	return res;
}

/// `order_open_items_inner`.
pub(super) unsafe fn i68de6772216a9174(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i34a60ddd1d2ce5d7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i34a60ddd1d2ce5d7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `cache_next`.
#[inline]
pub(super) unsafe fn i691bc2074e04df60(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add((x1.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
	res = x1.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x2).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x3));
	return res;
}

/// `wv_xoutputs`.
pub(super) unsafe fn i6926b6d82fbfa07e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: u32, x4: R<4>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	x6 = i57573a10148c7564(l, lid0, live, t2, x2);
	let t3 = Z2;
	x8 = t3;
	let t4 = splat(10u32);
	let t5 = ceq_r(x6, t4);
	let t6: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 == 3u32 { u32::MAX } else { 0 }), t5[r])));
	let t7 = live & t6;
	if any(&t7) {
		let t8 = ie430e760667034c9(l, lid0, t7, x0b, x0i, x2, x4, x5);
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9 = splat(2u32);
		let t10 = ceq_r(x6, t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		if any(&t12) {
			let t14 = i023dbd6836918acd(l, lid0, t12, x0b, x0i, x2, &mut x7, &mut x8);
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(4294967295u32);
			t11 = bsl_r(t13, t15, t11);
		}
		x9 = t11;
		let t16 = splat(4294967295u32);
		let t17 = cne_r(x9, t16);
		let t18 = live & t17;
		if any(&t18) {
			let t19 = i7ae6e2bea294a700(l, lid0, t18, x0b, x0i, x2, x9, x4, x5);
			res = bsl_r(t18, t19, res);
			live = live & !t18;
		}
		if any(&live) {
			let t20 = splat(1u32);
			let t21 = ceq_r(x6, t20);
			let t22 = ceq_r(x6, t9);
			let t23 = t21 | t22;
			let t24 = live & t23;
			if any(&t24) {
				let t25 = ie714de8cb112ba70(l, lid0, t24, x0b, x0i, x2, 0i32 != 0, x4, x5);
				res = bsl_r(t24, t25, res);
				live = live & !t24;
			}
			if any(&live) {
				let t26 = splat(7u32);
				let t27 = ceq_r(x6, t26);
				let t28 = live & t27;
				if any(&t28) {
					let t29 = i85add0f8eb51cf35(l, lid0, t28, x0b, x0i, x1, x2);
					let mut t30 = Z2;
					let t31 = t28 & t29;
					let t32 = t28 & !t29;
					{
						t30 = bsl_r(t31, t20, t30);
					}
					{
						t30 = bsl_r(t32, t3, t30);
					}
					x7 = bsl_r(t28, t30, x7);
				}
				let t33 = live & !t27;
				if any(&t33) {
					let t34 = splat(4u32);
					let t35 = ceq_r(x6, t34);
					let t36 = t33 & t35;
					let mut t37: R<2> = t35;
					if any(&t36) {
						let t38 = ix_on(t36, t0);
						let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 144);
						let t40: R<2>;
						let t41 = bits(&t36);
						if t41.count_ones() <= 2 {
							let t42 = words4(t39);
							let t43 = words2(x2);
							let mut t44 = [0u32; 8];
							let mut t45 = t41;
							while t45 != 0 {
								let j = t45.trailing_zeros() as usize;
								t45 &= t45 - 1;
								let t46 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j]);
								t44[j] = t46;
							}
							t40 = regs2(t44);
						} else {
							t40 = i781c451ddbdf025e(l, lid0, t36, t39, x2);
						}
						let t47 = ceq_r(t40, t34);
						t37 = bsl_r(t36, t47, t37);
					}
					let t48 = t33 & t37;
					if any(&t48) {
						let t49 = ic60a8073807ed120(l, lid0, t48, x0b, x0i, x2, 0u32);
						let t50 = !t49;
						let t51 = t48 & t50;
						let mut t52: R<2> = t50;
						if any(&t51) {
							let t53 = ic60a8073807ed120(l, lid0, t51, x0b, x0i, x2, 1u32);
							let t54 = !t53;
							t52 = bsl_r(t51, t54, t52);
						}
						let mut t55 = Z2;
						let t56 = t48 & t52;
						let t57 = t48 & !t52;
						{
							t55 = bsl_r(t56, t20, t55);
						}
						{
							t55 = bsl_r(t57, t3, t55);
						}
						x7 = bsl_r(t48, t55, x7);
					}
					let t58 = t33 & !t37;
					if any(&t58) {
						let t59 = splat(3u32);
						let t60 = ceq_r(x6, t59);
						let t61 = ceq_r(x6, t34);
						let t62 = t60 | t61;
						let t63 = t58 & t62;
						if any(&t63) {
							let t64 = splat64(0u64);
							let t65 = ie714de8cb112ba70(l, lid0, t63, x0b, x0i, x2, 1i32 != 0, t64, t3);
							let t66 = cgt_r(t65, t3);
							let t67 = ix_on(t63, t0);
							let t68 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t67, 144);
							let t69: R<2>;
							let t70 = bits(&t63);
							if t70.count_ones() <= 2 {
								let t71 = words4(t68);
								let t72 = words2(x2);
								let mut t73 = [0u32; 8];
								let mut t74 = t70;
								while t74 != 0 {
									let j = t74.trailing_zeros() as usize;
									t74 &= t74 - 1;
									let t75 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j]);
									t73[j] = if t75 { u32::MAX } else { 0 };
								}
								t69 = regs2(t73);
							} else {
								t69 = i263e13c2604cb973(l, lid0, t63, t68, x2);
							}
							let t76: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t66[r])));
							let t77: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t69[r])));
							let t78 = cne_r(t76, t77);
							let mut t79 = Z2;
							let t80 = t63 & t78;
							let t81 = t63 & !t78;
							{
								t79 = bsl_r(t80, t20, t79);
							}
							{
								t79 = bsl_r(t81, t3, t79);
							}
							x7 = bsl_r(t63, t79, x7);
						}
						let t82 = t58 & !t62;
						if any(&t82) {
							let t83 = ix_on(t82, t0);
							let t84 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t83, 144);
							let t85: R<2>;
							let t86 = bits(&t82);
							if t86.count_ones() <= 2 {
								let t87 = words4(t84);
								let t88 = words2(x2);
								let mut t89 = [0u32; 8];
								let mut t90 = t86;
								while t90 != 0 {
									let j = t90.trailing_zeros() as usize;
									t90 &= t90 - 1;
									let t91 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j]);
									t89[j] = t91;
								}
								t85 = regs2(t89);
							} else {
								t85 = i64766a7a4af7cd88(l, lid0, t82, t84, x2);
							}
							let t92: R<2>;
							let t93 = bits(&t82);
							if t93.count_ones() <= 2 {
								let t94 = words2(x2);
								let mut t95 = [0u32; 8];
								let mut t96 = t93;
								while t96 != 0 {
									let j = t96.trailing_zeros() as usize;
									t96 &= t96 - 1;
									let t97 = i810d499c41928af9(l, lid0, splat(u32::MAX), t94[j], 0u32);
									t95[j] = t97;
								}
								t92 = regs2(t95);
							} else {
								t92 = ia1359a0fdae0f49b(l, lid0, t82, x2, t3);
							}
							let t98 = i71642875a6c5ea05(l, lid0, t82, x0b, x0i, t92);
							let t99: R<2>;
							let t100 = bits(&t82);
							if t100.count_ones() <= 2 {
								let t101 = words2(x2);
								let mut t102 = [0u32; 8];
								let mut t103 = t100;
								while t103 != 0 {
									let j = t103.trailing_zeros() as usize;
									t103 &= t103 - 1;
									let t104 = i810d499c41928af9(l, lid0, splat(u32::MAX), t101[j], 1u32);
									t102[j] = t104;
								}
								t99 = regs2(t102);
							} else {
								t99 = ia1359a0fdae0f49b(l, lid0, t82, x2, t20);
							}
							let t105 = i71642875a6c5ea05(l, lid0, t82, x0b, x0i, t99);
							let t106: R<2>;
							let t107 = bits(&t82);
							if t107.count_ones() <= 2 {
								let t108 = words2(t85);
								let t109 = words4(t98);
								let t110 = words4(t105);
								let mut t111 = [0u32; 8];
								let mut t112 = t107;
								while t112 != 0 {
									let j = t112.trailing_zeros() as usize;
									t112 &= t112 - 1;
									let t113 = i0cb4574049686a9f(l, lid0, splat(u32::MAX), t108[j], ((t109[8 + j] as u64) << 32 | t109[j] as u64) as i64, ((t110[8 + j] as u64) << 32 | t110[j] as u64) as i64);
									t111[j] = if t113 { u32::MAX } else { 0 };
								}
								t106 = regs2(t111);
							} else {
								t106 = i3c463b17d7d43b4e(l, lid0, t82, t85, t98, t105);
							}
							let mut t114 = Z2;
							let t115 = t82 & t106;
							let t116 = t82 & !t106;
							{
								t114 = bsl_r(t115, t20, t114);
							}
							{
								t114 = bsl_r(t116, t3, t114);
							}
							x7 = bsl_r(t82, t114, x7);
						}
					}
				}
				let t117 = ceq_r(x7, t20);
				let t118 = ne64(x4, splat64(0u64));
				let t119 = t117 & t118;
				let t120 = live & t119;
				if any(&t120) {
					let t121 = ix_on(t120, t0);
					let t122 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t121, 144);
					let t123 = ix_on(t120, t0);
					let t124 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t123, 144);
					let t125 = bits(&t120);
					if t125.count_ones() <= 2 {
						let t126 = words4(t122);
						let t127 = words2(t124);
						let t128 = words4(x4);
						let t129 = words2(x5);
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], ((t128[8 + j] as u64) << 32 | t128[j] as u64) as usize as *const u8, t129[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t131 = splat(1i32 as u32);
						i3256699002eb6545(l, lid0, t120, t122, t124, x4, x5, t131, t16, t3);
					}
				}
				res = bsl_r(live, x7, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `wv_srow`.
pub(super) unsafe fn i695492797f80b931(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = x5 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x7 = t1 & t0;
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, x3, x4, t2);
	let t4: R<2> = lo(t3);
	let t5 = x3 + cat_w(t4, Z2);
	let t6 = lda_u32(t5, live);
	x8 = ic49eb2124985899e(l, lid0, live, x1, t6, x6);
	let t7 = id903ea0259d66032(l, lid0, live, x1, x8);
	x9 = i1a46d011370c78c3(l, lid0, live, x2, t7);
	let t8 = splat(4u32);
	let t9 = t8 + x6;
	let t10 = i3440cf059c1b5924(l, lid0, live, x3, x4, t9);
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	x10 = lda_u32(t12, live);
	let t13 = splat(12u32);
	let t14 = x8 + t13;
	let t15: R<2> = lo(t14);
	let t16 = x1 + cat_w(t15, Z2);
	let t17 = lda_u32(t16, live);
	let t18 = splat(536870912u32);
	let t19 = t17 & t18;
	let t20 = cne_r(t19, t2);
	let t21 = splat(1073741824u32);
	let t22 = x10 & t21;
	let t23 = cne_r(t22, t2);
	let t24 = t20 & t23;
	let t25 = live & t24;
	if any(&t25) {
		let t26: R<2>;
		let t27 = bits(&t25);
		if t27.count_ones() <= 2 {
			let t28 = words4(x1);
			let t29 = words2(x8);
			let mut t30 = [0u32; 8];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
				t30[j] = t32;
			}
			t26 = regs2(t30);
		} else {
			t26 = icbe997ebadc373c4(l, lid0, t25, x1, x8);
		}
		let t33 = splat(1u32);
		let t34 = t26 - t33;
		let t35 = ceq_r(x7, t34);
		let t36 = splat(2147483647u32);
		let t37 = ceq_r(x10, t36);
		let t38 = t35 | t37;
		let t39 = t25 & t38;
		{
			let t40 = splat64(0i64 as u64);
			res = bsl_w(t39, t40, res);
			live = live & !t39;
		}
		let t41 = t25 & live;
		if any(&t41) {
			let t42 = splat(1073741823u32);
			let t43 = x10 & t42;
			x10 = bsl_r(t41, t43, x10);
		}
	}
	if any(&live) {
		let t44: R<2>;
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = words4(x2);
			let t47 = words2(x9);
			let mut t48 = [0u32; 8];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 3u32);
				t48[j] = t50;
			}
			t44 = regs2(t48);
		} else {
			t44 = iac98e9ce7091c25a(l, lid0, live, x2, x9, 3u32);
		}
		let t51 = i475c2383d8ba51d9(l, lid0, live, x0, x2, x9, t44, x10, x7);
		res = bsl_w(live, t51, res);
		live = live & !live;
	}
	res
}

/// `ch_pv_keyed_at`.
pub(super) unsafe fn i6956fc9d196d3558(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x6, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	x6 = i354a9262a04b9cdc(l, lid0, live, x0, t0, x2b, x2i, x3);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4 = splat(2u32);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		x7 = 0u32;
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words2(x6);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t7[j], 12u32);
				t8[j] = t10;
			}
			t5 = regs2(t8);
		} else {
			let t11 = splat64(x1 as usize as u64);
			t5 = i1d6107b802806e0e(l, lid0, live, t11, x6, 12u32);
		}
		x8 = t5;
		let mut t12 = live;
		loop {
			let t13 = splat(x7);
			let t14 = clt_r(t13, x8);
			t12 = t12 & t14;
			if !any(&t12) { break; }
			let t15: R<4>;
			let t16 = bits(&t12);
			if t16.count_ones() <= 2 {
				let t17 = words2(x6);
				let mut t18 = [0u32; 16];
				let mut t19 = t16;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ib83ac7edda8bc448(l, lid0, splat(u32::MAX), x1, t17[j], x7);
					let t21: u64 = t20 as u64;
					t18[j] = t21 as u32;
					t18[8 + j] = (t21 >> 32) as u32;
				}
				t15 = regs4(t18);
			} else {
				let t22 = splat64(x1 as usize as u64);
				let t23 = splat(x7);
				t15 = i90b7003a1c06ba65(l, lid0, t12, t22, x6, t23);
			}
			let t24: R<2>;
			let t25 = bits(&t12);
			if t25.count_ones() <= 2 {
				let t26 = words2(x4);
				let t27 = words2(x5);
				let t28 = words4(t15);
				let mut t29 = [0u32; 8];
				let mut t30 = t25;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t26[j], t27[j], ((t28[8 + j] as u64) << 32 | t28[j] as u64) as i64);
					t29[j] = t31;
				}
				t24 = regs2(t29);
			} else {
				t24 = i54bcb1da4862f156(l, lid0, t12, x1, x4, x5, t15);
			}
			let t32 = ceq_r(t24, t1);
			let t33 = t12 & t32;
			{
				let t34 = Z2;
				res = bsl_r(t33, t34, res);
				live = live & !t33;
			}
			let t35 = t12 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			t12 = t12 & live;
		}
		if any(&live) {
			let t37 = splat(1u32);
			res = bsl_r(live, t37, res);
			live = live & !live;
		}
	}
	res
}

/// `house_hash_items_inner`.
pub(super) unsafe fn i69795218cc8fc068(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i89e4729458b60a54(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i89e4729458b60a54(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `cache_sizes`.
pub(super) unsafe fn i69825a8425b8a772(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res: u32 = 0;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `hp_up_near`.
pub(super) unsafe fn i69855e6137e9a64f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, mut x2: u32) {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	't0: loop {
		if !(x2.checked_div(2u32).unwrap_or(0) > 0u32) { break; }
		x3 = 2u32.wrapping_mul(x2.checked_div(2u32).unwrap_or(0).wrapping_sub(1u32).checked_div(2u32).unwrap_or(0));
		let t1: i64 = (x0.wrapping_add((a1.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const i64).read_unaligned();
		let t2: i64 = (x0.wrapping_add((a1.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *const i64).read_unaligned();
		let t3 = i088676441a878bd2(l, lid0, live, a0, t1, t2);
		if !(t3) {
			break 't0;
		}
		ifdceafa231460336(l, lid0, live, x0, x1, x2, x3);
		x2 = x3;
	}
}

/// `enc_bits`.
#[inline]
pub(super) unsafe fn i69949aa638a9c874(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0cfeab65699c236e(l, lid0, live, x0);
	let t1 = splat(64u32);
	res = t1 - t0;
	return res;
}

/// `px_word`.
#[inline]
pub(super) unsafe fn i69957f11a11cb526(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ifecf60dd9925c101(l, lid0, live, x1);
	res = (x0.wrapping_add((t0.wrapping_add(4u32).wrapping_add(4u32.wrapping_mul(5u32.wrapping_mul(x2).wrapping_add(x3))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_few_remove`.
pub(super) unsafe fn i69fb0dbee3ba0dd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) -> R<4> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4 = t0 & t3;
		if any(&t4) {
			t2 = t2 | t4;
		}
		let t5: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t5, t6, res);
				live = live & !t5;
			}
			let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t5[r], live[r]), t2[r])));
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = bsl_w(t7, t9, res);
				live = live & !t7;
			}
		}
		let t10 = t0 & live;
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t12, res);
		live = live & !live;
	}
	res
}

/// `wv_keeps`.
pub(super) unsafe fn i6a166fea354a0ab7(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 2u32;
	if !t0 {
		t0 = x0 == 5u32;
	}
	let mut t1: bool = t0;
	if !t1 {
		t1 = x0 == 6u32;
	}
	res = t1;
	return res;
}

/// `consolidate_open_items_inner`.
pub(super) unsafe fn i6a3e40a8a25e77f7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = id299990b2b7877f5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id299990b2b7877f5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `px_hash_row`.
pub(super) unsafe fn i6a4358f724cee2bc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t1 = x2 | t0;
	let t2 = splat(2654435769u32);
	x4 = t2 ^ t1;
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t3: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((x5 & 31) as i32)))));
		let t4 = splat(1u32);
		let t5 = t3 & t4;
		let t6 = Z2;
		let t7 = cne_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<4>;
			let t10 = bits(&t8);
			if t10.count_ones() <= 2 {
				let t11 = words4(x0);
				let t12 = words2(x1);
				let mut t13 = [0u32; 16];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x5);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t9 = regs4(t13);
			} else {
				let t17 = splat(x5);
				t9 = i1c5ec8f209decd30(l, lid0, t8, x0, x1, t17);
			}
			let t18: R<2>;
			let t19 = bits(&t8);
			if t19.count_ones() <= 2 {
				let t20 = words2(x4);
				let t21 = words4(t9);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
					t22[j] = t24;
				}
				t18 = regs2(t22);
			} else {
				t18 = i025fb9e8d7c8f80d(l, lid0, t8, x4, t9);
			}
			x4 = bsl_r(t8, t18, x4);
		}
		let t25 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x4 ^ t26;
	return res;
}

/// `ic_data`.
#[inline]
pub(super) unsafe fn i6a77f5b9a2577c76(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(48u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	res = x0 + cat_w(t2, Z2);
	return res;
}

/// `delta_runs_slots`.
pub(super) unsafe fn i6a8e7296763d5c50(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x1 = 16u64;
	loop {
		if !(x1 < 2u64.wrapping_mul(x0)) { break; }
		x1 = x1.wrapping_mul(2u64);
	}
	res = x1;
	return res;
}

/// `ch_pv_waits_at`.
pub(super) unsafe fn i6aa2484b4b469bf2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<4>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut x11 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x7 = ib2ca9a300acb7bc1(l, lid0, live, x0, t0, x2b, x2i, x3);
	let t1 = splat64(x1 as usize as u64);
	let t2 = ic1ddbe7b4d42fa42(l, lid0, live, x0, t1, x2b, x2i, x7);
	let t3 = !t2;
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = splat64(x1 as usize as u64);
		x8 = i354a9262a04b9cdc(l, lid0, live, x0, t6, x2b, x2i, x7);
		x9 = 0u32;
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words2(x8);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t9[j], 12u32);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			let t13 = splat64(x1 as usize as u64);
			t7 = i1d6107b802806e0e(l, lid0, live, t13, x8, 12u32);
		}
		x10 = t7;
		let mut t14 = live;
		loop {
			let t15 = splat(x9);
			let t16 = clt_r(t15, x10);
			t14 = t14 & t16;
			if !any(&t14) { break; }
			let mut t17 = Z2;
			let t18: R<4>;
			let t19 = bits(&t14);
			if t19.count_ones() <= 2 {
				let t20 = words2(x8);
				let mut t21 = [0u32; 16];
				let mut t22 = t19;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = ib83ac7edda8bc448(l, lid0, splat(u32::MAX), x1, t20[j], x9);
					let t24: u64 = t23 as u64;
					t21[j] = t24 as u32;
					t21[8 + j] = (t24 >> 32) as u32;
				}
				t18 = regs4(t21);
			} else {
				let t25 = splat64(x1 as usize as u64);
				let t26 = splat(x9);
				t18 = i90b7003a1c06ba65(l, lid0, t14, t25, x8, t26);
			}
			x11 = t18;
			let t27: R<2>;
			let t28 = bits(&t14);
			if t28.count_ones() <= 2 {
				let t29 = words2(x5);
				let t30 = words2(x6);
				let t31 = words4(x11);
				let mut t32 = [0u32; 8];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t29[j], t30[j], ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
					t32[j] = t34;
				}
				t27 = regs2(t32);
			} else {
				t27 = i54bcb1da4862f156(l, lid0, t14, x1, x5, x6, x11);
			}
			let t35 = splat(4294967295u32);
			let t36 = cne_r(t27, t35);
			let t37 = t14 & t36;
			if any(&t37) {
				t17 = t17 | t37;
			}
			let t38: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t14[r], live[r]), t17[r])));
			if any(&t38) {
				x12 = 0u32;
				let mut t39 = t38;
				loop {
					let t40 = iota(x2i);
					let t41 = ix_on(t39, t40);
					let t42 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t41, 56);
					let t43 = splat(x12);
					let t44 = clt_r(t43, t42);
					t39 = t39 & t44;
					if !any(&t39) { break; }
					let t45 = splat(x12);
					let t46 = cne_r(t45, x3);
					let t47 = shr64(x4, (x12 as u64) as u32);
					let t48 = splat(1u32);
					let t49 = lo(t47) & t48;
					let t50 = eq64(cat_w(t49, Z2), splat64(0u64));
					let t51 = t46 & t50;
					let t52 = t39 & t51;
					let mut t53: R<2> = t51;
					if any(&t52) {
						let t54 = splat64(x1 as usize as u64);
						let t55 = splat(x12);
						let t56 = ib2ca9a300acb7bc1(l, lid0, t52, x0, t54, x2b, x2i, t55);
						let t57 = splat64(x1 as usize as u64);
						let t58 = i49fdfc9867b6cda0(l, lid0, t52, x0, t57, x2b, x2i, t56, x11);
						t53 = bsl_r(t52, t58, t53);
					}
					let t59 = t39 & t53;
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t59, t60, res);
						live = live & !t59;
					}
					let t61 = t39 & live;
					let t62 = x12;
					x12 = x12.wrapping_add(1u32);
					t39 = t39 & live;
				}
			}
			let t63 = t14 & live;
			let t64 = x9;
			x9 = x9.wrapping_add(1u32);
			t14 = t14 & live;
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t65, res);
			live = live & !live;
		}
	}
	res
}

/// `probe_of`.
pub(super) unsafe fn i6ac70ac5cfc1c630(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [[u8; 208]; 8] {
	let mut x4 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = ib9cfc5f245b6f12e(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `i128_max`.
#[inline]
pub(super) unsafe fn i6ace19d42906bf5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i7e223387545d92bf(l, lid0, live, x0, x1);
	let t1 = i20c3674eb50ee109(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `wn_probe`.
#[inline(never)]
pub(super) unsafe fn i6ae5ebe23611ebfa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i89cef43e383b7742(l, lid0, live, x0, x1);
	let t1 = splat(1u32);
	x5 = t0 - t1;
	x6 = ieb27b1742abee2d2(l, lid0, live, x0, x1);
	x7 = i0e72e7f3a50f8fbd(l, lid0, live, x0, x1);
	let t2 = ic8851979f0de5265(l, lid0, live, x2, x3b, x3i, x4);
	x8 = t2 & x5;
	x9 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = splat(x9);
		let t5 = cle_r(t4, x5);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		let t6 = x8 * x7;
		x10 = x6 + t6;
		let t7: R<2> = lo(x10);
		let t8 = x0 + cat_w(t7, Z2);
		let t9: R<2>;
		let t10 = bits(&t3);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as u64 as usize as *const u8);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			t9 = ib6e985dd9d3ad122(l, lid0, t3, t8);
		}
		x11 = t9;
		let t15 = Z2;
		let t16 = ceq_r(x11, t15);
		let t17 = t3 & t16;
		{
			let t18 = splat(4294967295u32);
			res = bsl_r(t17, t18, res);
			live = live & !t17;
		}
		let t19 = t3 & live;
		if any(&t19) {
			let t20 = ceq_r(x11, t1);
			let t21 = t19 & t20;
			if any(&t21) {
				let t22 = bits(&t21);
				if t22.count_ones() <= 2 {
					let mut t23 = t22;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						idcd9b65822c55cf7(l, lid0, splat(u32::MAX));
					}
				} else {
					idcd9b65822c55cf7(l, lid0, t21);
				}
				let t24 = splat(4u32);
				let t25 = x10 + t24;
				let t26: R<2> = lo(t25);
				let t27 = x0 + cat_w(t26, Z2);
				let t28 = lda_u32(t27, t21);
				x12 = ceq_r(t28, x2);
				x13 = 0u32;
				let mut t29 = t21;
				loop {
					let t30 = bits(&t29);
					if t30.count_ones() <= 2 {
						let mut t31 = t30;
						while t31 != 0 {
							let j = t31.trailing_zeros() as usize;
							t31 &= t31 - 1;
							let t32 = words4(x0);
							let mut x0_j: *const u8 = ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8;
							let t33 = words2(x4);
							let mut x4_j: u32 = t33[j];
							let t34 = words2(x10);
							let mut x10_j: u32 = t34[j];
							let t35 = words2(x12);
							let mut x12_j: bool = t35[j] != 0;
							let mut x13_j: u32 = x13;
							loop {
								let mut t36: bool = x13_j < x4_j;
								if t36 {
									t36 = x12_j;
								}
								if !t36 { break; }
								x12_j = (x0_j.wrapping_add((x10_j.wrapping_add(8u32).wrapping_add(8u32.wrapping_mul(x13_j)) as u64) as usize) as *const i64).read_unaligned() == ((x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(136)).wrapping_add((x13_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
								let t37 = x13_j;
								x13_j = x13_j.wrapping_add(1u32);
							}
							let mut t38 = words2(x12);
							t38[j] = if x12_j { u32::MAX } else { 0 };
							x12 = regs2(t38);
						}
						break;
					}
					let t39 = splat(x13);
					let t40 = clt_r(t39, x4);
					let t41 = t40 & x12;
					t29 = t29 & t41;
					if !any(&t29) { break; }
					let t42 = splat(8u32);
					let t43 = x10 + t42;
					let t44 = splat(8u32.wrapping_mul(x13));
					let t45 = t43 + t44;
					let t46: R<2> = lo(t45);
					let t47 = x0 + cat_w(t46, Z2);
					let t48 = lda_u64(t47, t29);
					let t49 = iota(x3i);
					let t50 = ix_on(t29, t49);
					let t51 = ld_u64(x3b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t50, 136);
					let t52 = eq64(t48, t51);
					x12 = bsl_r(t29, t52, x12);
					let t53 = t29 & live;
					let t54 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t55 = t21 & x12;
				{
					res = bsl_r(t55, x10, res);
					live = live & !t55;
				}
			}
			let t56 = t19 & live;
			if any(&t56) {
				let t57 = x8 + t1;
				x8 = t57 & x5;
			}
		}
		let t58 = t3 & live;
		let t59 = x9;
		x9 = x9.wrapping_add(1u32);
		t3 = t3 & live;
	}
	if any(&live) {
		let t60 = splat(4294967295u32);
		res = bsl_r(live, t60, res);
		live = live & !live;
	}
	res
}

/// `ukl_atomic_store`.
#[inline]
pub(super) unsafe fn i6af184a55b33fc5a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	sta_u32(x0, live, x1);
}

/// `wv_present`.
pub(super) unsafe fn i6afc06701884d507(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) -> R<2> {
	let mut x11: [R<4>; 16] = [Z4; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z2; 4];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iac98e9ce7091c25a(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = t0 - t1;
	x9 = i475c2383d8ba51d9(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = i9c8c0c548fd9c880(l, lid0, live, x2b, x2i);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t4, 144);
	let t6: R<2> = lo(t5);
	let t7 = lt64s(cat_w(t6, Z2), x9);
	let t8 = t2 & t7;
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(144)));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = regs2(t13);
		} else {
			t11 = i9c8c0c548fd9c880(l, lid0, live, x2b, x2i);
		}
		let t16 = ix_on(live, t3);
		let t17 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t16, 144);
		let t18: R<2> = lo(t17);
		let t19 = eq64(x9, cat_w(t18, Z2));
		x10 = t11 & t19;
		x12 = 0u32;
		let mut t20 = live;
		loop {
			let t21 = splat(x12);
			let t22 = clt_r(t21, x8);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = splat(x12);
			let t24 = i475c2383d8ba51d9(l, lid0, t20, x0, x1, x3, x5, x6, t23);
			let t25 = (x12 as u64).wrapping_mul(8u64) as usize / 8;
			x11[t25] = bsl_w(t20, t24, x11[t25]);
			let t26 = t20 & live;
			let t27 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = ib345c901cd3f276d(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t28 = Z2;
		let t29 = ceq_r(x13, t28);
		let t30 = live & t29;
		{
			let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t30, t31, res);
			live = live & !t30;
		}
		if any(&live) {
			let t32 = splat(2147483648u32);
			let t33 = x13 & t32;
			let t34 = cne_r(t33, t28);
			let t35 = live & t34;
			{
				let t36 = !x10;
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			if any(&live) {
				let t37 = splat(268435455u32);
				let t38 = x13 & t37;
				x14 = t38 - t1;
				let t39 = live & x7;
				let mut t40: R<2> = x7;
				if any(&t39) {
					let t41: R<2>;
					let t42 = bits(&t39);
					if t42.count_ones() <= 2 {
						let t43 = words2(x4);
						let mut t44 = [0u32; 8];
						let mut t45 = t42;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t43[j]);
							t44[j] = t46;
						}
						t41 = regs2(t44);
					} else {
						t41 = ic481cca499dfd2b5(l, lid0, t39, x2b, x2i, x4);
					}
					let t47 = cge_r(x14, t41);
					t40 = bsl_r(t39, t47, t40);
				}
				let t48 = live & t40;
				let mut t49: R<2> = t40;
				if any(&t48) {
					let t50: R<2>;
					let t51 = bits(&t48);
					if t51.count_ones() <= 2 {
						let t52 = words2(x4);
						let mut t53 = [0u32; 8];
						let mut t54 = t51;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55 = i88757a78aa575d89(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t52[j]);
							t53[j] = t55;
						}
						t50 = regs2(t53);
					} else {
						t50 = ibff6960bac777ab6(l, lid0, t48, x2b, x2i, x4);
					}
					let t56 = clt_r(x14, t50);
					t49 = bsl_r(t48, t56, t49);
				}
				let t57 = live & t49;
				let mut t58: R<2> = t49;
				if any(&t57) {
					let t59: R<2>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let mut t61 = [0u32; 8];
						let mut t62 = t60;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i7a0335b93e6afd38(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(144)));
							t61[j] = if t63 { u32::MAX } else { 0 };
						}
						t59 = regs2(t61);
					} else {
						t59 = i70938383b8ec30c3(l, lid0, t57, x2b, x2i);
					}
					let t64 = t57 & !t59;
					let mut t65: R<2> = t59;
					if any(&t64) {
						let t66: R<4>;
						let t67 = bits(&t64);
						if t67.count_ones() <= 2 {
							let t68 = words4(x0);
							let t69 = words2(x4);
							let mut t70 = [0u32; 16];
							let mut t71 = t67;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t69[j]);
								let t73: u64 = t72 as usize as u64;
								t70[j] = t73 as u32;
								t70[8 + j] = (t73 >> 32) as u32;
							}
							t66 = regs4(t70);
						} else {
							t66 = i9931b0c52996f4ab(l, lid0, t64, x0, x2b, x2i, x4);
						}
						let t74: R<2>;
						let t75 = bits(&t64);
						if t75.count_ones() <= 2 {
							let t76 = words4(t66);
							let t77 = words2(x14);
							let mut t78 = [0u32; 8];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
								t78[j] = t80 as u32;
							}
							t74 = regs2(t78);
						} else {
							t74 = i3a9a1e2bf6fa96be(l, lid0, t64, t66, x14);
						}
						let t81 = splat(0i32 as u32);
						let t82: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t74[r]), vreinterpretq_s32_u32(t81[r]))));
						t65 = bsl_r(t64, t82, t65);
					}
					t58 = bsl_r(t57, t65, t58);
				}
				res = bsl_r(live, t58, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `blob_find`.
pub(super) unsafe fn i6b099275b80062bc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4 = [0u8; 208];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i5d3e5b9508453e67(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 208); }
	x5 = i0c7a78dfb0748a75(l, lid0, live, x4.as_mut_ptr() as *const u8);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i85a42443cdd6af6a(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i85a42443cdd6af6a(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = i85a42443cdd6af6a(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = i85a42443cdd6af6a(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i0c7a78dfb0748a75(l, lid0, t27, x4.as_mut_ptr() as *const u8);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `refs_header_items_inner`.
pub(super) unsafe fn i6b6b5f9993e4db7b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i17c745d6183412e9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i17c745d6183412e9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `wv_run_bucket`.
pub(super) unsafe fn i6b72d613eee45b83(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z2; 5];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 144);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 144);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = regs2(t16);
		} else {
			t12 = ife986f66a3317ca9(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words2(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = i74cc5bcae0ac2465(l, lid0, live, x4);
		}
		let t26: R<2> = lo(t20);
		let t27 = x5 + cat_w(t26, Z2);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30 = clt_r(t29, x9);
			let t31 = ceq_r(x7, t19);
			let t32 = t30 & t31;
			t28 = t28 & t32;
			if !any(&t28) { break; }
			let t33: R<2>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = words4(x5);
				let t36 = words2(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = regs2(t37);
			} else {
				let t40 = splat(x8);
				t33 = i67c4fd54a45ab1bb(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41 = ceq_r(t33, x2);
			let t42 = t28 & t41;
			let mut t43: R<2> = t41;
			if any(&t42) {
				let t44: R<2>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = words4(x5);
					let t47 = words2(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = regs2(t48);
				} else {
					let t51 = splat(x8);
					t44 = i67c4fd54a45ab1bb(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52 = ceq_r(t44, x6);
				t43 = bsl_r(t42, t52, t43);
			}
			let t53 = t28 & t43;
			{
				let t54 = splat(x8);
				x7 = bsl_r(t53, t54, x7);
			}
			let t55 = t28 & live;
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57 = ceq_r(x7, t19);
		let t58 = live & t57;
		{
			res = bsl_r(t58, t19, res);
			live = live & !t58;
		}
		if any(&live) {
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t60 = x2 | t59;
			let t61 = splat(2654435769u32);
			x10 = t61 ^ t60;
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 144);
				let t65: R<2>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = words4(t64);
					let t68 = words2(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = regs2(t69);
				} else {
					t65 = icbe997ebadc373c4(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73 = clt_r(t72, t65);
				t62 = t62 & t73;
				if !any(&t62) { break; }
				let t74: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))));
				let t75 = splat(1u32);
				let t76 = t74 & t75;
				let t77 = cne_r(t76, t4);
				let t78 = t62 & t77;
				if any(&t78) {
					let t79: R<2>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = words2(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = splat(x11);
						t79 = ia1359a0fdae0f49b(l, lid0, t78, x1, t85);
					}
					let t86 = id4bdb85dd994984c(l, lid0, t78, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = words2(x10);
						let t90 = words4(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						t87 = i025fb9e8d7c8f80d(l, lid0, t78, x10, t86);
					}
					x10 = bsl_r(t78, t87, x10);
				}
				let t94 = t62 & live;
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x10 = x10 ^ t96;
			let t97: R<2>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = words4(x5);
				let t100 = words2(x4);
				let t101 = words2(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = regs2(t102);
			} else {
				t97 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t97, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t105: R<2>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = words4(x5);
				let t108 = words2(x4);
				let t109 = words2(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = regs2(t110);
			} else {
				t105 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<2>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = words4(x5);
				let t116 = words2(x4);
				let t117 = words2(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = regs2(t118);
			} else {
				t113 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122 = t113 - t121;
			let t123 = x10 & t122;
			let t124 = splat(4u32);
			let t125 = t124 * t123;
			let t126 = t105 + t125;
			res = bsl_r(live, t126, res);
			live = live & !live;
		}
	}
	res
}

/// `member_serves`.
pub(super) unsafe fn i6bab11052000fd37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0: i32;
	if a0 {
		t0 = ((a1.wrapping_add((648u32.wrapping_add(8u32.wrapping_mul((x1 as u32) & 15u32)) as u64) as usize) as *const u64).read_unaligned() != 0u64) as i32;
	} else {
		let t1 = i9d3d6e130e646e21(l, lid0, live, x0, x1, x2);
		t0 = t1 as i32;
	}
	res = t0 != 0;
	return res;
}

/// `stats_of`.
pub(super) unsafe fn i6bcabdf1de04efc4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 120] {
	let mut x2 = [0u8; 120];
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 120] = [0u8; 120];
	if !any(&live) { return res; }
	x3 = i20fd5c7dce12d036(l, lid0, live, x0);
	let t0 = i120d37b0b793a85f(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 80); }
	let t1 = ib9507f17ac7b4be4(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = i9d514009506246fc(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = ieae8c45a690e4b58(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = id0f7700759e2e227(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40usize));
		} else {
			let t5: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			t4 = iab27b13fd62717fc(l, lid0, live, x1, t5);
		}
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t6 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 120]).read_unaligned();
	return res;
}

/// `tr_key_col`.
pub(super) unsafe fn i6bd444bf63986925(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = x1;
	x5 = 0u32;
	't0: loop {
		if !(x5.wrapping_add(x2) < x3) { break; }
		't1: {
			if (((((x0).wrapping_shr(((8u32).wrapping_add(x5)) as u32)) & (1u32))) == (0u32)) {
				break 't1;
			}
			if ((x4) == (0u32)) {
				res = x5;
				return res;
			}
			let t2 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	if ((((x0) & (255u32))) != (0u32)) {
		if ((x4) == (0u32)) {
			res = (x0 & 255u32).wrapping_sub(1u32);
			return res;
		}
		let t4 = x4;
		x4 = x4.wrapping_sub(1u32);
	}
	res = x3.wrapping_sub(1u32);
	return res;
}

/// `chains_place_inner`.
pub(super) unsafe fn i6bef7dd01ac44273(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x13, mut x14, mut x15, mut x18] = [Z2; 4];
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
		let t11 = i75f67c85c0cc976a(l, lid0, live, arg0, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
		let t12 = ix_on(live, x13);
		x14 = ld_u32(x12 as *const u8, t12, 1);
		let t13 = splat(4u32);
		let t14 = x13 + t13;
		let t15 = ix_on(live, t14);
		x15 = ld_u32(x12 as *const u8, t15, 1);
		x16 = (x12.wrapping_add(520usize) as *const u32).read_unaligned();
		x17 = 0u32;
		let mut t16 = live;
		loop {
			let t17 = splat(x17);
			let t18 = clt_r(t17, x15);
			t16 = t16 & t18;
			if !any(&t16) { break; }
			let t19 = splat(x17);
			let t20 = x14 + t19;
			let t21 = t13 * t20;
			let t22 = splat(x16);
			let t23 = t22 + t21;
			let t24 = ix_on(t16, t23);
			let t25 = ld_u32(x12 as *const u8, t24, 1);
			let t26 = splat(x17);
			let t27 = Z2;
			x18 = iae585ef9911037ca(l, lid0, t16, t11.as_ptr(), x12, t0, t26, t25, 0u64 as u64 as usize as *const u8, t27, 0i32 != 0);
			let t28 = cne_r(x18, t27);
			let t29 = t16 & t28;
			if any(&t29) {
				let t30 = splat(12u32);
				let t31 = x13 + t30;
				let t32 = words2(t31);
				stj_u32(t29, x18, |j| (x12 as *mut u8).add(t32[j] as usize * 1));
				live = live & !t29;
			}
			let t33 = t16 & live;
			let t34 = x17;
			x17 = x17.wrapping_add(1u32);
			t16 = t16 & live;
		}
	}
}

/// `sk_vput`.
pub(super) unsafe fn i6bfa34284e90deaa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<2> = lo(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6 = words2(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		let t8 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t7, t8, x2);
	}
	let t9: R<2> = lo(x2);
	let t10: R<2> = R(core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255))));
	let t11 = splat(1u32);
	let t12 = x1 + t11;
	let t13 = x1;
	x1 = t12;
	let t14 = words2(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}


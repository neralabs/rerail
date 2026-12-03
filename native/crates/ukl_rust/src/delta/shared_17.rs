//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `packed_get`.
pub(super) unsafe fn i65892bd76409583f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x6 = Z2;
	let [mut x3, mut x4, mut x5, mut x7] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i22ce7e368ed25e52(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z2;
	let t5 = ceq_r(t3, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7: R<4>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let t9 = words4(x3);
			let t10 = words2(x1);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i60f50eb3de826f5d(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = regs4(t11);
		} else {
			t7 = i3bde4c6953c78b3b(l, lid0, t6, x3, x1);
		}
		res = bsl_w(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(x0);
			let mut t18 = [0u32; 16];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i709023ec907c37f3(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, 0u32);
				let t21: u64 = t20 as usize as u64;
				t18[j] = t21 as u32;
				t18[8 + j] = (t21 >> 32) as u32;
			}
			t15 = regs4(t18);
		} else {
			t15 = i22ce7e368ed25e52(l, lid0, live, x0, t4);
		}
		let t22: R<4>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = words4(t15);
			let t25 = words2(x1);
			let mut t26 = [0u32; 16];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i60f50eb3de826f5d(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t22 = regs4(t26);
		} else {
			t22 = i3bde4c6953c78b3b(l, lid0, live, t15, x1);
		}
		x4 = t22;
		let t30 = x3 + splat64(8u64);
		let t31: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
		let t32: R<4>;
		let t33 = bits(&live);
		if t33.count_ones() <= 2 {
			let t34 = words4(t30);
			let t35 = words2(x1);
			let mut t36 = [0u32; 16];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as u64 as usize as *const u8, t35[j]);
				let t39: u64 = t38 as u64;
				t36[j] = t39 as u32;
				t36[8 + j] = (t39 >> 32) as u32;
			}
			t32 = regs4(t36);
		} else {
			t32 = i9429ea1a8ac414d9(l, lid0, live, t30, x1);
		}
		x5 = t32;
		let t40 = x3 + splat64(0u64);
		let t41: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
		x6 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
		let t42 = ceq_r(x6, t4);
		let t43 = live & t42;
		{
			let t44 = x5 + x4;
			res = bsl_w(t43, t44, res);
			live = live & !t43;
		}
		if any(&live) {
			let t45 = x3 + splat64(72u64);
			let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
			let t47: R<4>;
			let t48 = bits(&live);
			if t48.count_ones() <= 2 {
				let t49 = words4(t45);
				let t50 = words2(x1);
				let mut t51 = [0u32; 16];
				let mut t52 = t48;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as u64 as usize as *const u8, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t47 = regs4(t51);
			} else {
				t47 = i9429ea1a8ac414d9(l, lid0, live, t45, x1);
			}
			let t55: R<2> = lo(x6);
			let t56 = shlv64(splat64(1i64 as u64), t55);
			let t57 = t56 - splat64(1i64 as u64);
			let t58 = x4 & t57;
			x7 = t47 + t58;
			let t59: R<2> = lo(x6);
			let t60 = sarv64(x4, t59);
			let t61 = x5 + t60;
			let t62: R<2> = lo(x6);
			let t63 = shlv64(t61, t62);
			let t64 = t63 | x7;
			res = bsl_w(live, t64, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_of`.
pub(super) unsafe fn i65a42414a609f36e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 80]; 8] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i09ae6b003498f218(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i2f5f39f1efc582e8(l, lid0, live, x0);
	let t2 = words4(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t5 = live & t4;
	if any(&t5) {
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0); }
		let t6 = words4(x2);
		let t7 = bits(&t5);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = words4(x2);
		let t9 = bits(&t5);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = words4(x2);
		let t11 = bits(&t5);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = words4(x2);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			t12 = i6f108149736d4ed5(l, lid0, t5, x2);
		}
		let t18 = bits(&t5);
		if t18 != 0 {
		    let j = 31 - t18.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(words2(t12)[j]);
		}
		let t19: R<2>;
		let t20 = bits(&t5);
		if t20.count_ones() <= 2 {
			let t21 = words4(x0);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i66b3d4aeaecfe11a(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			t19 = ic22eaedf5ac4dfc6(l, lid0, t5, x0, t25);
		}
		let t26 = bits(&t5);
		if t26 != 0 {
		    let j = 31 - t26.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(words2(t19)[j]);
		}
		let t27: R<2>;
		let t28 = bits(&t5);
		if t28.count_ones() <= 2 {
			let t29 = words4(x2);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
				t30[j] = t32;
			}
			t27 = regs2(t30);
		} else {
			t27 = ibac6f3f262721009(l, lid0, t5, x2);
		}
		let t33 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t34 = t33 + t27;
		let t35 = bits(&t5);
		if t35 != 0 {
		    let j = 31 - t35.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(words2(t34)[j]);
		}
		let t36 = x2 + splat64(344u64);
		let t37: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t38 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
		let t39 = bits(&t5);
		if t39 != 0 {
		    let j = 31 - t39.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(words2(t38)[j]);
		}
		let t40 = x2 + splat64(348u64);
		let t41: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t42 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
		let t43 = bits(&t5);
		if t43 != 0 {
		    let j = 31 - t43.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(words2(t42)[j]);
		}
		let t44 = x2 + splat64(344u64);
		let t45: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t46 = t44 + splat64(48u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t45[j].wrapping_add(48u64 as u64 as usize));
		let t48 = words4(t46);
		let t49 = bits(&t5);
		if t49 != 0 { let j = 31 - t49.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t48[8 + j] as u64) << 32 | t48[j] as u64) as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32); }
		let t50 = words2(t5);
		for j in 0..8 { if t50[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = live & !t5;
	}
	if any(&live) {
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0); }
		let t51 = x2 + splat64(336u64);
		let t52: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
		let t54 = x2 + t53;
		let t55 = words4(t54);
		let t56 = bits(&live);
		if t56 != 0 { let j = 31 - t56.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t55[8 + j] as u64) << 32 | t55[j] as u64) as u64 as usize as *const u8); }
		let t57 = x2 + splat64(344u64);
		let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = words4(t60);
		let t62 = bits(&live);
		if t62 != 0 { let j = 31 - t62.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t61[8 + j] as u64) << 32 | t61[j] as u64) as u64 as usize as *const u8); }
		let t63 = x2 + splat64(352u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = words4(t66);
		let t68 = bits(&live);
		if t68 != 0 { let j = 31 - t68.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t67[8 + j] as u64) << 32 | t67[j] as u64) as u64 as usize as *const u8); }
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let mut t71 = [0u32; 8];
			let mut t72 = t70;
			while t72 != 0 {
				let j = t72.trailing_zeros() as usize;
				t72 &= t72 - 1;
				let t73 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
				t71[j] = t73;
			}
			t69 = regs2(t71);
		} else {
			let t74 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
			t69 = splat(t74);
		}
		let t75 = bits(&live);
		if t75 != 0 {
		    let j = 31 - t75.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(words2(t69)[j]);
		}
		let t76 = x2 + splat64(444u64);
		let t77: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t78 = ldj_u32(|j| (t77[j] as *const u8) as *const u8);
		let t79 = bits(&live);
		if t79 != 0 {
		    let j = 31 - t79.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(words2(t78)[j]);
		}
		let mut t80 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
		if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
			let t81 = x2 + splat64(392u64);
			let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
			t80 = ne64(t83, splat64(0u64));
		}
		let mut t84 = Z4;
		let t85 = live & t80;
		let t86 = live & !t80;
		{
			let t87 = x2 + splat64(392u64);
			let t88: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
			let t90 = x2 + t89;
			t84 = bsl_w(t85, t90, t84);
		}
		{
			let t91 = splat64(0u64);
			t84 = bsl_w(t86, t91, t84);
		}
		let t92 = words4(t84);
		let t93 = bits(&live);
		if t93 != 0 { let j = 31 - t93.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8); }
		let t94: R<2>;
		let t95 = bits(&live);
		if t95.count_ones() <= 2 {
			let t96 = words4(x2);
			let mut t97 = [0u32; 8];
			let mut t98 = t95;
			while t98 != 0 {
				let j = t98.trailing_zeros() as usize;
				t98 &= t98 - 1;
				let t99 = i6660b36bab760404(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8);
				t97[j] = t99;
			}
			t94 = regs2(t97);
		} else {
			t94 = i46ef57e543a83427(l, lid0, live, x2);
		}
		let t100 = bits(&live);
		if t100 != 0 {
		    let j = 31 - t100.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(words2(t94)[j]);
		}
		let t101: u32;
		if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
			t101 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
		} else {
			t101 = 4294967295u32;
		}
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t101); }
		let t102 = x2 + splat64(432u64);
		let t103: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t104 = ldj_u32(|j| (t103[j] as *const u8) as *const u8);
		let t105 = bits(&live);
		if t105 != 0 {
		    let j = 31 - t105.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(words2(t104)[j]);
		}
		let t106 = x2 + splat64(436u64);
		let t107: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t108 = ldj_u32(|j| (t107[j] as *const u8) as *const u8);
		let t109 = bits(&live);
		if t109 != 0 {
		    let j = 31 - t109.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(words2(t108)[j]);
		}
		let t110 = x2 + splat64(432u64);
		let t111: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t112 = t110 + splat64(48u64);
		let t113: [usize; 8] = core::array::from_fn(|j| t111[j].wrapping_add(48u64 as u64 as usize));
		let t114 = words4(t112);
		let t115 = bits(&live);
		if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t114[8 + j] as u64) << 32 | t114[j] as u64) as u64 as usize as *const u8); }
		let t116 = words2(live);
		for j in 0..8 { if t116[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i65bc2b0545fc8d99(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia061ef9dd1b68524(l, lid0, live, x0, &mut (*x1), x2);
	res = ibd647075d33c4e84(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `text_next`.
pub(super) unsafe fn i65d3f2a85b7d1d24(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ia54a9013a1cc19ff(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `ic_line`.
#[inline]
pub(super) unsafe fn i65def697ce86e620(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64) -> i64 {
	let mut x2: u64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x2 = (x0 as u64).wrapping_mul((x1 as u32) as u64);
	x3 = (x0 as i64).wrapping_mul(x1.wrapping_shr(32i64 as u32));
	res = (x3 as u64).wrapping_shl(16u64 as u32).wrapping_add(x2.wrapping_shr(16u64 as u32)) as i64;
	return res;
}

/// `wave_gate_gate_items_inner`.
pub(super) unsafe fn i65e6943efa843cdc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i32aadc4e87456110(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i32aadc4e87456110(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_places_items_n`.
pub(super) unsafe fn i661e12cc7b982110(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t12 = i6c144efc17215b7f(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i77d0fa05e70b412e(l, lid0, live, t10, t13);
		let t15 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn i6626f76e0bd068db(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = i65bc2b0545fc8d99(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = i65bc2b0545fc8d99(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t3 = clt_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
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

/// `probe_cmp_at`.
#[inline]
pub(super) unsafe fn i664349f0785f7e48(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(16u64);
	let t1 = iddad7c691db1281e(l, lid0, live, x0, x1);
	res = i07964ecab8a3f0e8(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `delta_walk`.
#[inline]
pub(super) unsafe fn i665256d72dba2bc5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i10f8f4ce6b9f29da(l, lid0, live, x0.wrapping_add(1u64.wrapping_mul(4u64) as usize), x1);
	}
}

/// `layer_end`.
pub(super) unsafe fn i6660b36bab760404(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = x0.wrapping_add((x0.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x2 = (x0.wrapping_add(444usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(392usize) as *const u64).read_unaligned() == 0u64;
	}
	if t0 {
		res = i75e0822080ef6781(l, lid0, live, x1);
		return res;
	}
	let t1 = i155e2e3d3c310fd2(l, lid0, live, x1);
	let t2: u32;
	if ((x2) == (2u32)) {
		t2 = 4u32;
	} else {
		t2 = 4u32;
	}
	res = t1.wrapping_add((x0.wrapping_add((x0.wrapping_add(392usize) as *const u64).read_unaligned() as usize).wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned());
	return res;
}

/// `ord_rank`.
pub(super) unsafe fn i66a2dcf97008e82b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = splat(x1);
	let t5 = clt_r(t3, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = x3 + t2;
		t6 = bsl_r(t7, t9, t6);
	}
	{
		let t10 = splat(x1);
		t6 = bsl_r(t8, t10, t6);
	}
	x4 = t6;
	x5 = x3;
	x6 = x3;
	let mut t11 = live;
	loop {
		let t12 = clt_r(x6, x4);
		t11 = t11 & t12;
		if !any(&t11) { break; }
		let t13 = cne_r(x6, t0);
		let t14 = t11 & t13;
		let mut t15: R<2> = t13;
		if any(&t14) {
			let t16 = i4b30c8fc9936e08b(l, lid0, t14, x0, x6, x2);
			t15 = bsl_r(t14, t16, t15);
		}
		let mut t17 = Z2;
		let t18 = t11 & t15;
		let t19 = t11 & !t15;
		{
			let t20 = splat(1u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = Z2;
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = x5 + t17;
		x5 = bsl_r(t11, t22, x5);
		let t23 = t11 & live;
		let t24 = splat(1u32);
		let t25 = x6 + t24;
		let t26 = x6;
		x6 = t25;
	}
	res = x5;
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline]
pub(super) unsafe fn i66b001245f125e5d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_head_key`.
pub(super) unsafe fn i66b178cc62218df6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9b: *const u8, x9i: u32) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = icbe997ebadc373c4(l, lid0, live, t0, x8);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x11);
		let t3 = clt_r(t2, x10);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = i3e13b75a199aa3ca(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t5 = iota(x9i);
		let t6 = words2(t5);
		stj_u64(t1, t4, |j| (x9b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t6[j] as usize * 128));
		let t7 = t1 & live;
		let t8 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `delta_start`.
pub(super) unsafe fn i66b3d4aeaecfe11a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		x4 = if760e5411abc21d8(l, lid0, live, x0, x3);
		let t1 = idd17666eae9f8eed(l, lid0, live, x4);
		if !(t1) {
			let t2 = i6660b36bab760404(l, lid0, live, x4);
			res = x2.wrapping_add(t2);
			return res;
		}
		let t3 = ib982d6185cf64269(l, lid0, live, x4);
		x2 = x2.wrapping_add(t3);
		x3 = ia1d39e564367d042(l, lid0, live, x4);
	}
	res = x2;
	return res;
}

/// `killed_above`.
pub(super) unsafe fn i66fc32f778e3a2d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	let t0 = idc347772174dacfc(l, lid0, live, x0, x1, x3);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x4 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(x4);
			let t6 = clt_r(t5, x1);
			t4 = t4 & t6;
			if !any(&t4) { break; }
			let t7 = i5908cac83b4beef2(l, lid0, t4, x0.wrapping_add((x4 as u64).wrapping_mul(80u64) as usize), x0, x1, x2, x3);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			let t11 = x4;
			x4 = x4.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t12, res);
			live = live & !live;
		}
	}
	res
}

/// `xt_of`.
pub(super) unsafe fn i6710d8142efa820f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<2>, x5: *const u8) -> [[u8; 88]; 8] {
	let mut x6 = [[0u8; 88]; 8];
	let mut live = k;
	let mut res: [[u8; 88]; 8] = [[0u8; 88]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 88));
	let t3 = splat64(x1 as usize as u64);
	let t4 = words2(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 88));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words2(t1);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t6[j] as usize * 88));
	let t7 = splat64(x3 as usize as u64);
	let t8 = words2(t1);
	stj_u64(live, t7, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t8[j] as usize * 88));
	let t9 = words2(t1);
	stj_u32(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t9[j] as usize * 88));
	let t10 = words2(live);
	for j in 0..8 { if t10[j] != 0 { core::ptr::copy(x5, ((x6.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 48); } }
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *const [u8; 88]).read_unaligned(); } }
	return res;
}

/// `wv_run_bucket`.
pub(super) unsafe fn i673adfce4b21271a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z2; 5];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 88);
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
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 88);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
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
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 88);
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
					let t86 = i8c90597eed257492(l, lid0, t78, x0b, x0i, t79);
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

/// `consolidate_segments_items_n`.
pub(super) unsafe fn i677d1cb28ef7424c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_36;
	return res;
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

/// `wv_held_before`.
#[inline]
pub(super) unsafe fn i67bb5fc795bf85e6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<2>, x9: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x4 as usize as u64);
	let t1 = iac98e9ce7091c25a(l, lid0, live, t0, x9, 2u32);
	res = i88280b402c1adce0(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t1);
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

/// `wv_level`.
pub(super) unsafe fn i67ddc78d55bfa48b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3b: *const u8, x3i: u32, x4: *const u8, x5: u32) -> R<4> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let [mut x9, mut x15, mut x16] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i3235ebf0dfd9f4aa(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8 = t6 + t7;
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = i3f303124acd31a31(l, lid0, live, arg0, x1, x2, x4, t1, x3b, x3i);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t11 = live;
	let mut t12 = Z2;
	loop {
		let t13 = splat(x10);
		let t14 = clt_r(t13, x7);
		t11 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t11[r], t12[r]), t14[r])));
		if !any(&t11) { break; }
		let mut t15 = Z2;
		let t16: R<2>;
		let t17 = bits(&t11);
		if t17.count_ones() <= 2 {
			let t18 = words2(x6);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t18[j], x10);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			let t22 = splat64(x1 as usize as u64);
			let t23 = splat(x10);
			t16 = i72803df6c5acb82f(l, lid0, t11, t22, x6, t23);
		}
		x11 = t16;
		let t24: R<2>;
		let t25 = bits(&t11);
		if t25.count_ones() <= 2 {
			let t26 = words2(x11);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t26[j]);
				t27[j] = t29;
			}
			t24 = regs2(t27);
		} else {
			let t30 = splat64(x1 as usize as u64);
			t24 = i57573a10148c7564(l, lid0, t11, t30, x11);
		}
		let t31: R<2>;
		let t32 = bits(&t11);
		if t32.count_ones() <= 2 {
			let t33 = words2(t24);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i3abc32d4dd4c7f9e(l, lid0, splat(u32::MAX), t33[j]);
				t34[j] = if t36 { u32::MAX } else { 0 };
			}
			t31 = regs2(t34);
		} else {
			t31 = i9bf1d2051ef4eca5(l, lid0, t11, t24);
		}
		let t37 = t11 & t31;
		if any(&t37) {
			t12 = t12 | t37;
		}
		let t38: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t15[r])));
		if any(&t38) {
			let t39: R<2>;
			let t40 = bits(&t38);
			if t40.count_ones() <= 2 {
				let t41 = words2(x11);
				let mut t42 = [0u32; 8];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t41[j]);
					t42[j] = t44;
				}
				t39 = regs2(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				t39 = ic0feac778f5355a9(l, lid0, t38, t45, x11);
			}
			let t46 = splat(4294967295u32);
			let t47 = ceq_r(t39, t46);
			let t48 = t38 & !t47;
			let mut t49: R<2> = t47;
			if any(&t48) {
				let t50: R<2>;
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let t52 = words2(x11);
					let mut t53 = [0u32; 8];
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x1, t52[j]);
						t53[j] = t55;
					}
					t50 = regs2(t53);
				} else {
					let t56 = splat64(x1 as usize as u64);
					t50 = i64766a7a4af7cd88(l, lid0, t48, t56, x11);
				}
				let t57 = splat(255u32);
				let t58 = cne_r(t50, t57);
				t49 = bsl_r(t48, t58, t49);
			}
			let t59 = t38 & !t49;
			let mut t60: R<2> = t49;
			if any(&t59) {
				let t61: R<2>;
				let t62 = bits(&t59);
				if t62.count_ones() <= 2 {
					let t63 = words2(x11);
					let mut t64 = [0u32; 8];
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t63[j]);
						t64[j] = t66;
					}
					t61 = regs2(t64);
				} else {
					let t67 = splat64(x1 as usize as u64);
					t61 = i57573a10148c7564(l, lid0, t59, t67, x11);
				}
				let t68 = splat(7u32);
				let t69 = ceq_r(t61, t68);
				t60 = bsl_r(t59, t69, t60);
			}
			let t70 = t38 & t60;
			if any(&t70) {
				t15 = t15 | t70;
			}
			let t71: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t38[r], live[r]), t12[r]), t15[r])));
			if any(&t71) {
				let t72: R<2>;
				let t73 = bits(&t71);
				if t73.count_ones() <= 2 {
					let t74 = words2(x11);
					let mut t75 = [0u32; 8];
					let mut t76 = t73;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x1, t74[j]);
						t75[j] = t77;
					}
					t72 = regs2(t75);
				} else {
					let t78 = splat64(x1 as usize as u64);
					t72 = id903ea0259d66032(l, lid0, t71, t78, x11);
				}
				let t79: R<2>;
				let t80 = bits(&t71);
				if t80.count_ones() <= 2 {
					let t81 = words2(t72);
					let mut t82 = [0u32; 8];
					let mut t83 = t80;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x2, t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t84[0]);
					}
					t79 = regs2(t82);
				} else {
					let t85 = splat64(x2 as usize as u64);
					t79 = i1a46d011370c78c3(l, lid0, t71, t85, t72);
				}
				x12 = t79;
				let t86 = ceq_r(x12, t46);
				let t87 = t71 & !t86;
				let mut t88: R<2> = t86;
				if any(&t87) {
					let t89: R<2>;
					let t90 = bits(&t87);
					if t90.count_ones() <= 2 {
						let t91 = words2(x12);
						let mut t92 = [0u32; 8];
						let mut t93 = t90;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t91[j], 4u32);
							t92[j] = t94;
						}
						t89 = regs2(t92);
					} else {
						let t95 = splat64(x2 as usize as u64);
						t89 = iac98e9ce7091c25a(l, lid0, t87, t95, x12, 4u32);
					}
					let t96 = ceq_r(t89, t46);
					t88 = bsl_r(t87, t96, t88);
				}
				let t97 = t71 & !t88;
				let mut t98: R<2> = t88;
				if any(&t97) {
					let t99: R<2>;
					let t100 = bits(&t97);
					if t100.count_ones() <= 2 {
						let t101 = words2(x12);
						let mut t102 = [0u32; 8];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t101[j], 4u32);
							t102[j] = t104;
						}
						t99 = regs2(t102);
					} else {
						let t105 = splat64(x2 as usize as u64);
						t99 = iac98e9ce7091c25a(l, lid0, t97, t105, x12, 4u32);
					}
					let t106: R<2>;
					let t107 = bits(&t97);
					if t107.count_ones() <= 2 {
						let t108 = words2(t99);
						let mut t109 = [0u32; 8];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x2, t108[j]);
							t109[j] = if t111 { u32::MAX } else { 0 };
						}
						t106 = regs2(t109);
					} else {
						let t112 = splat64(x2 as usize as u64);
						t106 = i8012ae76150c141c(l, lid0, t97, t112, t99);
					}
					let t113 = !t106;
					t98 = bsl_r(t97, t113, t98);
				}
				let t114 = t71 & t98;
				if any(&t114) {
					t15 = t15 | t114;
				}
				let t115: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t71[r], live[r]), t12[r]), t15[r])));
				if any(&t115) {
					let t116: R<2>;
					let t117 = bits(&t115);
					if t117.count_ones() <= 2 {
						let t118 = words2(x11);
						let mut t119 = [0u32; 8];
						let mut t120 = t117;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t118[j]);
							t119[j] = t121;
						}
						t116 = regs2(t119);
					} else {
						let t122 = splat64(x1 as usize as u64);
						t116 = ic0feac778f5355a9(l, lid0, t115, t122, x11);
					}
					let t123 = splat(4u32);
					let t124 = t123 + t116;
					let t125: R<2>;
					let t126 = bits(&t115);
					if t126.count_ones() <= 2 {
						let t127 = words2(t124);
						let mut t128 = [0u32; 8];
						let mut t129 = t126;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t127[j]);
							t128[j] = t130;
						}
						t125 = regs2(t128);
					} else {
						let t131 = splat64(x4 as usize as u64);
						t125 = i3440cf059c1b5924(l, lid0, t115, t131, t1, t124);
					}
					let t132 = ix_on(t115, t125);
					x13 = ld_u32(x4 as *const u8, t132, 1);
					let t133: R<2>;
					let t134 = bits(&t115);
					if t134.count_ones() <= 2 {
						let t135 = words2(x11);
						let mut t136 = [0u32; 8];
						let mut t137 = t134;
						while t137 != 0 {
							let j = t137.trailing_zeros() as usize;
							t137 &= t137 - 1;
							let t138 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t135[j]);
							t136[j] = t138;
						}
						t133 = regs2(t136);
					} else {
						let t139 = splat64(x1 as usize as u64);
						t133 = i781c451ddbdf025e(l, lid0, t115, t139, x11);
					}
					let t140 = splat(2u32);
					let t141 = ceq_r(t133, t140);
					let mut t142 = Z2;
					let t143 = t115 & t141;
					let t144 = t115 & !t141;
					if any(&t143) {
						let t145: R<2>;
						let t146 = bits(&t143);
						if t146.count_ones() <= 2 {
							let t147 = words2(x12);
							let mut t148 = [0u32; 8];
							let mut t149 = t146;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t147[j]);
								t148[j] = t150;
							}
							t145 = regs2(t148);
						} else {
							let t151 = splat64(x2 as usize as u64);
							t145 = i4166ddd8c50cf310(l, lid0, t143, t151, x3b, x3i, x12);
						}
						t142 = bsl_r(t143, t145, t142);
					}
					{
						t142 = bsl_r(t144, t46, t142);
					}
					x14 = t142;
					let t152 = ceq_r(x14, t46);
					let t153 = splat(2147483648u32);
					let t154 = x13 & t153;
					let t155 = cne_r(t154, t2);
					let t156 = t152 & t155;
					let t157 = t115 & t156;
					let mut t158: R<2> = t156;
					if any(&t157) {
						let t159: R<2>;
						let t160 = bits(&t157);
						if t160.count_ones() <= 2 {
							let t161 = words2(x12);
							let mut t162 = [0u32; 8];
							let mut t163 = t160;
							while t163 != 0 {
								let j = t163.trailing_zeros() as usize;
								t163 &= t163 - 1;
								let t164 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t161[j]);
								t162[j] = t164;
							}
							t159 = regs2(t162);
						} else {
							let t165 = splat64(x2 as usize as u64);
							t159 = id0eede2566d32eb1(l, lid0, t157, t165, x3b, x3i, x12);
						}
						let t166 = cne_r(t159, t46);
						t158 = bsl_r(t157, t166, t158);
					}
					let t167 = t115 & t158;
					if any(&t167) {
						let t168: R<2>;
						let t169 = bits(&t167);
						if t169.count_ones() <= 2 {
							let t170 = words2(x12);
							let mut t171 = [0u32; 8];
							let mut t172 = t169;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t170[j]);
								t171[j] = t173;
							}
							t168 = regs2(t171);
						} else {
							let t174 = splat64(x2 as usize as u64);
							t168 = id0eede2566d32eb1(l, lid0, t167, t174, x3b, x3i, x12);
						}
						let t175: R<2>;
						let t176 = bits(&t167);
						if t176.count_ones() <= 2 {
							let t177 = words2(x12);
							let mut t178 = [0u32; 8];
							let mut t179 = t176;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t177[j]);
								t178[j] = t180;
							}
							t175 = regs2(t178);
						} else {
							let t181 = splat64(x2 as usize as u64);
							t175 = id0eede2566d32eb1(l, lid0, t167, t181, x3b, x3i, x12);
						}
						let t182: R<4>;
						let t183 = bits(&t167);
						if t183.count_ones() <= 2 {
							let t184 = words2(t175);
							let mut t185 = [0u32; 16];
							let mut t186 = t183;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t184[j]);
								let t188: u64 = t187 as usize as u64;
								t185[j] = t188 as u32;
								t185[8 + j] = (t188 >> 32) as u32;
							}
							t182 = regs4(t185);
						} else {
							let t189 = splat64(arg0 as usize as u64);
							t182 = i25e50bbb5e62829e(l, lid0, t167, t189, x3b, x3i, t175);
						}
						let t190: R<2>;
						let t191 = bits(&t167);
						if t191.count_ones() <= 2 {
							let t192 = words4(t182);
							let mut t193 = [0u32; 8];
							let mut t194 = t191;
							while t194 != 0 {
								let j = t194.trailing_zeros() as usize;
								t194 &= t194 - 1;
								let t195 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t192[8 + j] as u64) << 32 | t192[j] as u64) as usize as *const u8);
								t193[j] = t195;
							}
							t190 = regs2(t193);
						} else {
							t190 = i61236e0dd72aa90f(l, lid0, t167, t182);
						}
						let t196 = splat(1u32);
						let t197 = t190 - t196;
						let t198: R<4>;
						let t199 = bits(&t167);
						if t199.count_ones() <= 2 {
							let t200 = words2(t168);
							let t201 = words2(x13);
							let t202 = words2(t197);
							let mut t203 = [0u32; 16];
							let mut t204 = t199;
							while t204 != 0 {
								let j = t204.trailing_zeros() as usize;
								t204 &= t204 - 1;
								let t205 = i4a68c04089fb9f83(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t200[j], t201[j], t202[j]);
								let t206: u64 = t205 as u64;
								t203[j] = t206 as u32;
								t203[8 + j] = (t206 >> 32) as u32;
							}
							t198 = regs4(t203);
						} else {
							let t207 = splat64(arg0 as usize as u64);
							t198 = i89797665f8fe9946(l, lid0, t167, t207, x3b, x3i, t168, x13, t197);
						}
						x15 = bsl_w(t167, t198, x15);
					}
					let t208 = t115 & !t158;
					if any(&t208) {
						let t209 = cne_r(x14, t46);
						let t210 = t208 & t209;
						if any(&t210) {
							let t211: R<4>;
							let t212 = bits(&t210);
							if t212.count_ones() <= 2 {
								let t213 = words2(x14);
								let mut t214 = [0u32; 16];
								let mut t215 = t212;
								while t215 != 0 {
									let j = t215.trailing_zeros() as usize;
									t215 &= t215 - 1;
									let t216 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t213[j]);
									let t217: u64 = t216 as usize as u64;
									t214[j] = t217 as u32;
									t214[8 + j] = (t217 >> 32) as u32;
								}
								t211 = regs4(t214);
							} else {
								let t218 = splat64(arg0 as usize as u64);
								t211 = i25e50bbb5e62829e(l, lid0, t210, t218, x3b, x3i, x14);
							}
							x16 = t211;
							let t219 = addrs_w(x16, t210);
							let t220: R<2>;
							let t221 = bits(&t210);
							if t221.count_ones() <= 2 {
								let t222 = words4(x16);
								let mut t223 = [0u32; 8];
								let mut t224 = t221;
								while t224 != 0 {
									let j = t224.trailing_zeros() as usize;
									t224 &= t224 - 1;
									let t225 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t222[8 + j] as u64) << 32 | t222[j] as u64) as usize as *const u8);
									t223[j] = t225;
								}
								t220 = regs2(t223);
							} else {
								t220 = i61236e0dd72aa90f(l, lid0, t210, x16);
							}
							let t226 = splat(1u32);
							let t227 = t220 - t226;
							let t228: R<4>;
							let t229 = bits(&t210);
							if t229.count_ones() <= 2 {
								let t230 = words4(x16);
								let t231 = words2(x13);
								let t232 = words2(t227);
								let mut t233 = [0u32; 16];
								let mut t234 = t229;
								while t234 != 0 {
									let j = t234.trailing_zeros() as usize;
									t234 &= t234 - 1;
									let t235 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t230[8 + j] as u64) << 32 | t230[j] as u64) as usize as *const u8, t231[j], t232[j]);
									let t236: u64 = t235 as u64;
									t233[j] = t236 as u32;
									t233[8 + j] = (t236 >> 32) as u32;
								}
								t228 = regs4(t233);
							} else {
								t228 = i1c5ec8f209decd30(l, lid0, t210, x16, x13, t227);
							}
							x15 = bsl_w(t210, t228, x15);
						}
						let t237 = t208 & !t209;
						if any(&t237) {
							let t238: R<2>;
							let t239 = bits(&t237);
							if t239.count_ones() <= 2 {
								let t240 = words2(x11);
								let mut t241 = [0u32; 8];
								let mut t242 = t239;
								while t242 != 0 {
									let j = t242.trailing_zeros() as usize;
									t242 &= t242 - 1;
									let t243 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t240[j]);
									t241[j] = t243;
								}
								t238 = regs2(t241);
							} else {
								let t244 = splat64(x1 as usize as u64);
								t238 = i781c451ddbdf025e(l, lid0, t237, t244, x11);
							}
							let t245: R<2>;
							let t246 = bits(&t237);
							if t246.count_ones() <= 2 {
								let mut t247 = [0u32; 8];
								let mut t248 = t246;
								while t248 != 0 {
									let j = t248.trailing_zeros() as usize;
									t248 &= t248 - 1;
									let t249 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t247[j] = t249;
								}
								t245 = regs2(t247);
							} else {
								let t250 = splat64(x4 as usize as u64);
								t245 = i3440cf059c1b5924(l, lid0, t237, t250, t1, t140);
							}
							let t251 = ix_on(t237, t245);
							let t252 = ld_u32(x4 as *const u8, t251, 1);
							let t253: R<2>;
							let t254 = bits(&t237);
							if t254.count_ones() <= 2 {
								let t255 = words2(x12);
								let t256 = words2(t238);
								let t257 = words2(t252);
								let mut t258 = [0u32; 8];
								let mut t259 = t254;
								while t259 != 0 {
									let j = t259.trailing_zeros() as usize;
									t259 &= t259 - 1;
									let t260: *const u8 = ((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88));
									let t261 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), t260, t255[j], t256[j], t257[j] as i32);
									t258[j] = t261;
								}
								t253 = regs2(t258);
							} else {
								t253 = i8e04424586032415(l, lid0, t237, t10.as_ptr() as *const u8, 0u32, x12, t238, t252);
							}
							let t262: R<2>;
							let t263 = bits(&t237);
							if t263.count_ones() <= 2 {
								let t264 = words2(x12);
								let mut t265 = [0u32; 8];
								let mut t266 = t263;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t264[j], 1u32);
									t265[j] = t267;
								}
								t262 = regs2(t265);
							} else {
								let t268 = splat64(x2 as usize as u64);
								t262 = iac98e9ce7091c25a(l, lid0, t237, t268, x12, 1u32);
							}
							let t269 = splat(1u32);
							let t270 = t262 - t269;
							let t271 = splat64(arg0 as usize as u64);
							let t272 = ib22974c45b223b2c(l, lid0, t237, t271, t253, x13, t270);
							x15 = bsl_w(t237, t272, x15);
						}
					}
					let t273 = lt64s(x9, x15);
					let t274 = t115 & t273;
					{
						x9 = bsl_w(t274, x15, x9);
					}
				}
			}
		}
		let t275: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t11[r], live[r]), t12[r])));
		let t276 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `wv_adder`.
pub(super) unsafe fn i67def9cfcde437ab(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3235ebf0dfd9f4aa(l, lid0, live, x0, x1);
	let t1 = splat(24u32);
	let t2 = t0 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x3 = lda_u32(t4, live);
	x4 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(x4);
		let t7 = cle_r(t6, x3);
		t5 = t5 & t7;
		if !any(&t5) { break; }
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words4(x0);
			let t11 = words2(x1);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], x4);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			let t15 = splat(x4);
			t8 = i72803df6c5acb82f(l, lid0, t5, x0, x1, t15);
		}
		x5 = t8;
		let t16: R<2>;
		let t17 = bits(&t5);
		if t17.count_ones() <= 2 {
			let t18 = words4(x0);
			let t19 = words2(x5);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = ic0feac778f5355a9(l, lid0, t5, x0, x5);
		}
		let t23 = ceq_r(t16, x2);
		let t24 = t5 & t23;
		{
			res = bsl_r(t24, x5, res);
			live = live & !t24;
		}
		let t25 = t5 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t5 = t5 & live;
	}
	if any(&live) {
		let t27 = splat(4294967295u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `names_of`.
pub(super) unsafe fn i67fda9d9118b5184(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = id0fda6ac88ec5cb5(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i8f41fb9dc06e62e3(l, lid0, live, t1, x1);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t4 = splat(41u32);
	let t5 = ceq_r(x2, t4);
	let t6 = splat(42u32);
	let t7 = ceq_r(x2, t6);
	let t8 = t5 | t7;
	let t9: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r])));
	let t10 = iota(0u32);
	let t11 = words2(t10);
	stj_u8(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t11[j] as usize * 56));
	let t12 = ix_on(live, t10);
	let t13 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t12, 56);
	let t14 = tst_r(t13, t13);
	let t15 = live & !t14;
	let mut t16: R<2> = t14;
	if any(&t15) {
		let t17 = splat(51u32);
		let t18 = cge_r(x2, t17);
		let t19 = t15 & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21: R<2>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = words2(x1);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i1b3bbe736d8b756b(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = regs2(t24);
			} else {
				t21 = i0a00fec75c08da39(l, lid0, t19, x0, x1);
			}
			t20 = bsl_r(t19, t21, t20);
		}
		t16 = bsl_r(t15, t20, t16);
	}
	let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r])));
	let t28 = words2(t10);
	stj_u8(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 56));
	let t29 = splat64(x0 as usize as u64);
	let t30: R<2> = R(core::array::from_fn(|r| vmulq_u32(t10[r], vdupq_n_u32(56))));
	let t31: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t10[r], vdupq_n_u32(56))));
	let t32 = cat_w(lo(t30), lo(t31));
	let t33 = splat64((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
	let t34 = cat_w(lo(t33), hi(t33));
	let t35 = i26fa57b6060b8a23(l, lid0, live, t29, x1, t34);
	let t36: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r])));
	let t37 = words2(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `merge_rowsout_items_inner`.
pub(super) unsafe fn i6810a40bc47425ad(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i085e2cdc78c82cd1(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i085e2cdc78c82cd1(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_start`.
pub(super) unsafe fn i6845239a470c3bea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = ia4ac07dfdbc72a06(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `merge_passes_again_inner`.
pub(super) unsafe fn i68697950b0c84c94(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12 = t6 & live;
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
					let t15: R<2>;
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
						let t23 = i01e670ff6be8f649(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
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
								let t41 = ib95c0bf23d04638e(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ib95c0bf23d04638e(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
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

/// `wv_map_holds`.
pub(super) unsafe fn i6880b1c2490ab941(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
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
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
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
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 88);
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
			let t39 = i307cd8044ba18967(l, lid0, t35, x0, x1, x8, x9, x10, t38);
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
				let t54 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[8 + j] = (t55 >> 32) as u32;
			}
			t48 = regs4(t52);
		} else {
			t48 = ie66122626463e28e(l, lid0, live, x0, x2b, x2i, x3);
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

/// `wv_claimant`.
pub(super) unsafe fn i688bab0b0470aab9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<2> {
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
				let t15 = i4f49256f8d20c8e1(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t11 = regs2(t13);
		} else {
			t11 = i37d536e85cd75f23(l, lid0, t9, x1, x4, x6, t1, x9);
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
				let t34 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t31[j], x9);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			let t36 = splat(x9);
			t29 = i72803df6c5acb82f(l, lid0, live, t35, t28, t36);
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
				let t41 = i32d0bf47eaa29f4a(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9, x10);
				t39[j] = vgetq_lane_u32::<0>(t41[0]);
			}
			t37 = regs2(t39);
		} else {
			t37 = i7c63572b443c778e(l, lid0, live, x1, x4, x6, t1, x9, x10);
		}
		x12 = i5ad0b3a1cf1f05e0(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t1, x11, t37, x9, x10);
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


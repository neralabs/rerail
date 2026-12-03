//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `layer_of`.
pub(super) unsafe fn i35433d4f0890e285(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 80]; 8] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i81357dfff88ca4fe(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i09ef6971ca9ea52a(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t1);
	let t2 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t3 = live & t2;
	if any(&t3) {
		if any(&t3) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0); }
		let t4 = words4(x2);
		let t5 = bits(&t3);
		if t5 != 0 { let j = 31 - t5.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); }
		let t6 = words4(x2);
		let t7 = bits(&t3);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = words4(x2);
		let t9 = bits(&t3);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10: R<2>;
		let t11 = bits(&t3);
		if t11.count_ones() <= 2 {
			let t12 = words4(x2);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			t10 = i6f108149736d4ed5(l, lid0, t3, x2);
		}
		let t16 = bits(&t3);
		if t16 != 0 {
		    let j = 31 - t16.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(words2(t10)[j]);
		}
		let t17: R<2>;
		let t18 = bits(&t3);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 8];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ied72f917e0f65c5c(l, lid0, splat(u32::MAX), x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
				t19[j] = t21;
			}
			t17 = regs2(t19);
		} else {
			let t22 = ied72f917e0f65c5c(l, lid0, t3, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			t17 = splat(t22);
		}
		let t23 = bits(&t3);
		if t23 != 0 {
		    let j = 31 - t23.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(words2(t17)[j]);
		}
		let t24: R<2>;
		let t25 = bits(&t3);
		if t25.count_ones() <= 2 {
			let t26 = words4(x2);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8);
				t27[j] = t29;
			}
			t24 = regs2(t27);
		} else {
			t24 = ibac6f3f262721009(l, lid0, t3, x2);
		}
		let t30 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t31 = t30 + t24;
		let t32 = bits(&t3);
		if t32 != 0 {
		    let j = 31 - t32.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(words2(t31)[j]);
		}
		let t33 = x2 + splat64(344u64);
		let t34: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t35 = ldj_u32(|j| (t34[j] as *const u8) as *const u8);
		let t36 = bits(&t3);
		if t36 != 0 {
		    let j = 31 - t36.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(words2(t35)[j]);
		}
		let t37 = x2 + splat64(348u64);
		let t38: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
		let t40 = bits(&t3);
		if t40 != 0 {
		    let j = 31 - t40.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(words2(t39)[j]);
		}
		let t41 = x2 + splat64(344u64);
		let t42: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t43 = t41 + splat64(48u64);
		let t44: [usize; 8] = core::array::from_fn(|j| t42[j].wrapping_add(48u64 as u64 as usize));
		let t45 = words4(t43);
		let t46 = bits(&t3);
		if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t45[8 + j] as u64) << 32 | t45[j] as u64) as u64 as usize as *const u8); }
		if any(&t3) { ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8); }
		if any(&t3) { ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32); }
		let t47 = words2(t3);
		for j in 0..8 { if t47[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = live & !t3;
	}
	if any(&live) {
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0); }
		let t48 = x2 + splat64(336u64);
		let t49: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t50 = ldj_u64(|j| (t49[j] as *const u8) as *const u8);
		let t51 = x2 + t50;
		let t52 = words4(t51);
		let t53 = bits(&live);
		if t53 != 0 { let j = 31 - t53.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8); }
		let t54 = x2 + splat64(344u64);
		let t55: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t56 = ldj_u64(|j| (t55[j] as *const u8) as *const u8);
		let t57 = x2 + t56;
		let t58 = words4(t57);
		let t59 = bits(&live);
		if t59 != 0 { let j = 31 - t59.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t58[8 + j] as u64) << 32 | t58[j] as u64) as u64 as usize as *const u8); }
		let t60 = x2 + splat64(352u64);
		let t61: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t62 = ldj_u64(|j| (t61[j] as *const u8) as *const u8);
		let t63 = x2 + t62;
		let t64 = words4(t63);
		let t65 = bits(&live);
		if t65 != 0 { let j = 31 - t65.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t64[8 + j] as u64) << 32 | t64[j] as u64) as u64 as usize as *const u8); }
		let t66: R<2>;
		let t67 = bits(&live);
		if t67.count_ones() <= 2 {
			let mut t68 = [0u32; 8];
			let mut t69 = t67;
			while t69 != 0 {
				let j = t69.trailing_zeros() as usize;
				t69 &= t69 - 1;
				let t70 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
				t68[j] = t70;
			}
			t66 = regs2(t68);
		} else {
			let t71 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
			t66 = splat(t71);
		}
		let t72 = bits(&live);
		if t72 != 0 {
		    let j = 31 - t72.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(words2(t66)[j]);
		}
		let t73 = x2 + splat64(444u64);
		let t74: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
		let t76 = bits(&live);
		if t76 != 0 {
		    let j = 31 - t76.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(words2(t75)[j]);
		}
		let mut t77 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
		if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
			let t78 = x2 + splat64(392u64);
			let t79: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t80 = ldj_u64(|j| (t79[j] as *const u8) as *const u8);
			t77 = ne64(t80, splat64(0u64));
		}
		let mut t81 = Z4;
		let t82 = live & t77;
		let t83 = live & !t77;
		{
			let t84 = x2 + splat64(392u64);
			let t85: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t86 = ldj_u64(|j| (t85[j] as *const u8) as *const u8);
			let t87 = x2 + t86;
			t81 = bsl_w(t82, t87, t81);
		}
		{
			let t88 = splat64(0u64);
			t81 = bsl_w(t83, t88, t81);
		}
		let t89 = words4(t81);
		let t90 = bits(&live);
		if t90 != 0 { let j = 31 - t90.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8); }
		let t91: R<2>;
		let t92 = bits(&live);
		if t92.count_ones() <= 2 {
			let t93 = words4(x2);
			let mut t94 = [0u32; 8];
			let mut t95 = t92;
			while t95 != 0 {
				let j = t95.trailing_zeros() as usize;
				t95 &= t95 - 1;
				let t96 = ie4a30fa8b9bff03c(l, lid0, splat(u32::MAX), ((t93[8 + j] as u64) << 32 | t93[j] as u64) as usize as *const u8);
				t94[j] = t96;
			}
			t91 = regs2(t94);
		} else {
			t91 = i80d312a2d43f62e0(l, lid0, live, x2);
		}
		let t97 = bits(&live);
		if t97 != 0 {
		    let j = 31 - t97.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(words2(t91)[j]);
		}
		let t98: u32;
		if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
			t98 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
		} else {
			t98 = 4294967295u32;
		}
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t98); }
		let t99 = x2 + splat64(432u64);
		let t100: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t101 = ldj_u32(|j| (t100[j] as *const u8) as *const u8);
		let t102 = bits(&live);
		if t102 != 0 {
		    let j = 31 - t102.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(words2(t101)[j]);
		}
		let t103 = x2 + splat64(436u64);
		let t104: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t105 = ldj_u32(|j| (t104[j] as *const u8) as *const u8);
		let t106 = bits(&live);
		if t106 != 0 {
		    let j = 31 - t106.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(words2(t105)[j]);
		}
		let t107 = x2 + splat64(432u64);
		let t108: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t109 = t107 + splat64(48u64);
		let t110: [usize; 8] = core::array::from_fn(|j| t108[j].wrapping_add(48u64 as u64 as usize));
		let t111 = words4(t109);
		let t112 = bits(&live);
		if t112 != 0 { let j = 31 - t112.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t111[8 + j] as u64) << 32 | t111[j] as u64) as u64 as usize as *const u8); }
		let t113 = words2(live);
		for j in 0..8 { if t113[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `replace_rows_clear_items_inner`.
pub(super) unsafe fn i35944b7c9c03d9fe(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i3b74f24a86b543c2(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i3b74f24a86b543c2(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `st_rel`.
#[inline]
pub(super) unsafe fn i363b06b5ed58c25c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn i365c990c4cb435b6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x2)))));
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2> = lo(x5);
		let t5 = x0 + cat_w(t4, Z2);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t2 & t8;
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `fx_checked_here`.
pub(super) unsafe fn i369954a1cab35c6b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = a1 == 4u32;
	if t0 {
		t0 = a2 == 1u32;
	}
	if t0 {
		let mut t1: bool = x2 == 1u32;
		if t1 {
			t1 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == a3;
		}
		res = t1;
		return res;
	}
	if ((a1) == (4u32)) {
		res = x2 == 3u32;
		return res;
	}
	res = x2 == 0u32;
	return res;
}

/// `probe_open`.
pub(super) unsafe fn i36a811c59af911f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 10];
	let [mut x7, mut x11, mut x16, mut x18] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i3ac54fd00e500502(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), x0.wrapping_add(184usize) as *mut u8, 80); }
	(x0.wrapping_add(308usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(312usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(324usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(328usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(316usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		t1 = (x0.wrapping_add(300usize) as *const u32).read_unaligned() == 0u32;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		let t2 = iaeb9ff0a51ffc48c(l, lid0, live, x0, 0u32);
		let t3: u64;
		if ((t2) < (16u32)) {
			let t4 = iaeb9ff0a51ffc48c(l, lid0, live, x0, 0u32);
			t3 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t4)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t3 = 0u64;
		}
		x3 = t3;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(316usize) as *mut u32).write_unaligned(3u32);
		let t5 = ie86df168e04c778f(l, lid0, live, x3, x4);
		(x0.wrapping_add(344usize) as *mut u64).write_unaligned(t5);
		let t6 = i6ff592d4c0c90ba2(l, lid0, live, x0, 0u32);
		let t7 = i0564154e4e0dd4d3(l, lid0, live, t6, x4);
		(x0.wrapping_add(324usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t7) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(328usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let t8 = i05d49034a3bb906d(l, lid0, live, x0, x1);
	if !(t8) {
		(x0.wrapping_add(328usize) as *mut u32).write_unaligned((x0.wrapping_add(324usize) as *const u32).read_unaligned());
		return;
	}
	let t9 = Z2;
	x5 = t9;
	let mut t10 = live;
	loop {
		let t11 = splat((x0.wrapping_add(300usize) as *const u32).read_unaligned());
		let t12 = clt_r(x5, t11);
		let t13 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
		let t14 = clt_r(x5, t13);
		let t15 = t12 & t14;
		let t16 = t10 & t15;
		let mut t17: R<2> = t15;
		if any(&t16) {
			let t18 = ix_on(t16, x5);
			let t19 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t18, 1);
			let t20: R<2>;
			let t21 = bits(&t16);
			if t21.count_ones() <= 2 {
				let t22 = words2(x5);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), x0, t22[j]);
					t23[j] = t25;
				}
				t20 = regs2(t23);
			} else {
				let t26 = splat64(x0 as usize as u64);
				t20 = i1f7911cc5fc8b50a(l, lid0, t16, t26, x5);
			}
			let t27 = ceq_r(t19, t20);
			t17 = bsl_r(t16, t27, t17);
		}
		t10 = t10 & t17;
		if !any(&t10) { break; }
		let t28 = x5;
		x5 = x5 - t10;
	}
	x6 = 0u32;
	let mut t29 = live;
	loop {
		let mut t30 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
		if (((x6) < (2u32))) {
			let t31 = splat((x0.wrapping_add(300usize) as *const u32).read_unaligned());
			t30 = clt_r(x5, t31);
		}
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let mut t32 = Z2;
		let mut t33: bool = x6 == 1u32;
		if t33 {
			t33 = (x0.wrapping_add(300usize) as *const u32).read_unaligned() == 1u32;
		}
		let mut t34: bool = t33;
		if t34 {
			t34 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
		}
		let mut t35: bool = t34;
		if t35 {
			t35 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
		}
		if t35 {
			let t36: R<2>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), x0, 0u32);
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = iaeb9ff0a51ffc48c(l, lid0, t29, x0, 0u32);
				t36 = splat(t41);
			}
			let t42: R<4>;
			let t43 = bits(&t29);
			if t43.count_ones() <= 2 {
				let t44 = words2(t36);
				let mut t45 = [0u32; 16];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i628b15295eef7236(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t44[j]);
					let t48: u64 = t47 as usize as u64;
					t45[j] = t48 as u32;
					t45[8 + j] = (t48 >> 32) as u32;
				}
				t42 = regs4(t45);
			} else {
				let t49 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
				t42 = i36d67f34075042e9(l, lid0, t29, t49, t36);
			}
			x7 = t42;
			let t50 = addrs_w(x7, t29);
			let t51 = ne64(x7, splat64(0u64));
			let t52 = t29 & t51;
			if any(&t52) {
				let t53: R<4>;
				let t54 = bits(&t52);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), x0, 0u32);
						let t58: u64 = t57 as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = regs4(t55);
				} else {
					let t59 = i6ff592d4c0c90ba2(l, lid0, t52, x0, 0u32);
					t53 = splat64(t59 as u64);
				}
				let t60 = i581794477f5ef7a3(l, lid0, t52, x7, t53);
				let t61 = iota(0u32);
				let t62 = ix_on(t52, t61);
				let t63 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t62, 8);
				x8_0 = bsl_r(t52, t63, x8_0);
				let t64 = ix_on(t52, t61);
				let t65 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t64, 8);
				x8_4 = bsl_r(t52, t65, x8_4);
				if any(&t52) { (x0.wrapping_add(316usize) as *mut u32).write_unaligned(5u32); }
				let t66 = x7 + splat64(136u64);
				let t67: [usize; 8] = core::array::from_fn(|j| t50[j].wrapping_add(136u64 as u64 as usize));
				let t68 = t66 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
				let t69: u64 = 1i64 as u64;
				let t70 = splat(t69 as u32);
				let t71 = splat((t69 >> 32) as u32);
				let (mut t72xl, mut t72xh, mut t72yl, mut t72yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t72xl.as_mut_ptr().add(0), t68[0]); vst1q_u32(t72xh.as_mut_ptr().add(0), t68[2]); vst1q_u32(t72yl.as_mut_ptr().add(0), t70[0]); vst1q_u32(t72yh.as_mut_ptr().add(0), t71[0]);
				vst1q_u32(t72xl.as_mut_ptr().add(4), t68[1]); vst1q_u32(t72xh.as_mut_ptr().add(4), t68[3]); vst1q_u32(t72yl.as_mut_ptr().add(4), t70[1]); vst1q_u32(t72yh.as_mut_ptr().add(4), t71[1]);
				for j in 0..8 { let q = (((t72xh[j] as u64) << 32 | t72xl[j] as u64) as i64).checked_div(((t72yh[j] as u64) << 32 | t72yl[j] as u64) as i64).unwrap_or(0) as u64; t72xl[j] = q as u32; t72xh[j] = (q >> 32) as u32; }
				let t73: R<2> = R([vld1q_u32(t72xl.as_ptr().add(0)), vld1q_u32(t72xl.as_ptr().add(4))]);
				let t74: R<2> = R([vld1q_u32(t72xh.as_ptr().add(0)), vld1q_u32(t72xh.as_ptr().add(4))]);
				let t75 = cat_w(t73, t74);
				let t76: R<2> = lo(t75);
				let t77 = bits(&t52);
				if t77 != 0 {
				    let j = 31 - t77.leading_zeros() as usize;
				    (x0.wrapping_add(336usize) as *mut u32).write_unaligned(words2(t76)[j]);
				}
				let t78 = bits(&t52);
				if t78 != 0 {
				    let j = 31 - t78.leading_zeros() as usize;
				    (x0.wrapping_add(324usize) as *mut u32).write_unaligned(words2(x8_0)[j]);
				}
				let t79 = bits(&t52);
				if t79 != 0 {
				    let j = 31 - t79.leading_zeros() as usize;
				    (x0.wrapping_add(328usize) as *mut u32).write_unaligned(words2(x8_4)[j]);
				}
				live = live & !t52;
			}
		}
		let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t29[r], live[r]), t32[r])));
		if any(&t80) {
			x9 = 0u32;
			let t81: R<2>;
			let t82 = bits(&t80);
			if t82.count_ones() <= 2 {
				let mut t83 = [0u32; 8];
				let mut t84 = t82;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t0.as_ptr());
					t83[j] = t85;
				}
				t81 = regs2(t83);
			} else {
				let t86 = i8eb4362199b4fe16(l, lid0, t80, t0.as_ptr());
				t81 = splat(t86);
			}
			x10 = t81;
			let mut t87 = t80;
			loop {
				let t88 = splat(x9);
				let t89 = clt_r(t88, x10);
				t87 = t87 & t89;
				if !any(&t87) { break; }
				let mut t90 = Z2;
				let t91: R<4>;
				let t92 = bits(&t87);
				if t92.count_ones() <= 2 {
					let mut t93 = [0u32; 16];
					let mut t94 = t92;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
						let t96: u64 = t95 as usize as u64;
						t93[j] = t96 as u32;
						t93[8 + j] = (t96 >> 32) as u32;
					}
					t91 = regs4(t93);
				} else {
					let t97 = ic74a0ba20f882411(l, lid0, t87, t0.as_ptr(), x9);
					t91 = splat64(t97 as usize as u64);
				}
				x11 = t91;
				let t98 = addrs_w(x11, t87);
				let t99 = x11 + splat64(0u64);
				let t100: [usize; 8] = core::array::from_fn(|j| t98[j].wrapping_add(0u64 as u64 as usize));
				x12 = ldj_u32(|j| (t100[j] as *const u8) as *const u8);
				let t101 = x11 + splat64(4u64);
				let t102: [usize; 8] = core::array::from_fn(|j| t98[j].wrapping_add(4u64 as u64 as usize));
				x13 = ldj_u32(|j| (t102[j] as *const u8) as *const u8);
				let t103: R<2>;
				if ((x6) == (0u32)) {
					let t104 = splat(2u32);
					let t105 = ceq_r(x13, t104);
					let t106 = splat((x0.wrapping_add(300usize) as *const u32).read_unaligned());
					let t107 = cge_r(x12, t106);
					let t108 = t105 & t107;
					t103 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t108[r])));
				} else {
					let t109 = ceq_r(x13, t9);
					let t110 = splat((x0.wrapping_add(300usize) as *const u32).read_unaligned());
					let t111 = ceq_r(x12, t110);
					let t112 = t109 & t111;
					t103 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t112[r])));
				}
				x14 = tst_r(t103, t103);
				x15 = 0u32;
				let mut t113 = t87;
				loop {
					let t114: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(300usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[r])));
					t113 = t113 & t114;
					if !any(&t113) { break; }
					let t115: R<2>;
					let t116 = bits(&t113);
					if t116.count_ones() <= 2 {
						let t117 = words4(x11);
						let mut t118 = [0u32; 8];
						let mut t119 = t116;
						while t119 != 0 {
							let j = t119.trailing_zeros() as usize;
							t119 &= t119 - 1;
							let t120 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, x15);
							t118[j] = t120;
						}
						t115 = regs2(t118);
					} else {
						t115 = ie75e9e4cef5c6720(l, lid0, t113, x11, x15);
					}
					let t121: R<2>;
					let t122 = bits(&t113);
					if t122.count_ones() <= 2 {
						let mut t123 = [0u32; 8];
						let mut t124 = t122;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), x0, x15);
							t123[j] = t125;
						}
						t121 = regs2(t123);
					} else {
						let t126 = iaeb9ff0a51ffc48c(l, lid0, t113, x0, x15);
						t121 = splat(t126);
					}
					let t127 = ceq_r(t115, t121);
					x14 = bsl_r(t113, t127, x14);
					let t128 = t113 & live;
					let t129 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t130 = !x14;
				let t131 = t87 & t130;
				if any(&t131) {
					t90 = t90 | t131;
				}
				let t132: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t87[r], live[r]), t90[r])));
				if any(&t132) {
					if ((x6) == (0u32)) {
						if any(&t132) { (x0.wrapping_add(316usize) as *mut u32).write_unaligned(4u32); }
						let t133 = splat64(x0 as usize as u64);
						id28ab5bbdad88a6b(l, lid0, t132, t133, x11);
						live = live & !t132;
					}
					let t134: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t132[r], live[r]), t90[r])));
					if any(&t134) {
						x16 = splat64(2611923443488327891u64);
						x17 = 0u32;
						loop {
							if !(x17 < (x0.wrapping_add(300usize) as *const u32).read_unaligned()) { break; }
							let t135: R<4>;
							let t136 = bits(&t134);
							if t136.count_ones() <= 2 {
								let mut t137 = [0u32; 16];
								let mut t138 = t136;
								while t138 != 0 {
									let j = t138.trailing_zeros() as usize;
									t138 &= t138 - 1;
									let t139 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), x0, x17);
									let t140: u64 = t139 as u64;
									t137[j] = t140 as u32;
									t137[8 + j] = (t140 >> 32) as u32;
								}
								t135 = regs4(t137);
							} else {
								let t141 = i6ff592d4c0c90ba2(l, lid0, t134, x0, x17);
								t135 = splat64(t141 as u64);
							}
							x16 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t134)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((t0.as_ptr() as *const *const u8).read_unaligned() as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x16)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t135)))));
							let t142 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						x18 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_group(::rerail_ukl_lanes::of_mask::<8>(words2(t134)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((t0.as_ptr() as *const *const u8).read_unaligned() as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x9), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x16)))));
						if any(&t134) { (x0.wrapping_add(316usize) as *mut u32).write_unaligned(1u32); }
						if any(&t134) { (x0.wrapping_add(320usize) as *mut u32).write_unaligned(x9); }
						let t143 = shr64(x18, 32u64 as u32);
						let t144: R<2> = lo(t143);
						let t145 = bits(&t134);
						if t145 != 0 {
						    let j = 31 - t145.leading_zeros() as usize;
						    (x0.wrapping_add(324usize) as *mut u32).write_unaligned(words2(t144)[j]);
						}
						let t146: R<2> = lo(x18);
						let t147 = splat((x0.wrapping_add(324usize) as *const u32).read_unaligned());
						let t148 = t147 + t146;
						let t149 = bits(&t134);
						if t149 != 0 {
						    let j = 31 - t149.leading_zeros() as usize;
						    (x0.wrapping_add(328usize) as *mut u32).write_unaligned(words2(t148)[j]);
						}
						live = live & !t134;
					}
				}
				let t150 = t87 & live;
				let t151 = x9;
				x9 = x9.wrapping_add(1u32);
				t87 = t87 & live;
			}
		}
		let t152 = t29 & live;
		let t153 = x6;
		x6 = x6.wrapping_add(1u32);
		t29 = t29 & live;
	}
	if any(&live) {
		let t154 = ceq_r(x5, t9);
		let t155 = live & t154;
		{
			live = live & !t155;
		}
		if any(&live) {
			x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
			x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
			let mut t156 = live;
			loop {
				let t157 = clt_r(x19, x20);
				t156 = t156 & t157;
				if !any(&t156) { break; }
				let t158 = x19 + x20;
				x21 = R(core::array::from_fn(|r| vshlq_u32(t158[r], vdupq_n_s32(-1))));
				let t159 = splat64(x0 as usize as u64);
				let t160 = ie0cfbbde17523fa2(l, lid0, t156, t159, t0.as_ptr(), x21, x5);
				let t161 = splat(0i32 as u32);
				let t162: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t160[r]), vreinterpretq_s32_u32(t161[r]))));
				let t163 = t156 & t162;
				{
					let t164 = splat(1u32);
					let t165 = x21 + t164;
					x19 = bsl_r(t163, t165, x19);
				}
				let t166 = t156 & !t162;
				{
					x20 = bsl_r(t166, x21, x20);
				}
			}
			(x0.wrapping_add(316usize) as *mut u32).write_unaligned(0u32);
			let t167 = bits(&live);
			if t167 != 0 {
			    let j = 31 - t167.leading_zeros() as usize;
			    (x0.wrapping_add(332usize) as *mut u32).write_unaligned(words2(x5)[j]);
			}
			let t168 = bits(&live);
			if t168 != 0 {
			    let j = 31 - t168.leading_zeros() as usize;
			    (x0.wrapping_add(324usize) as *mut u32).write_unaligned(words2(x19)[j]);
			}
		}
	}
}

/// `packed_perm`.
pub(super) unsafe fn i36d67f34075042e9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	x2 = x0 + cat_w(t2, Z2);
	let t3 = addrs_w(x2, live);
	x3 = 0u32;
	let t4 = x0 + splat64(12u64);
	x4 = lda_u32(t4, live);
	let mut t5 = live;
	loop {
		let t6 = splat(x3);
		let t7 = clt_r(t6, x4);
		t5 = t5 & t7;
		if !any(&t5) { break; }
		let t8 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
		let t10 = t8 + splat64(0u64);
		let t11: [usize; 8] = core::array::from_fn(|j| t9[j].wrapping_add(0u64 as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		let t13 = ceq_r(t12, x1);
		let t14 = t5 & t13;
		{
			let t15 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
			let t16: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
			res = bsl_w(t14, t15, res);
			live = live & !t14;
		}
		let t17 = t5 & live;
		let t18 = x3;
		x3 = x3.wrapping_add(1u32);
		t5 = t5 & live;
	}
	if any(&live) {
		let t19 = splat64(0u64);
		res = bsl_w(live, t19, res);
		live = live & !live;
	}
	res
}

/// `merge_count_items_inner`.
pub(super) unsafe fn i36e343de96c667ba(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ia434ba051f5e1263(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ia434ba051f5e1263(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `layer_kills`.
pub(super) unsafe fn i370e0169dd71474d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i56466bfb43af4237(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			let t17 = splat64(a1 as usize as u64);
			let t18 = splat(5u32);
			t10 = i70f3ea17705bc53e(l, lid0, live, t17, x3, t18);
		}
		let t19: R<2> = lo(t10);
		x4 = t4 + t19;
		let t20: R<4>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words2(x3);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a1, t22[j], 3u32);
				let t26: u64 = t25 as u64;
				t23[j] = t26 as u32;
				t23[8 + j] = (t26 >> 32) as u32;
			}
			t20 = regs4(t23);
		} else {
			let t27 = splat64(a1 as usize as u64);
			let t28 = splat(3u32);
			t20 = i70f3ea17705bc53e(l, lid0, live, t27, x3, t28);
		}
		x5 = lo(t20);
		x6 = x4;
		x7 = x4 + x5;
		let mut t29 = live;
		loop {
			let t30 = clt_r(x6, x7);
			t29 = t29 & t30;
			if !any(&t29) { break; }
			let t31 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
			i15decf39bf45a7f9(l, lid0, t29, a2, 1u32);
			let t32: R<4>;
			let t33 = bits(&t29);
			if t33.count_ones() <= 2 {
				let t34 = words2(x8);
				let mut t35 = [0u32; 16];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a0, t34[j], 1u32);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t32 = regs4(t35);
			} else {
				let t39 = splat64(a0 as usize as u64);
				let t40 = splat(1u32);
				t32 = i70f3ea17705bc53e(l, lid0, t29, t39, x8, t40);
			}
			let t41: R<2> = lo(t32);
			let t42 = clt_r(t41, x2);
			let t43 = t29 & t42;
			{
				let t44 = splat(1u32);
				let t45 = x8 + t44;
				x6 = bsl_r(t43, t45, x6);
			}
			let t46 = t29 & !t42;
			{
				x7 = bsl_r(t46, x8, x7);
			}
		}
		let t47 = x4 + x5;
		let t48 = clt_r(x6, t47);
		let t49 = live & t48;
		let mut t50: R<2> = t48;
		if any(&t49) {
			let t51: R<4>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = words2(x6);
				let mut t54 = [0u32; 16];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a0, t53[j], 1u32);
					let t57: u64 = t56 as u64;
					t54[j] = t57 as u32;
					t54[8 + j] = (t57 >> 32) as u32;
				}
				t51 = regs4(t54);
			} else {
				let t58 = splat64(a0 as usize as u64);
				let t59 = splat(1u32);
				t51 = i70f3ea17705bc53e(l, lid0, t49, t58, x6, t59);
			}
			let t60: R<2> = lo(t51);
			let t61 = ceq_r(t60, x2);
			t50 = bsl_r(t49, t61, t50);
		}
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_end`.
pub(super) unsafe fn i372d15d4cb4f9b2f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = if3cea62ea9c9ca0d(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0 = ie1a0c9aba6c2cd5c(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x4)))));
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(*((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 2) as *mut R<2>))))));
	return res;
}

/// `sk_end_few`.
pub(super) unsafe fn i377df6f34bf295a4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & (!4096i64.wrapping_sub(1i64));
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = i19fcaa672e9c3893(l, lid0, live, x1);
	x6 = i19fcaa672e9c3893(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let mut t0: bool = x5;
		if t0 {
			t0 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() >= x3;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) < 4096i64;
		}
		x5 = t1;
		let mut t2: bool = x6;
		if t2 {
			let t3: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			t2 = i19fcaa672e9c3893(l, lid0, live, t3);
		}
		x6 = t2;
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	if x5 {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			(x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
			let t5 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		(x0.wrapping_add(24usize) as *mut i64).write_unaligned(x3);
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
		(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t6: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t6 = 1u32;
			} else {
				t6 = 0u32;
			}
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t6 as u64));
			(x0.wrapping_add(2384usize).wrapping_add((((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) as u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64)));
			let t7 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t8 = ib6c1b771b1ad202b(l, lid0, live, x0, x1, x2);
		(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
		(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
	} else {
		if x6 {
			id84be3b65dfadb76(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t9: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t10: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i3a1a25bfe640ff6e(l, lid0, live, x0, t9, t10);
				let t11 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t12 = if6c7a2819ea0f3a3(l, lid0, live, x0, x1, x2);
		} else {
			i7d8b1704d682291d(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t13: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t14: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i40b0f1eaa21b0e10(l, lid0, live, x0, t13, t14);
				let t15 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			i40b0f1eaa21b0e10(l, lid0, live, x0, x1, x2);
			i994006b7f41d1245(l, lid0, live, x0);
		}
	}
}

/// `own_live`.
pub(super) unsafe fn i37843d3536c27482(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i0428c6ca28cada51(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i474ec8bca84a22d1(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = i93a7bb696c1d1335(l, lid0, t4, x0b, x0i, x6);
			let t7 = iafd0534e1f83b5a6(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn i37de4d65f9a48ba9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = if229e26828adcf7e(l, lid0, live, x0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `atom_is`.
pub(super) unsafe fn i3832be6890aea925(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8789064763663711(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8789064763663711(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = id782e752fc29e051(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = bsl_r(t1, t2, x8);
		let t3 = Z2;
		let t4 = cne_r(t2, t3);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x8, t5);
		let t7 = t4 & t6;
		t1 = t1 & t7;
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x8);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
				let t13 = splat(255u32);
				let t14 = t12 & t13;
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = cne_r(t15, t14);
			}
			let t16 = t11 & t8;
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t17, res);
				live = live & !t8;
			}
			let t18 = t8 & live;
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = t8 & live;
		}
		t1 = t1 & live;
	}
	if any(&live) {
		let t21 = Z2;
		let t22 = ceq_r(x8, t21);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24 = t22 & t23;
		res = bsl_r(live, t24, res);
		return res;
	}
	res
}

/// `wv_xemit`.
pub(super) unsafe fn i38699e63da90d485(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i32, x4: *const u8, x5: u32, x6: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(192usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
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

/// `refs_header_items_n`.
#[inline]
pub(super) unsafe fn i38a19c9f813ca5d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_sym_text`.
pub(super) unsafe fn i39548da37fca9810(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = icfb064eb423a1332(l, lid0, live, x0, x1);
	let t3 = t1 + t2;
	res = lda_u32(t3, live);
	return res;
}

/// `stat_items`.
pub(super) unsafe fn i3985493897ff55d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i398f656691953fcf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = ie62acdb38c0bffa5(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<2> = lo(t15);
			let t20: R<2> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z2), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27: R<4>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words4(x1);
					let t30 = words4(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i9cab22b0d99566d3(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = regs4(t31);
				} else {
					t27 = ideda5aa3b0d0b4c7(l, lid0, t26, x1, x2);
				}
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t35 = t10 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = x6 - t35;
		}
	}
	let t38: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t39 = cne_r(t38, t3);
	let t40 = live & t39;
	{
		let t41: R<4>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = words4(x1);
			let t44 = words4(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i9cab22b0d99566d3(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = regs4(t45);
		} else {
			t41 = ideda5aa3b0d0b4c7(l, lid0, t40, x1, x2);
		}
		x1 = bsl_w(t40, t41, x1);
	}
	let t49 = cat_w(lo(x6), Z2);
	res = ideda5aa3b0d0b4c7(l, lid0, live, x1, t49);
	return res;
}

/// `k0_pass_keep_items_inner`.
pub(super) unsafe fn i399405083411fc9f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = iffdbba48affd9100(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = iffdbba48affd9100(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_f17_end_of`.
#[inline]
pub(super) unsafe fn i3997f77aae46a792(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id5d63fe58add8716(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat64(x0 as usize as u64);
	let t2 = splat64(x1 as usize as u64);
	let t3 = splat64(x2 as usize as u64);
	let t4 = splat(x3);
	res = idb5daa518df514c4(l, lid0, live, t1, t2, t3, t4, t0);
	return res;
}

/// `st_arity`.
#[inline]
pub(super) unsafe fn i39bde8eeb991a296(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_char`.
pub(super) unsafe fn i39de85c81bc55f60(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(55296u32);
	let t1 = clt_r(x0, t0);
	let t2 = splat(57344u32);
	let t3 = cge_r(x0, t2);
	let t4 = splat(1114111u32);
	let t5 = cle_r(x0, t4);
	let t6 = t3 & t5;
	res = t1 | t6;
	return res;
}

/// `ic_line`.
pub(super) unsafe fn i3a0e1f38775a9b72(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> R<4> {
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1: R<2> = lo(x0);
	let t2: R<2> = lo(t0);
	x2 = cat_w(t1, Z2) * cat_w(t2, Z2);
	let t3 = sar64(x1, 32i64 as u32);
	let t4: R<2> = lo(x0);
	x3 = cat_w(t4, Z2) * t3;
	let t5 = shl64(x3, 16u64 as u32);
	let t6 = shr64(x2, 16u64 as u32);
	res = t5 + t6;
	return res;
}

/// `sk_label_put`.
pub(super) unsafe fn i3a1a25bfe640ff6e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	ifcfb4ff9db94eecb(l, lid0, live, x0);
	x3 = i20db506055162fab(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		let t0 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2 as i64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(x2.wrapping_mul(x2)));
}

/// `member_kills`.
pub(super) unsafe fn i3a2a0cf1c55bc959(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = ib653ca017936d98e(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t1[r]), vreinterpretq_s32_u32(t2[r]))));
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	} else {
		let t4 = i370e0169dd71474d(l, lid0, live, x0, x2, x3);
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r])));
	}
	res = tst_r(t0, t0);
	return res;
}

/// `ch_item_live`.
#[inline]
pub(super) unsafe fn i3a357f98df726ba0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
	if t0 {
		t0 = (x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() > 0u32;
	}
	res = t0;
	return res;
}

/// `delta_r64`.
pub(super) unsafe fn i3a52d9956e9e5791(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 + splat64(63u64);
	let t1 = splat(64u32);
	let (mut t2xl, mut t2xh, mut t2yl, mut t2yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t2xl.as_mut_ptr().add(0), t0[0]); vst1q_u32(t2xh.as_mut_ptr().add(0), t0[2]); vst1q_u32(t2yl.as_mut_ptr().add(0), t1[0]); vst1q_u32(t2yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t2xl.as_mut_ptr().add(4), t0[1]); vst1q_u32(t2xh.as_mut_ptr().add(4), t0[3]); vst1q_u32(t2yl.as_mut_ptr().add(4), t1[1]); vst1q_u32(t2yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t2xh[j] as u64) << 32 | t2xl[j] as u64) as u64).checked_div(((t2yh[j] as u64) << 32 | t2yl[j] as u64) as u64).unwrap_or(0) as u64; t2xl[j] = q as u32; t2xh[j] = (q >> 32) as u32; }
	let t3: R<2> = R([vld1q_u32(t2xl.as_ptr().add(0)), vld1q_u32(t2xl.as_ptr().add(4))]);
	let t4: R<2> = R([vld1q_u32(t2xh.as_ptr().add(0)), vld1q_u32(t2xh.as_ptr().add(4))]);
	let t5 = cat_w(t3, t4);
	res = t5 * splat64(64u64);
	return res;
}

/// `layer_part`.
pub(super) unsafe fn i3a546ff9705310ad(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 80);
	x2 = ied1a1717c6a5b3c8(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 80);
	x3 = i636f2454330c45a1(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 80);
		let t10: R<4>;
		let t11 = bits(&t5);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x5);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], 0u32);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = regs4(t14);
		} else {
			let t18 = Z2;
			t10 = i70f3ea17705bc53e(l, lid0, t5, t9, x5, t18);
		}
		let t19 = lt64s(t10, x1);
		let t20 = t5 & t19;
		{
			let t21 = splat(1u32);
			let t22 = x5 + t21;
			x2 = bsl_r(t20, t22, x2);
		}
		let t23 = t5 & !t19;
		{
			x3 = bsl_r(t23, x5, x3);
		}
	}
	let t24 = clt_r(x2, x4);
	let t25 = live & t24;
	let mut t26: R<2> = t24;
	if any(&t25) {
		let t27 = ix_on(t25, t0);
		let t28 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t27, 80);
		let t29: R<4>;
		let t30 = bits(&t25);
		if t30.count_ones() <= 2 {
			let t31 = words4(t28);
			let t32 = words2(x2);
			let mut t33 = [0u32; 16];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 0u32);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[8 + j] = (t36 >> 32) as u32;
			}
			t29 = regs4(t33);
		} else {
			let t37 = Z2;
			t29 = i70f3ea17705bc53e(l, lid0, t25, t28, x2, t37);
		}
		let t38 = eq64(t29, x1);
		t26 = bsl_r(t25, t38, t26);
	}
	let mut t39 = Z2;
	let t40 = live & t26;
	let t41 = live & !t26;
	{
		t39 = bsl_r(t40, x2, t39);
	}
	{
		let t42 = splat(4294967295u32);
		t39 = bsl_r(t41, t42, t39);
	}
	res = t39;
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn i3a66735e65fecdee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = cne_r(t1, x2);
	let t3 = splat(4u32);
	let t4 = x1 + t3;
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x0 as *const u8, t5, 1);
	let t7 = splat(x3);
	let t8 = cne_r(t6, t7);
	let t9 = t2 | t8;
	let t10 = live & t9;
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		x5 = 0u32;
		let mut t12 = live;
		loop {
			let t13 = splat(if x5 < x3 { u32::MAX } else { 0 });
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14: R<2>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = words2(x1);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i94d9672ba2518313(l, lid0, splat(u32::MAX), x0, t16[j], x5);
					t17[j] = t19;
				}
				t14 = regs2(t17);
			} else {
				t14 = i28613eb775501e71(l, lid0, t12, x0, x1, x5);
			}
			let t20 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = cne_r(t14, t20);
			let t22 = t12 & t21;
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t22, t23, res);
				live = live & !t22;
			}
			let t24 = t12 & live;
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = t12 & live;
		}
		if any(&live) {
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t26, res);
			live = live & !live;
		}
	}
	res
}

/// `runs_sign`.
pub(super) unsafe fn i3a9a1e2bf6fa96be(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `wv_is_end`.
#[inline]
pub(super) unsafe fn i3abc32d4dd4c7f9e(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 8u32;
	}
	res = t0;
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i3ac54fd00e500502(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = if229e26828adcf7e(l, lid0, live, x0, x1);
	let t0 = i09ef6971ca9ea52a(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t0);
	let t1 = idd17666eae9f8eed(l, lid0, live, x2);
	if t1 {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
		let t2 = ia1d39e564367d042(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t2);
		let t3 = ied72f917e0f65c5c(l, lid0, live, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t3);
		let t4 = ib982d6185cf64269(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(t4));
		((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(344usize).wrapping_add(48usize));
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize));
	let t5 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t5);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let mut t6: bool = ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32;
	if t6 {
		t6 = (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64;
	}
	let t7: *const u8;
	if t6 {
		t7 = x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize);
	} else {
		t7 = 0u64 as u64 as usize as *const u8;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(t7);
	let t8 = ie4a30fa8b9bff03c(l, lid0, live, x2);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(t8);
	let t9: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t9 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t9 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(432usize).wrapping_add(48usize));
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `runs_index`.
pub(super) unsafe fn i3af991f764e4a7cc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i787853e1fc92bbae(l, lid0, live, x0, x1);
	::rerail_ukl_lanes::lib_ukl::ukl_fence_device(::rerail_ukl_lanes::of_mask::<8>(words2(live)));
	x4 = i225409e879c226f2(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<2> = lo(x3);
	x6 = t2 & x5;
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z2;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t3[r], t4[r]), t5[r])));
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		x8 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t3)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t10)))));
		let t11 = Z2;
		let t12 = ceq_r(x8, t11);
		let t13 = t3 & t12;
		if any(&t13) {
			let t14: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
			let t15: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
			let t16 = cat_w(t14, t15);
			let t17 = x4 + t16;
			let t18 = splat(1u32);
			let t19 = x1 + t18;
			let t20 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(words2(t13)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t17)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t19)))));
			x8 = bsl_r(t13, t20, x8);
			let t21 = ceq_r(x8, t11);
			let t22 = t13 & t21;
			if any(&t22) {
				let t23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = bsl_r(t22, t23, x7);
				t4 = t4 | t22;
			}
			let t24: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t13[r], live[r]), t4[r]), t6[r])));
			if any(&t24) {
				let t25 = splat(4294967295u32);
				let t26 = ceq_r(x8, t25);
				let t27 = t24 & t26;
				if any(&t27) {
					t6 = t6 | t27;
				}
			}
		}
		let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t6[r])));
		if any(&t28) {
			::rerail_ukl_lanes::lib_ukl::ukl_fence_device(::rerail_ukl_lanes::of_mask::<8>(words2(t28)));
			let t29 = splat(1u32);
			let t30 = x8 - t29;
			let t31: R<2>;
			let t32 = bits(&t28);
			if t32.count_ones() <= 2 {
				let t33 = words4(x0);
				let t34 = words2(t30);
				let t35 = words2(x1);
				let mut t36 = [0u32; 8];
				let mut t37 = t32;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i5eb7d00ccccb48d8(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j]);
					t36[j] = if t38 { u32::MAX } else { 0 };
				}
				t31 = regs2(t36);
			} else {
				t31 = ib31cdc434f95ab52(l, lid0, t28, x0, t30, x1);
			}
			let t39 = t28 & t31;
			if any(&t39) {
				t4 = t4 | t39;
			}
			let t40: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t28[r], live[r]), t4[r]), t6[r])));
			if any(&t40) {
				let t41 = x6 + t29;
				let t42 = t41 & x5;
				x6 = bsl_r(t40, t42, x6);
			}
		}
		let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
	}
	let t44 = x0 + splat64(608u64);
	let t45 = lda_u64(t44, live);
	let t46 = splat(4u32);
	let t47 = t46 * x1;
	let t48: R<2> = lo(t47);
	let t49 = t45 + cat_w(t48, Z2);
	let t50 = x0 + t49;
	sta_u32(t50, live, x6);
	let t51 = live & x7;
	if any(&t51) {
		x9 = 0u32;
		let t52: R<2>;
		let t53 = bits(&t51);
		if t53.count_ones() <= 2 {
			let t54 = words4(x0);
			let mut t55 = [0u32; 8];
			let mut t56 = t53;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8);
				t55[j] = t57;
			}
			t52 = regs2(t55);
		} else {
			t52 = i61236e0dd72aa90f(l, lid0, t51, x0);
		}
		x10 = t52;
		let mut t58 = t51;
		loop {
			let t59 = splat(x9);
			let t60 = clt_r(t59, x10);
			t58 = t58 & t60;
			if !any(&t58) { break; }
			let mut t61 = Z2;
			let t62 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t62, t58);
			let t63 = eq64(x11, splat64(0u64));
			let t64 = t58 & t63;
			if any(&t64) {
				t61 = t61 | t64;
			}
			let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t58[r], live[r]), t61[r])));
			if any(&t65) {
				let t66 = x0 + x11;
				let t67: R<4>;
				let t68 = bits(&t65);
				if t68.count_ones() <= 2 {
					let t69 = words4(x0);
					let t70 = words2(x1);
					let mut t71 = [0u32; 16];
					let mut t72 = t68;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t69[8 + j] as u64) << 32 | t69[j] as u64) as usize as *const u8, t70[j], x9);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[8 + j] = (t74 >> 32) as u32;
					}
					t67 = regs4(t71);
				} else {
					let t75 = splat(x9);
					t67 = i1c5ec8f209decd30(l, lid0, t65, x0, x1, t75);
				}
				let t76: R<2>;
				let t77 = bits(&t65);
				if t77.count_ones() <= 2 {
					let t78 = words4(t67);
					let t79 = words2(x5);
					let mut t80 = [0u32; 8];
					let mut t81 = t77;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t78[8 + j] as u64) << 32 | t78[j] as u64) as i64, t79[j]);
						t80[j] = t82;
					}
					t76 = regs2(t80);
				} else {
					t76 = i6d69a71eb8b38c81(l, lid0, t65, t67, x5);
				}
				let t83: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t76[r])));
				let t84: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t76[r])));
				let t85 = cat_w(t83, t84);
				let t86 = t66 + t85;
				let t87 = splat(1u32);
				let t88 = x1 + t87;
				x12 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_exchange(::rerail_ukl_lanes::of_mask::<8>(words2(t65)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t86)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t88)))));
				let t89: R<4>;
				let t90 = bits(&t65);
				if t90.count_ones() <= 2 {
					let t91 = words4(x11);
					let t92 = words2(x5);
					let mut t93 = [0u32; 16];
					let mut t94 = t90;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t91[8 + j] as u64) << 32 | t91[j] as u64, t92[j]);
						let t96: u64 = t95;
						t93[j] = t96 as u32;
						t93[8 + j] = (t96 >> 32) as u32;
					}
					t89 = regs4(t93);
				} else {
					t89 = ib9319917d47ffa77(l, lid0, t65, x11, x5);
				}
				let t97 = t46 * x1;
				let t98: R<2> = lo(t97);
				let t99 = t89 + cat_w(t98, Z2);
				let t100 = x0 + t99;
				sta_u32(t100, t65, x12);
			}
			let t101 = t58 & live;
			let t102 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t103 = splat(0i32 as u32);
	let t104: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x2[r]), vreinterpretq_s32_u32(t103[r]))));
	let t105 = live & t104;
	{
		x13 = 0u32;
		let t106: R<2>;
		let t107 = bits(&t105);
		if t107.count_ones() <= 2 {
			let t108 = words4(x0);
			let mut t109 = [0u32; 8];
			let mut t110 = t107;
			while t110 != 0 {
				let j = t110.trailing_zeros() as usize;
				t110 &= t110 - 1;
				let t111 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8);
				t109[j] = t111;
			}
			t106 = regs2(t109);
		} else {
			t106 = i61236e0dd72aa90f(l, lid0, t105, x0);
		}
		x14 = t106;
		let mut t112 = t105;
		loop {
			let t113 = splat(x13);
			let t114 = clt_r(t113, x14);
			t112 = t112 & t114;
			if !any(&t112) { break; }
			let t115: R<4>;
			let t116 = bits(&t112);
			if t116.count_ones() <= 2 {
				let t117 = words4(x0);
				let t118 = words2(x1);
				let mut t119 = [0u32; 16];
				let mut t120 = t116;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], x13);
					let t122: u64 = t121 as u64;
					t119[j] = t122 as u32;
					t119[8 + j] = (t122 >> 32) as u32;
				}
				t115 = regs4(t119);
			} else {
				let t123 = splat(x13);
				t115 = i1c5ec8f209decd30(l, lid0, t112, x0, x1, t123);
			}
			x15 = t115;
			let t124 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t125 = lda_u8(t124, t112);
			let t126 = splat(1u32);
			x16 = ceq_r(t125, t126);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t127 = Z2;
			let t128 = t112 & x16;
			let t129 = t112 & !x16;
			{
				let t130: R<2> = lo(x17);
				t127 = bsl_r(t128, t130, t127);
			}
			{
				let t131: R<2> = lo(x15);
				let t132 = splat(2147483648u32);
				let t133 = t131 ^ t132;
				t127 = bsl_r(t129, t133, t127);
			}
			x18 = t127;
			let mut t134 = Z2;
			let t135 = t112 & x16;
			let t136 = t112 & !x16;
			{
				let t137 = shr64(x17, 32u64 as u32);
				let t138: R<2> = lo(t137);
				t134 = bsl_r(t135, t138, t134);
			}
			{
				let t139 = Z2;
				t134 = bsl_r(t136, t139, t134);
			}
			x19 = t134;
			let t140 = x0 + splat64(776u64);
			x20 = t140 + splat64(16u32.wrapping_mul(x13) as u64);
			let t141 = addrs_w(x20, t112);
			let t142 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t112)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x20)))));
			let t143 = clt_r(x18, t142);
			let t144 = t112 & t143;
			{
				let t145 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_min(::rerail_ukl_lanes::of_mask::<8>(words2(t144)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x20)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x18)))));
			}
			let t146 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t147: [usize; 8] = core::array::from_fn(|j| t141[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t148 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t112)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t146)))));
			let t149 = cgt_r(x18, t148);
			let t150 = t112 & t149;
			{
				let t151 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t152: [usize; 8] = core::array::from_fn(|j| t141[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t153 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(words2(t150)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t151)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x18)))));
			}
			let t154 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t155: [usize; 8] = core::array::from_fn(|j| t141[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t156 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t112)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t154)))));
			let t157 = clt_r(x19, t156);
			let t158 = t112 & t157;
			{
				let t159 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t160: [usize; 8] = core::array::from_fn(|j| t141[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t161 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_min(::rerail_ukl_lanes::of_mask::<8>(words2(t158)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t159)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x19)))));
			}
			let t162 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t163: [usize; 8] = core::array::from_fn(|j| t141[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t164 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t112)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t162)))));
			let t165 = cgt_r(x19, t164);
			let t166 = t112 & t165;
			{
				let t167 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t168: [usize; 8] = core::array::from_fn(|j| t141[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t169 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(words2(t166)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t167)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x19)))));
			}
			let t170 = t112 & live;
			let t171 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t172 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t173: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
	let t174: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
	let t175 = cat_w(t173, t174);
	let t176 = t172 + t175;
	x21 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t176)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x2)))));
	let t177 = ceq_r(x21, t103);
	let t178 = cne_r(x2, t103);
	let t179 = t177 & t178;
	let mut t180 = Z2;
	let t181 = live & t179;
	let t182 = live & !t179;
	{
		let t183 = splat(1i32 as u32);
		t180 = bsl_r(t181, t183, t180);
	}
	{
		t180 = bsl_r(t182, t103, t180);
	}
	let t184 = cne_r(x21, t103);
	let t185 = x21 + x2;
	let t186 = ceq_r(t185, t103);
	let t187 = t184 & t186;
	let mut t188 = Z2;
	let t189 = live & t187;
	let t190 = live & !t187;
	{
		let t191 = splat(1i32 as u32);
		t188 = bsl_r(t189, t191, t188);
	}
	{
		t188 = bsl_r(t190, t103, t188);
	}
	x22 = t180 - t188;
	let t192 = cne_r(x22, t103);
	let t193 = live & t192;
	{
		let t194 = x0 + splat64(644u64);
		let t195 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t193)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t194)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x22)))));
	}
	let t196 = sx64(x2);
	x23 = x3 * t196;
	let t197 = x0 + splat64(636u64);
	let t198: R<2> = lo(x23);
	x24 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t197)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t198)))));
	let t199: R<2> = lo(x23);
	let t200 = x24 + t199;
	let t201 = clt_r(t200, x24);
	let mut t202 = Z2;
	let t203 = live & t201;
	let t204 = live & !t201;
	{
		let t205 = splat(1u32);
		t202 = bsl_r(t203, t205, t202);
	}
	{
		let t206 = Z2;
		t202 = bsl_r(t204, t206, t202);
	}
	x25 = t202;
	let t207 = x0 + splat64(640u64);
	let t208 = shr64(x23, 32u64 as u32);
	let t209: R<2> = lo(t208);
	let t210 = t209 + x25;
	let t211 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t207)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t210)))));
}


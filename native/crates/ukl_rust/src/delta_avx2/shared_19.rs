//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_count`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5139e9951dbe16c5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>, x4: &mut R<2>) -> R<1> {
	let mut x5 = [[0u8; 24]; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let mut x16: u64 = 0;
	let mut x18: u64 = 0;
	let mut x6 = Z1;
	let [mut x9, mut x10, mut x12, mut x13, mut x14, mut x15, mut x17, mut x19, mut x20] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words1(t0);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words1(t0);
	stj_u8(live, t4, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[8 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t11 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = 0u32;
		loop {
			if !(x7 < 256u32) { break; }
			let t18 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x8 = 0u32;
		loop {
			if !(x8 < 256u32) { break; }
			let t20: R<2>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 16];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t25 = i5ad7abb50c6bcaf2(l, lid0, t24);
					let t26: u64 = t25;
					t22[j] = t26 as u32;
					t22[8 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<2>>(t22);
			} else {
				t20 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			}
			let t27 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 16];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t33 = i5ad7abb50c6bcaf2(l, lid0, t32);
				let t34: u64 = t33;
				t30[j] = t34 as u32;
				t30[8 + j] = (t34 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			t28 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x9 = t28;
		let t35 = splat64(0u64);
		x10 = t35;
		let t36 = ix_on(live, t0);
		let t37 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t36, 24);
		let t38: R<1> = R([vceqzq_u32(t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		{
			let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t39[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
		if any(&live) {
			let t41 = Z1;
			let t42: R<1> = R([vceqq_u32(x6[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			if any(&t43) {
				x11 = 0u64;
				let mut t44 = t43;
				loop {
					let t45 = lt64(splat64(x11), x9);
					let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
					let mut t47: R<1> = t45;
					if any(&t46) {
						let t48 = ix_on(t46, t0);
						let t49 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t48, 24);
						let t50: R<1> = R([vtstq_u32(t49[0], t49[0])]);
						t47 = R([vbslq_u32(t46[0], t50[0], t47[0])]);
					}
					t44 = R([vandq_u32(t44[0], t47[0])]);
					if !any(&t44) { break; }
					let t51: R<2>;
					let t52 = bits(&t44);
					if t52.count_ones() <= 2 {
						let mut t53 = [0u32; 16];
						let mut t54 = t52;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t56 = i5ad7abb50c6bcaf2(l, lid0, t55);
							let t57: u64 = t56;
							t53[j] = t57 as u32;
							t53[8 + j] = (t57 >> 32) as u32;
						}
						t51 = core::mem::transmute::<[u32; 16], R<2>>(t53);
					} else {
						t51 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t58: R<2>;
					let t59 = bits(&t44);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
						let mut t61 = [0u32; 16];
						let mut t62 = t59;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t60[8 + j] as u64) << 32 | t60[j] as u64);
							let t64: u64 = t63 as u64;
							t61[j] = t64 as u32;
							t61[8 + j] = (t64 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 16], R<2>>(t61);
					} else {
						t58 = icf9216f333892545(l, lid0, t44, t51);
					}
					x12 = t58;
					let t65: R<2>;
					let t66 = bits(&t44);
					if t66.count_ones() <= 2 {
						let mut t67 = [0u32; 16];
						let mut t68 = t66;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t70 = i5ad7abb50c6bcaf2(l, lid0, t69);
							let t71: u64 = t70;
							t67[j] = t71 as u32;
							t67[8 + j] = (t71 >> 32) as u32;
						}
						t65 = core::mem::transmute::<[u32; 16], R<2>>(t67);
					} else {
						t65 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					x13 = t65;
					let t72 = eq64(x12, x3);
					let t73: R<1> = R([vandq_u32(t44[0], t72[0])]);
					{
						x10 = R(core::array::from_fn(|r| vbslq_u32(t73[0], x13[r], x10[r])));
					}
					let t74: R<1> = R([vandq_u32(t44[0], live[0])]);
					let t75 = x11;
					x11 = x11.wrapping_add(1u64);
				}
			}
			let t76: R<1> = R([vbicq_u32(live[0], t42[0])]);
			if any(&t76) {
				let t77: R<1> = R([vceqq_u32(x6[0], t7[0])]);
				let t78: R<1> = R([vandq_u32(t76[0], t77[0])]);
				if any(&t78) {
					let t79: R<2>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let mut t81 = [0u32; 16];
						let mut t82 = t80;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							let t83: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t84 = i5ad7abb50c6bcaf2(l, lid0, t83);
							let t85: u64 = t84;
							t81[j] = t85 as u32;
							t81[8 + j] = (t85 >> 32) as u32;
						}
						t79 = core::mem::transmute::<[u32; 16], R<2>>(t81);
					} else {
						t79 = i1420ba1b9add0390(l, lid0, t78, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t86: R<2>;
					let t87 = bits(&t78);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t79);
						let mut t89 = [0u32; 16];
						let mut t90 = t87;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t88[8 + j] as u64) << 32 | t88[j] as u64);
							let t92: u64 = t91 as u64;
							t89[j] = t92 as u32;
							t89[8 + j] = (t92 >> 32) as u32;
						}
						t86 = core::mem::transmute::<[u32; 16], R<2>>(t89);
					} else {
						t86 = icf9216f333892545(l, lid0, t78, t79);
					}
					x14 = t86;
					x15 = t35;
					x16 = 0u64;
					let mut t93 = t78;
					loop {
						let t94 = lt64(splat64(x16), x9);
						let t95: R<1> = R([vandq_u32(t93[0], t94[0])]);
						let mut t96: R<1> = t94;
						if any(&t95) {
							let t97 = ix_on(t95, t0);
							let t98 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t97, 24);
							let t99: R<1> = R([vtstq_u32(t98[0], t98[0])]);
							t96 = R([vbslq_u32(t95[0], t99[0], t96[0])]);
						}
						t93 = R([vandq_u32(t93[0], t96[0])]);
						if !any(&t93) { break; }
						let t100: R<2>;
						let t101 = bits(&t93);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 16];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t105 = i5ad7abb50c6bcaf2(l, lid0, t104);
								let t106: u64 = t105;
								t102[j] = t106 as u32;
								t102[8 + j] = (t106 >> 32) as u32;
							}
							t100 = core::mem::transmute::<[u32; 16], R<2>>(t102);
						} else {
							t100 = i1420ba1b9add0390(l, lid0, t93, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x15 = x15 + t100;
						let t107: R<2>;
						let t108 = bits(&t93);
						if t108.count_ones() <= 2 {
							let mut t109 = [0u32; 16];
							let mut t110 = t108;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t112 = i5ad7abb50c6bcaf2(l, lid0, t111);
								let t113: u64 = t112;
								t109[j] = t113 as u32;
								t109[8 + j] = (t113 >> 32) as u32;
							}
							t107 = core::mem::transmute::<[u32; 16], R<2>>(t109);
						} else {
							t107 = i1420ba1b9add0390(l, lid0, t93, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x17 = t107;
						let t114 = x14 + x15;
						let t115 = eq64(t114, x3);
						let t116: R<1> = R([vandq_u32(t93[0], t115[0])]);
						{
							x10 = R(core::array::from_fn(|r| vbslq_u32(t116[0], x17[r], x10[r])));
						}
						let t117: R<1> = R([vandq_u32(t93[0], live[0])]);
						let t118 = x16;
						x16 = x16.wrapping_add(1u64);
					}
				}
				let t119: R<1> = R([vbicq_u32(t76[0], t77[0])]);
				if any(&t119) {
					let t120 = splat(2u32);
					let t121: R<1> = R([vceqq_u32(x6[0], t120[0])]);
					let t122: R<1> = R([vandq_u32(t119[0], t121[0])]);
					if any(&t122) {
						x18 = 0u64;
						let mut t123 = t122;
						loop {
							let t124 = lt64(splat64(x18), x9);
							let t125: R<1> = R([vandq_u32(t123[0], t124[0])]);
							let mut t126: R<1> = t124;
							if any(&t125) {
								let t127 = ix_on(t125, t0);
								let t128 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t127, 24);
								let t129: R<1> = R([vtstq_u32(t128[0], t128[0])]);
								t126 = R([vbslq_u32(t125[0], t129[0], t126[0])]);
							}
							t123 = R([vandq_u32(t123[0], t126[0])]);
							if !any(&t123) { break; }
							let t130: R<2>;
							let t131 = bits(&t123);
							if t131.count_ones() <= 2 {
								let mut t132 = [0u32; 16];
								let mut t133 = t131;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t135 = i5ad7abb50c6bcaf2(l, lid0, t134);
									let t136: u64 = t135;
									t132[j] = t136 as u32;
									t132[8 + j] = (t136 >> 32) as u32;
								}
								t130 = core::mem::transmute::<[u32; 16], R<2>>(t132);
							} else {
								t130 = i1420ba1b9add0390(l, lid0, t123, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x19 = t130;
							let t137: R<2>;
							let t138 = bits(&t123);
							if t138.count_ones() <= 2 {
								let mut t139 = [0u32; 16];
								let mut t140 = t138;
								while t140 != 0 {
									let j = t140.trailing_zeros() as usize;
									t140 &= t140 - 1;
									let t141: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t142 = i5ad7abb50c6bcaf2(l, lid0, t141);
									let t143: u64 = t142;
									t139[j] = t143 as u32;
									t139[8 + j] = (t143 >> 32) as u32;
								}
								t137 = core::mem::transmute::<[u32; 16], R<2>>(t139);
							} else {
								t137 = i1420ba1b9add0390(l, lid0, t123, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x20 = t137;
							let t144 = eq64(x19, x3);
							let t145: R<1> = R([vandq_u32(t123[0], t144[0])]);
							{
								x10 = R(core::array::from_fn(|r| vbslq_u32(t145[0], x20[r], x10[r])));
							}
							let t146: R<1> = R([vandq_u32(t123[0], live[0])]);
							let t147 = x18;
							x18 = x18.wrapping_add(1u64);
						}
					}
					let t148: R<1> = R([vbicq_u32(t119[0], t121[0])]);
					{
						let t149 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t148[0], t149[0], res[0])]);
						live = R([vbicq_u32(live[0], t148[0])]);
					}
				}
			}
			if any(&live) {
				let t150 = ix_on(live, t0);
				let t151 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t150, 24);
				let t152: R<1> = R([vceqzq_u32(t151[0])]);
				let t153: R<1> = R([vandq_u32(live[0], t152[0])]);
				{
					let t154 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t153[0], t154[0], res[0])]);
					live = R([vbicq_u32(live[0], t153[0])]);
				}
				if any(&live) {
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x10[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
					let t155 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t155[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `replace_rows_replace_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51499d663f91626f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_held_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5149cd21d31c576f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3: R<1>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t3 = ibd061457d81b382a(l, lid0, live, x1, x2);
		}
		let t9 = i9810d73518edc94f(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t10[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		let t11 = ie47044fa25510567(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51c533c4ff92e897(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<1> {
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
						let t40 = ia538361ed7e776be(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(24)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
				} else {
					t35 = i7aa4476a2aa4c88f(l, lid0, t31, x0, t34, x1b, x1i);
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

/// `wv_head_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51e511c56bc2b1c6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9b: *const u8, x9i: u32) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = i6b371e870e33c626(l, lid0, live, t0, x8);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x11);
		let t3: R<1> = R([vcltq_u32(t2[0], x10[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = if9716b438bbc9d03(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t5 = iota(x9i);
		let t6 = words1(t5);
		stj_u64(t1, t4, |j| (x9b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t6[j] as usize * 128));
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `i128_lt`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f172e069326144(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> bool {
    let a0: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a1: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a2: u64 = (x0 as *const u64).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 < a1;
	if !t0 {
		let mut t1: bool = a0 == a1;
		if t1 {
			t1 = a2 < a3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `wv_known_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i520f3b4e29864296(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<1>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let t3 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t5 = [0u32; 8];
			let mut t6 = t2;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8, t4[j]);
				t5[j] = t7;
			}
			t1 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			t1 = i6b371e870e33c626(l, lid0, t0, x0, x1);
		}
		let t8 = splat(x3);
		let t9: R<1> = R([vcltq_u32(t8[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t9[0])]);
		if !any(&t0) { break; }
		let t10: R<1>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t12[j], x3);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = splat(x3);
			t10 = i76407ef7fb0397e1(l, lid0, t0, x1, t16);
		}
		let t17: R<1>;
		let t18 = bits(&t0);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = if t23 { u32::MAX } else { 0 };
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t17 = i8923314ba697ade8(l, lid0, t0, x0, t10);
		}
		let t24: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t25 = splat(1u32.wrapping_shl(x3 as u32));
			let t26: R<1> = R([vorrq_u32(x2[0], t25[0])]);
			x2 = R([vbslq_u32(t24[0], t26[0], x2[0])]);
		}
		let t27: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t28 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `enc_row`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5214bf92d9ec2f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(184usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(80usize).wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(a2.wrapping_add(x1).wrapping_mul(a3).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned().checked_rem(a3).unwrap_or(0);
	return res;
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524dbc1ccc23b93c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z1; 16];
	let [mut x4, mut x21, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = R([x4[0]]);
	let t0 = shr64(x4, 32u64 as u32);
	x6 = R([t0[0]]);
	x7 = x6;
	let t1 = splat(18446744072069020081u64 as u32);
	x8 = R([vmulq_u32(x7[0], t1[0])]);
	x9 = R([veorq_u32(x5[0], x8[0])]);
	x10 = R([vshlq_u32(x9[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x11 = R([veorq_u32(x9[0], x10[0])]);
	let t2 = splat(18446744071661406827u64 as u32);
	x12 = R([vmulq_u32(x11[0], t2[0])]);
	x13 = R([vshlq_u32(x12[0], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))]);
	x14 = R([veorq_u32(x12[0], x13[0])]);
	let t3 = splat(18446744072681074229u64 as u32);
	x15 = R([vmulq_u32(x14[0], t3[0])]);
	x16 = R([vshlq_u32(x15[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x17 = R([veorq_u32(x15[0], x16[0])]);
	let t4 = splat(668265263u32);
	x18 = R([vmulq_u32(x17[0], t4[0])]);
	x19 = R([vshlq_u32(x18[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	x20 = R([veorq_u32(x18[0], x19[0])]);
	x21 = cat_w(lo(x17), Z1);
	x22 = cat_w(lo(x20), Z1);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `ord_a1`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5251d5b53e91f8ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iedb8ce0982f937db(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i526ae23348b3e03e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_44;
	return res;
}

/// `consolidate_enc_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52b3d9d7cb6479f3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = iafca8c0ebc765a3d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i37e58b49f3e25ba5(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53125de833df590d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i6f740536c8e71488(l, lid0, live, t4, x1);
}

/// `wv_outputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53234ef7a6556434(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t4[0], t3[0])]);
		if any(&t5) {
			let t6 = bits(&t3);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i69f38b0511cbefe1(l, lid0, t3, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			t26 = ie87b9e27d1fb4d24(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ib4277bccd8f0705b(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = i93222400e9535727(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t39: R<1>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i5eb6b67aede8ef98(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = iec23a81d45c15c0a(l, lid0, live, arg0, x2, x13, x3, a0);
			let t49: R<2>;
			let t50 = bits(&live);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
				let mut t52 = [0u32; 16];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 16], R<2>>(t52);
			} else {
				t49 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t49;
			x16 = t32;
			let mut t56: bool = x10 == 1u32;
			if !t56 {
				t56 = x10 == 2u32;
			}
			if t56 {
				let t57: R<1>;
				let t58 = bits(&live);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t59[j]);
						t60[j] = t62;
					}
					t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
				} else {
					let t63 = splat64(x1 as usize as u64);
					t57 = iad5df55d7c5124bd(l, lid0, live, t63, x9);
				}
				x17 = t57;
				let t64: R<2>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
					let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t68 = [0u32; 16];
					let mut t69 = t65;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t71 = i39068c41bc1483cb(l, lid0, x1, t70, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t71[0]);
						t68[8 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 16], R<2>>(t68);
				} else {
					let t72 = iota(0u32);
					let t73: R<1> = R([vmulq_u32(t72[0], vdupq_n_u32(176))]);
					let t74: R<1> = R([vmulhiq_u32(t72[0], vdupq_n_u32(176))]);
					let t75 = cat_w(lo(t73), lo(t74));
					let t76 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t75;
					let t77 = cat_w(lo(t76), hi(t76));
					t64 = i9080601d306b17e9(l, lid0, live, x1, t77, x15, x7, x8, x9);
				}
				x18 = t64;
				x19 = R([x18[0]]);
				let t78 = shr64(x18, 32u64 as u32);
				x20 = R([t78[0]]);
				let t79: R<1>;
				let t80 = bits(&live);
				if t80.count_ones() <= 2 {
					let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
					let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let mut t83 = [0u32; 8];
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t86 = i593b73a74dc2020d(l, lid0, splat(u32::MAX), t85, t81[j], t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t86[0]);
					}
					t79 = core::mem::transmute::<[u32; 8], R<1>>(t83);
				} else {
					t79 = i56d3038266ff5ea4(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x20, x19);
				}
				x21 = t79;
				let mut t87 = live;
				loop {
					let t88 = splat(4294967295u32);
					let t89: R<1> = R([vcneq_u32(x21[0], t88[0])]);
					t87 = R([vandq_u32(t87[0], t89[0])]);
					if !any(&t87) { break; }
					let t90: R<1>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let t92 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t93 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let t94 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t95 = [0u32; 8];
						let mut t96 = t91;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t98 = i3bfd393de7558779(l, lid0, x1, t97, ((t92[8 + j] as u64) << 32 | t92[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t93[j], t94[j]);
							t95[j] = vgetq_lane_u32::<0>(t98[0]);
						}
						t90 = core::mem::transmute::<[u32; 8], R<1>>(t95);
					} else {
						let t99 = iota(0u32);
						let t100: R<1> = R([vmulq_u32(t99[0], vdupq_n_u32(176))]);
						let t101: R<1> = R([vmulhiq_u32(t99[0], vdupq_n_u32(176))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						t90 = i1e5408ada7199e7d(l, lid0, t87, x1, t104, x15, x7, x8, x9, x21);
					}
					let t105: R<1> = R([vandq_u32(t87[0], t90[0])]);
					{
						let t106 = ne64(x11, splat64(0u64));
						let t107: R<1> = R([vandq_u32(t106[0], t105[0])]);
						if any(&t107) {
							let t108: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t109 = bits(&t105);
							if t109.count_ones() <= 2 {
								let t110 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
								let t111 = core::mem::transmute::<R<1>, [u32; 8]>(t108);
								let t112 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
								let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
								let mut t114 = t109;
								while t114 != 0 {
									let j = t114.trailing_zeros() as usize;
									t114 &= t114 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8, t111[j], 1i32, t112[j], t113[j]);
								}
							} else {
								let t115 = splat64(x7 as usize as u64);
								let t116 = iota(x8);
								let t117 = splat(1i32 as u32);
								i69f38b0511cbefe1(l, lid0, t105, t115, t116, x11, t108, t117, x17, x21);
							}
						}
						let t118 = x16;
						x16 = R([vsubq_u32(x16[0], t105[0])]);
					}
					let t119: R<1> = R([vandq_u32(t87[0], live[0])]);
					let t120: R<1>;
					let t121 = bits(&t119);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
						let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let t124 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t125 = [0u32; 8];
						let mut t126 = t121;
						while t126 != 0 {
							let j = t126.trailing_zeros() as usize;
							t126 &= t126 - 1;
							let t127: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t128 = i163593fe71dde785(l, lid0, splat(u32::MAX), t127, t122[j], t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t128[0]);
						}
						t120 = core::mem::transmute::<[u32; 8], R<1>>(t125);
					} else {
						let t129 = iota(0u32);
						let t130: R<1> = R([vmulq_u32(t129[0], vdupq_n_u32(176))]);
						let t131: R<1> = R([vmulhiq_u32(t129[0], vdupq_n_u32(176))]);
						let t132 = cat_w(lo(t130), lo(t131));
						let t133 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t132;
						let t134 = cat_w(lo(t133), hi(t133));
						t120 = if75fca6ecef52684(l, lid0, t119, t134, x20, x19, x21);
					}
					x21 = t120;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t135: R<2>;
					let t136 = bits(&live);
					if t136.count_ones() <= 2 {
						let t137 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t138 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t139 = [0u32; 16];
						let mut t140 = t136;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t142 = i39068c41bc1483cb(l, lid0, x1, t141, ((t137[8 + j] as u64) << 32 | t137[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t138[j]);
							t139[j] = vgetq_lane_u32::<0>(t142[0]);
							t139[8 + j] = vgetq_lane_u32::<0>(t142[1]);
						}
						t135 = core::mem::transmute::<[u32; 16], R<2>>(t139);
					} else {
						let t143 = iota(0u32);
						let t144: R<1> = R([vmulq_u32(t143[0], vdupq_n_u32(176))]);
						let t145: R<1> = R([vmulhiq_u32(t143[0], vdupq_n_u32(176))]);
						let t146 = cat_w(lo(t144), lo(t145));
						let t147 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t146;
						let t148 = cat_w(lo(t147), hi(t147));
						t135 = i9080601d306b17e9(l, lid0, live, x1, t148, x15, x7, x8, x9);
					}
					x23 = t135;
					x24 = R([x23[0]]);
					let t149 = shr64(x23, 32u64 as u32);
					x25 = R([t149[0]]);
					let t150: R<1>;
					let t151 = bits(&live);
					if t151.count_ones() <= 2 {
						let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let mut t154 = [0u32; 8];
						let mut t155 = t151;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t157 = i593b73a74dc2020d(l, lid0, splat(u32::MAX), t156, t152[j], t153[j]);
							t154[j] = vgetq_lane_u32::<0>(t157[0]);
						}
						t150 = core::mem::transmute::<[u32; 8], R<1>>(t154);
					} else {
						t150 = i56d3038266ff5ea4(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x25, x24);
					}
					x26 = t150;
					let mut t158 = live;
					let mut t159 = Z1;
					loop {
						let t160 = splat(4294967295u32);
						let t161: R<1> = R([vcneq_u32(x26[0], t160[0])]);
						t158 = R([vandq_u32(vbicq_u32(t158[0], t159[0]), t161[0])]);
						if !any(&t158) { break; }
						let t162: R<1>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let t164 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
							let t165 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
							let t166 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
							let mut t167 = [0u32; 8];
							let mut t168 = t163;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t170 = i3bfd393de7558779(l, lid0, x1, t169, ((t164[8 + j] as u64) << 32 | t164[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t165[j], t166[j]);
								t167[j] = vgetq_lane_u32::<0>(t170[0]);
							}
							t162 = core::mem::transmute::<[u32; 8], R<1>>(t167);
						} else {
							let t171 = iota(0u32);
							let t172: R<1> = R([vmulq_u32(t171[0], vdupq_n_u32(176))]);
							let t173: R<1> = R([vmulhiq_u32(t171[0], vdupq_n_u32(176))]);
							let t174 = cat_w(lo(t172), lo(t173));
							let t175 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t174;
							let t176 = cat_w(lo(t175), hi(t175));
							t162 = i1e5408ada7199e7d(l, lid0, t158, x1, t176, x15, x7, x8, x9, x26);
						}
						let t177: R<1> = R([vandq_u32(t158[0], t162[0])]);
						if any(&t177) {
							let t178 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t177[0], t178[0], x22[0])]);
							t159 = R([vorrq_u32(t159[0], t177[0])]);
						}
						let t179: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t159[0])]);
						let t180: R<1>;
						let t181 = bits(&t179);
						if t181.count_ones() <= 2 {
							let t182 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
							let t183 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
							let t184 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
							let mut t185 = [0u32; 8];
							let mut t186 = t181;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t188 = i163593fe71dde785(l, lid0, splat(u32::MAX), t187, t182[j], t183[j], t184[j]);
								t185[j] = vgetq_lane_u32::<0>(t188[0]);
							}
							t180 = core::mem::transmute::<[u32; 8], R<1>>(t185);
						} else {
							let t189 = iota(0u32);
							let t190: R<1> = R([vmulq_u32(t189[0], vdupq_n_u32(176))]);
							let t191: R<1> = R([vmulhiq_u32(t189[0], vdupq_n_u32(176))]);
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							t180 = if75fca6ecef52684(l, lid0, t179, t194, x25, x24, x26);
						}
						x26 = t180;
					}
					let t195: R<1>;
					let t196 = bits(&live);
					if t196.count_ones() <= 2 {
						let t197 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t198 = [0u32; 8];
						let mut t199 = t196;
						while t199 != 0 {
							let j = t199.trailing_zeros() as usize;
							t199 &= t199 - 1;
							let t200 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t197[j]);
							t198[j] = if t200 { u32::MAX } else { 0 };
						}
						t195 = core::mem::transmute::<[u32; 8], R<1>>(t198);
					} else {
						let t201 = splat64(x1 as usize as u64);
						t195 = i9b718872bf565273(l, lid0, live, t201, x9);
					}
					let t202: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t203: R<1> = R([vshrq_n_u32::<31>(t195[0])]);
					let t204: R<1> = R([vcneq_u32(t202[0], t203[0])]);
					let mut t205 = Z1;
					let t206: R<1> = R([vandq_u32(live[0], t204[0])]);
					let t207: R<1> = R([vbicq_u32(live[0], t204[0])]);
					{
						let t208 = splat(1u32);
						t205 = R([vbslq_u32(t206[0], t208[0], t205[0])]);
					}
					{
						t205 = R([vbslq_u32(t207[0], t32[0], t205[0])]);
					}
					x16 = t205;
				} else {
					let t209: R<1>;
					let t210 = bits(&live);
					if t210.count_ones() <= 2 {
						let t211 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t212 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t213 = [0u32; 8];
						let mut t214 = t210;
						while t214 != 0 {
							let j = t214.trailing_zeros() as usize;
							t214 &= t214 - 1;
							let t215: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t216 = i664ae0480f43a1ec(l, lid0, x1, t215, ((t211[8 + j] as u64) << 32 | t211[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t212[j]);
							t213[j] = vgetq_lane_u32::<0>(t216[0]);
						}
						t209 = core::mem::transmute::<[u32; 8], R<1>>(t213);
					} else {
						let t217 = iota(0u32);
						let t218: R<1> = R([vmulq_u32(t217[0], vdupq_n_u32(176))]);
						let t219: R<1> = R([vmulhiq_u32(t217[0], vdupq_n_u32(176))]);
						let t220 = cat_w(lo(t218), lo(t219));
						let t221 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t220;
						let t222 = cat_w(lo(t221), hi(t221));
						t209 = ie9bfd8495a86190c(l, lid0, live, x1, t222, x15, x7, x8, x9);
					}
					let mut t223 = Z1;
					let t224: R<1> = R([vandq_u32(live[0], t209[0])]);
					let t225: R<1> = R([vbicq_u32(live[0], t209[0])]);
					{
						let t226 = splat(1u32);
						t223 = R([vbslq_u32(t224[0], t226[0], t223[0])]);
					}
					{
						t223 = R([vbslq_u32(t225[0], t32[0], t223[0])]);
					}
					x16 = t223;
				}
				let t227 = splat(1u32);
				let t228: R<1> = R([vceqq_u32(x16[0], t227[0])]);
				let t229 = ne64(x11, splat64(0u64));
				let t230: R<1> = R([vandq_u32(t228[0], t229[0])]);
				let t231: R<1> = R([vandq_u32(live[0], t230[0])]);
				{
					let t232 = bits(&t231);
					if t232.count_ones() <= 2 {
						let t233 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let t234 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t235 = t232;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t233[8 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t236 = splat64(x7 as usize as u64);
						let t237 = iota(x8);
						let t238 = splat(1i32 as u32);
						let t239 = splat(4294967295u32);
						i69f38b0511cbefe1(l, lid0, t231, t236, t237, x11, x12, t238, t239, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `consolidate_ranges_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i532640195bdb3c78(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

/// `wave_retract_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i534e0fc25b3b7e31(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iabf9c24c955fa955(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iabf9c24c955fa955(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ic_lower_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5383e6322176828e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = i2e9b44fd035b876b(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x4 = R([vshlq_u32(t2[0], vdupq_n_s32(-1))]);
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 16], R<2>>(t7);
		} else {
			t3 = i2cab3e7538638aa3(l, lid0, t0, x0, x4);
		}
		let t11 = lt64s(t3, x1);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(1u32);
			let t14: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			x2 = R([vbslq_u32(t12[0], t14[0], x2[0])]);
		}
		let t15: R<1> = R([vbicq_u32(t0[0], t11[0])]);
		{
			x3 = R([vbslq_u32(t15[0], x4[0], x3[0])]);
		}
	}
	res = x2;
	return res;
}

/// `probe_of_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53b596bd4f00ee45(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<1>) -> [[u8; 200]; 8] {
	let mut x6 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i834f346c3d6670a6(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t3[j] as usize * 200));
	let t4 = words1(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = words1(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53f67c9294f978b8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	if7e9bece56f26c96(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vsubq_u32(x1[0], t9[0])]);
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t16);
		} else {
			t11 = ida10d64194e4ab8c(l, lid0, t5, t7, t10, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<2>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t31);
			} else {
				t26 = i8662c43f4e55a1aa(l, lid0, t23, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t23[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					t46 = i22e1dc45614ecf98(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 16], R<2>>(t65);
				} else {
					t60 = i87ee83fcd475e0d9(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `po_line`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53fe0f186f48e119(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: R<1>, x6: u64) {
	let mut x14: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x35, mut x36, mut x37, mut x39] = [Z1; 24];
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x34] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x5[0])]);
	let t2 = splat((x1.wrapping_add(488usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	x7 = ld_u32(x1 as *const u8, t4, 1);
	let t5 = splat(1704u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x5[0])]);
	let t7 = splat(336u32);
	x8 = R([vaddq_u32(t7[0], t6[0])]);
	let t8 = splat(16u32);
	let t9: R<1> = R([vaddq_u32(x7[0], t8[0])]);
	let t10 = ix_on(live, t9);
	x9 = ld_u32(x1 as *const u8, t10, 1);
	let t11 = splat(20u32);
	let t12: R<1> = R([vaddq_u32(x7[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x10 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(36u32);
	let t15: R<1> = R([vaddq_u32(x7[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x11 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(40u32);
	let t18: R<1> = R([vaddq_u32(x7[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x12 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(416u32);
	let t21: R<1> = R([vaddq_u32(x8[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x13 = ld_u32(x2 as *const u8, t22, 1);
	let t23: R<1> = R([vaddq_u32(x8[0], t20[0])]);
	let t24 = Z1;
	let t25 = words1(t23);
	stj_u32(live, t24, |j| (x2 as *mut u8).add(t25[j] as usize * 1));
	let t26: R<1> = R([vceqq_u32(x10[0], t24[0])]);
	let t27: R<1> = R([vbicq_u32(live[0], t26[0])]);
	let mut t28: R<1> = t26;
	if any(&t27) {
		let t29: R<1> = R([vmulq_u32(t8[0], x11[0])]);
		let t30 = splat(2576u32);
		let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
		let t32 = splat(12u32);
		let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
		let t34 = ix_on(t27, t33);
		let t35 = ld_u32(x1 as *const u8, t34, 1);
		let t36: R<1> = R([vcneq_u32(t35[0], t24[0])]);
		t28 = R([vbslq_u32(t27[0], t36[0], t28[0])]);
	}
	let t37: R<1> = R([vandq_u32(live[0], t28[0])]);
	if any(&t37) {
		let t38: R<1> = R([vaddq_u32(x8[0], t8[0])]);
		let t39 = words1(t38);
		stj_u32(t37, t24, |j| (x2 as *mut u8).add(t39[j] as usize * 1));
		live = R([vbicq_u32(live[0], t37[0])]);
	}
	if any(&live) {
		let t40 = i5618882cb735648f(l, lid0, live, x0, x1, x3, x2, x5, x7);
		let t41 = splat(4294967295u32);
		let t42: R<1> = R([vceqq_u32(x9[0], t41[0])]);
		let mut t43 = Z2;
		let t44: R<1> = R([vandq_u32(live[0], t42[0])]);
		let t45: R<1> = R([vbicq_u32(live[0], t42[0])]);
		{
			let t46 = splat64(0u64);
			t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], t43[r])));
		}
		{
			let t47: R<1> = R([x9[0]]);
			let t48 = shlv64(splat64(1u64), t47);
			t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t48[r], t43[r])));
		}
		x15 = t43;
		let t49 = splat(420u32);
		let t50: R<1> = R([vaddq_u32(x8[0], t49[0])]);
		let t51 = ix_on(live, t50);
		let t52 = ld_u32(x2 as *const u8, t51, 1);
		x16 = cat_w(lo(t52), Z1);
		let t53 = eq64(x16, splat64(0u64));
		let t54: R<1> = R([vandq_u32(live[0], t53[0])]);
		{
			let t55 = splat64(1u64);
			x16 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t55[r], x16[r])));
		}
		let t56 = splat64(0u64);
		x17 = t56;
		x18 = t56;
		x19 = t56;
		x20 = t56;
		x22 = t24;
		x23 = t24;
		x24 = t24;
		x25 = t24;
		x26 = t24;
		x27 = t24;
		x28 = t24;
		x29 = t24;
		if ((x6) != (0u64)) {
			ie51ef951ba3c88d5(l, lid0, live, x2, x8, x6, x5);
			x21 = t0;
		} else {
			let t57 = t40.as_ptr() as *const u8;
			let t58 = 0i32 != 0;
			x30 = i9ec2feb734ef9d40(l, lid0, live, x0, t57, 0u32, x15, t24, &mut x18, &mut x26, x2, t58, &mut x23);
			let t59: R<1> = R([vandq_u32(live[0], x30[0])]);
			let mut t60: R<1> = x30;
			if any(&t59) {
				let t61 = splat(1u32);
				let t62 = t40.as_ptr() as *const u8;
				let t63 = 0i32 != 0;
				let t64 = i9ec2feb734ef9d40(l, lid0, t59, x0, t62, 0u32, x15, t61, &mut x19, &mut x27, x2, t63, &mut x24);
				t60 = R([vbslq_u32(t59[0], t64[0], t60[0])]);
			}
			x31 = t60;
			let t65: R<1> = R([vmvnq_u32(x30[0])]);
			let t66: R<1> = R([vmvnq_u32(x31[0])]);
			let t67: R<1> = R([vorrq_u32(t65[0], t66[0])]);
			let t68: R<1> = R([vandq_u32(live[0], t67[0])]);
			{
				let t69 = bits(&t68);
				if t69.count_ones() <= 2 {
					let t70 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						i36b8b2a33dc85f4b(l, lid0, splat(u32::MAX), x2, t70[j]);
					}
				} else {
					i552d74c646e1f3d0(l, lid0, t68, x2, x8);
				}
				x18 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t56[r], x18[r])));
				let t72 = splat(3u32);
				x21 = R([vbslq_u32(t68[0], t72[0], x21[0])]);
			}
			let t73: R<1> = R([vbicq_u32(live[0], t67[0])]);
			if any(&t73) {
				let t74: R<1>;
				let t75 = bits(&t73);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
					let t79 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
					let mut t80 = [0u32; 8];
					let mut t81 = t75;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie92512bdf004e97e(l, lid0, splat(u32::MAX), t76[j], (t77[8 + j] as u64) << 32 | t77[j] as u64, t78[j], (t79[8 + j] as u64) << 32 | t79[j] as u64);
						t80[j] = if t82 { u32::MAX } else { 0 };
					}
					t74 = core::mem::transmute::<[u32; 8], R<1>>(t80);
				} else {
					t74 = i47a8a42b160e4bc0(l, lid0, t73, x27, x19, x26, x18);
				}
				x32 = t74;
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t73[0], x32[0])]);
				let t85: R<1> = R([vbicq_u32(t73[0], x32[0])]);
				{
					let t86 = splat(1u32);
					t83 = R([vbslq_u32(t84[0], t86[0], t83[0])]);
				}
				{
					t83 = R([vbslq_u32(t85[0], t24[0], t83[0])]);
				}
				x33 = t83;
				let mut t87 = Z2;
				let t88: R<1> = R([vandq_u32(t73[0], x32[0])]);
				let t89: R<1> = R([vbicq_u32(t73[0], x32[0])]);
				{
					t87 = R(core::array::from_fn(|r| vbslq_u32(t88[0], x19[r], t87[r])));
				}
				{
					t87 = R(core::array::from_fn(|r| vbslq_u32(t89[0], x18[r], t87[r])));
				}
				x34 = t87;
				let mut t90 = Z1;
				let t91: R<1> = R([vandq_u32(t73[0], x32[0])]);
				let t92: R<1> = R([vbicq_u32(t73[0], x32[0])]);
				{
					t90 = R([vbslq_u32(t91[0], x27[0], t90[0])]);
				}
				{
					t90 = R([vbslq_u32(t92[0], x26[0], t90[0])]);
				}
				x35 = t90;
				let mut t93 = Z1;
				let t94: R<1> = R([vandq_u32(t73[0], x32[0])]);
				let t95: R<1> = R([vbicq_u32(t73[0], x32[0])]);
				{
					let t96 = splat(2u32);
					t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
				}
				{
					let t97 = splat(1u32);
					t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
				}
				x21 = R([vbslq_u32(t73[0], t93[0], x21[0])]);
				let t98 = splat(2u32);
				let t99: R<1> = R([vceqq_u32(x13[0], t98[0])]);
				let t100: R<1> = R([vbicq_u32(t73[0], t99[0])]);
				let mut t101: R<1> = t99;
				if any(&t100) {
					let t102 = shr64(x19, 16u64 as u32);
					let t103: R<2>;
					let t104 = bits(&t100);
					if t104.count_ones() <= 2 {
						let t105 = core::mem::transmute::<R<2>, [u32; 16]>(t102);
						let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
						let mut t107 = [0u32; 16];
						let mut t108 = t104;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t105[8 + j] as u64) << 32 | t105[j] as u64, (t106[8 + j] as u64) << 32 | t106[j] as u64);
							let t110: u64 = t109;
							t107[j] = t110 as u32;
							t107[8 + j] = (t110 >> 32) as u32;
						}
						t103 = core::mem::transmute::<[u32; 16], R<2>>(t107);
					} else {
						t103 = i10d091c8a05d7d02(l, lid0, t100, t102, x16);
					}
					let t111 = ge64(t103, splat64(250u64));
					t101 = R([vbslq_u32(t100[0], t111[0], t101[0])]);
				}
				let t112: R<1> = R([vandq_u32(t73[0], t101[0])]);
				let mut t113: R<1> = t101;
				if any(&t112) {
					let t114 = splat(114704u32);
					let t115: R<1> = R([vmulq_u32(t114[0], x5[0])]);
					let t116 = splat(320u32);
					let t117: R<1> = R([vaddq_u32(t116[0], t115[0])]);
					let t118 = idb591548a1e42056(l, lid0, t112, x0, t40.as_ptr() as *const u8, 0u32, x15, x4, t117, x2);
					t113 = R([vbslq_u32(t112[0], t118[0], t113[0])]);
				}
				let t119: R<1> = R([vandq_u32(t73[0], t113[0])]);
				let mut t120: R<1> = t113;
				if any(&t119) {
					let t121 = t40.as_ptr() as *const u8;
					let t122 = 0i32 != 0;
					let t123 = i9ec2feb734ef9d40(l, lid0, t119, x0, t121, 0u32, x15, t98, &mut x20, &mut x28, x2, t122, &mut x25);
					t120 = R([vbslq_u32(t119[0], t123[0], t120[0])]);
				}
				let t124: R<1> = R([vandq_u32(t73[0], t120[0])]);
				let mut t125: R<1> = t120;
				if any(&t124) {
					let t126: R<1>;
					let t127 = bits(&t124);
					if t127.count_ones() <= 2 {
						let t128 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
						let t129 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
						let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
						let t131 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
						let mut t132 = [0u32; 8];
						let mut t133 = t127;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = ie92512bdf004e97e(l, lid0, splat(u32::MAX), t128[j], (t129[8 + j] as u64) << 32 | t129[j] as u64, t130[j], (t131[8 + j] as u64) << 32 | t131[j] as u64);
							t132[j] = if t134 { u32::MAX } else { 0 };
						}
						t126 = core::mem::transmute::<[u32; 8], R<1>>(t132);
					} else {
						t126 = i47a8a42b160e4bc0(l, lid0, t124, x28, x20, x35, x34);
					}
					t125 = R([vbslq_u32(t124[0], t126[0], t125[0])]);
				}
				let t135: R<1> = R([vandq_u32(t73[0], t125[0])]);
				{
					x33 = R([vbslq_u32(t135[0], t98[0], x33[0])]);
					let t136 = splat(5u32);
					x21 = R([vbslq_u32(t135[0], t136[0], x21[0])]);
				}
				let t137 = t40.as_ptr() as *const u8;
				let t138 = 1i32 != 0;
				let t139 = i9ec2feb734ef9d40(l, lid0, t73, x0, t137, 0u32, x15, x33, &mut x17, &mut x29, x2, t138, &mut x22);
			}
		}
		let t140 = shr64(x17, 16u64 as u32);
		let t141: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t142 = words1(t141);
		stj_u64(live, t140, |j| (x2 as *mut u8).add(t142[j] as usize * 1));
		let t143 = shr64(x18, 16u64 as u32);
		let t144 = splat(8u32);
		let t145: R<1> = R([vaddq_u32(x8[0], t144[0])]);
		let t146 = words1(t145);
		stj_u64(live, t143, |j| (x2 as *mut u8).add(t146[j] as usize * 1));
		let t147: R<1> = R([vaddq_u32(x8[0], t8[0])]);
		let t148 = words1(t147);
		stj_u32(live, x21, |j| (x2 as *mut u8).add(t148[j] as usize * 1));
		let t149: R<1> = R([vaddq_u32(x8[0], t11[0])]);
		let t150 = words1(t149);
		stj_u32(live, x22, |j| (x2 as *mut u8).add(t150[j] as usize * 1));
		let t151 = splat(44u32);
		let t152: R<1> = R([vaddq_u32(x7[0], t151[0])]);
		let t153 = ix_on(live, t152);
		x36 = ld_u32(x1 as *const u8, t153, 1);
		let t154 = splat(48u32);
		x37 = R([vaddq_u32(x7[0], t154[0])]);
		x38 = 0u32;
		let mut t155 = live;
		loop {
			let t156 = bits(&t155);
			if t156.count_ones() <= 2 {
				let mut t157 = t156;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut x7_j: u32 = t158[j];
					let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
					let mut x37_j: u32 = t159[j];
					let mut x38_j: u32 = x38;
					loop {
						if !(x38_j < (x1.wrapping_add((x7_j.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned()) { break; }
						x37_j = x37_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x1.wrapping_add((x37_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
						let t160 = x38_j;
						x38_j = x38_j.wrapping_add(1u32);
					}
					let mut t161 = words1(x37);
					t161[j] = x37_j as u32;
					x37 = regs1(t161);
				}
				break;
			}
			let t162 = splat(24u32);
			let t163: R<1> = R([vaddq_u32(x7[0], t162[0])]);
			let t164 = ix_on(t155, t163);
			let t165 = ld_u32(x1 as *const u8, t164, 1);
			let t166 = splat(x38);
			let t167: R<1> = R([vcltq_u32(t166[0], t165[0])]);
			t155 = R([vandq_u32(t155[0], t167[0])]);
			if !any(&t155) { break; }
			let t168: R<1> = R([vaddq_u32(x37[0], t144[0])]);
			let t169 = ix_on(t155, t168);
			let t170 = ld_u32(x1 as *const u8, t169, 1);
			let t171: R<1> = R([vmulq_u32(t0[0], t170[0])]);
			let t172: R<1> = R([vaddq_u32(t144[0], t171[0])]);
			let t173: R<1> = R([vmulq_u32(t0[0], t172[0])]);
			let t174: R<1> = R([vaddq_u32(x37[0], t173[0])]);
			x37 = R([vbslq_u32(t155[0], t174[0], x37[0])]);
			let t175: R<1> = R([vandq_u32(t155[0], live[0])]);
			let t176 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t177 = splat(12u32);
		let t178: R<1> = R([vaddq_u32(x37[0], t177[0])]);
		let t179 = ix_on(live, t178);
		let t180 = ld_u32(x1 as *const u8, t179, 1);
		let t181 = splat(16777216u32);
		x39 = R([vandq_u32(t180[0], t181[0])]);
		let t182 = splat(24u32);
		let t183: R<1> = R([vaddq_u32(x8[0], t182[0])]);
		let t184 = i49105d15bd28f31f(l, lid0, live, x0, x1, x11, x12, x7, x2, t183, 1i32 != 0);
		let t185: R<1> = R([vcneq_u32(t184[0], t24[0])]);
		let t186: R<1> = R([vandq_u32(live[0], t185[0])]);
		if any(&t186) {
			let t187: R<1> = R([vaddq_u32(x8[0], t182[0])]);
			let t188 = i49105d15bd28f31f(l, lid0, t186, x0, x1, x11, x12, x7, x2, t187, 0i32 != 0);
			let t189: R<1> = R([vaddq_u32(x8[0], t8[0])]);
			let t190 = splat(3u32);
			let t191 = words1(t189);
			stj_u32(t186, t190, |j| (x2 as *mut u8).add(t191[j] as usize * 1));
		}
		let t192: R<1> = R([vaddq_u32(x7[0], t151[0])]);
		let t193 = words1(t192);
		stj_u32(live, x36, |j| (x1 as *mut u8).add(t193[j] as usize * 1));
		let t194: R<1> = R([vaddq_u32(x37[0], t177[0])]);
		let t195 = ix_on(live, t194);
		let t196 = ld_u32(x1 as *const u8, t195, 1);
		let t197: R<1> = R([vorrq_u32(t196[0], x39[0])]);
		let t198 = words1(t194);
		stj_u32(live, t197, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
	}
}

/// `src_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54ce8d1602b191d5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `member_kills_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54e2521cc0e44927(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t7, 80);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(t8[0], t10[0])]);
		t4 = R([vbslq_u32(t5[0], t11[0], t4[0])]);
	}
	if any(&t6) {
		let t12 = ix_on(t6, t0);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 80);
		let t14: R<1>;
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			t14 = i4ea0ba58beddf592(l, lid0, t6, t13);
		}
		let t20 = ix_on(t6, t0);
		let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 80);
		let t22: R<1>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t21);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
				t25[j] = t27;
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t22 = i802454d4e888592b(l, lid0, t6, t21);
		}
		let t28: R<1> = R([vsubq_u32(t14[0], t22[0])]);
		t4 = R([vbslq_u32(t6[0], t28[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54fb8c1b97ac96db(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1> = R([vaddq_u32(x5[0], x3[0])]);
		let t3 = splat(1u32);
		let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
		let t5: R<1> = R([vsubq_u32(x3[0], t3[0])]);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		x6 = R([vandq_u32(t4[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t7, Z1) + cat_w(t8, Z1);
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15: R<1> = R([vaddq_u32(x6[0], x2[0])]);
			let t16 = splat64(x4 as usize as u64);
			x7 = ifa235788f3a6c942(l, lid0, t14, t16, x5, t15);
			let t17: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t18: R<1> = R([vandq_u32(t14[0], t17[0])]);
			{
				res = R([vbslq_u32(t18[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			let t19: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `member_kill`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54ff5c0945875663(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = [[0u8; 200]; 8];
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t4, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9: R<1>;
		let t10 = bits(&t4);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t9 = i802454d4e888592b(l, lid0, t4, t8);
		}
		let t15: R<1> = R([vaddq_u32(t9[0], x2[0])]);
		let t16: R<2>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t22[1]);
			}
			t16 = core::mem::transmute::<[u32; 16], R<2>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i8662c43f4e55a1aa(l, lid0, t4, t6, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		res = R([vbslq_u32(t4[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x1b as *const u8, t25, 80);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = if t33 { u32::MAX } else { 0 };
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t31);
		} else {
			t27 = i2af5ae17bf97d19d(l, lid0, live, t26, x2);
		}
		let t34: R<1> = R([vmvnq_u32(t27[0])]);
		let t35: R<1> = R([vbicq_u32(live[0], t34[0])]);
		let mut t36: R<1> = t34;
		if any(&t35) {
			let t37 = ix_on(t35, t0);
			let t38 = ld_u64(x1b as *const u8, t37, 80);
			let t39: R<1>;
			let t40 = bits(&t35);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t43 = [0u32; 8];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
					t43[j] = t45 as u32;
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t43);
			} else {
				t39 = i04388703f7e34912(l, lid0, t35, t38, x2);
			}
			let t46 = splat(0i32 as u32);
			let t47: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t39[0]), vreinterpretq_s32_u32(t46[0]))]);
			t36 = R([vbslq_u32(t35[0], t47[0], t36[0])]);
		}
		let t48: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t49 = splat(4294967295u32);
			res = R([vbslq_u32(t48[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t48[0])]);
		}
		if any(&live) {
			let t50 = ix_on(live, t0);
			let t51 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t50, 80);
			let t52 = ix_on(live, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 80);
			let t54 = ix_on(live, t0);
			let t55 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t54, 80);
			let t56 = i8892372932e0ca6b(l, lid0, live, x0, t51, t53, x2, t55);
			let t57 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
			x4 = ie47044fa25510567(l, lid0, live, x3.as_mut_ptr() as *const u8, 0u32);
			let mut t58 = live;
			loop {
				let t59 = splat(4294967295u32);
				let t60: R<1> = R([vcneq_u32(x4[0], t59[0])]);
				t58 = R([vandq_u32(t58[0], t60[0])]);
				if !any(&t58) { break; }
				x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x6 = 0u32;
				let mut t61 = t58;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t62, 80);
					let t64 = splat(x6);
					let t65: R<1> = R([vcltq_u32(t64[0], t63[0])]);
					let t66: R<1> = R([vandq_u32(t65[0], x5[0])]);
					t61 = R([vandq_u32(t61[0], t66[0])]);
					if !any(&t61) { break; }
					let t67 = splat(x6);
					let t68 = i9a821bfbf336214e(l, lid0, t61, (x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t67);
					let t69 = ix_on(t61, t0);
					let t70 = ld_u64(x1b as *const u8, t69, 80);
					let t71: R<2>;
					let t72 = bits(&t61);
					if t72.count_ones() <= 2 {
						let t73 = core::mem::transmute::<R<2>, [u32; 16]>(t70);
						let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t75 = [0u32; 16];
						let mut t76 = t72;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x6);
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[8 + j] = (t78 >> 32) as u32;
						}
						t71 = core::mem::transmute::<[u32; 16], R<2>>(t75);
					} else {
						let t79 = splat(x6);
						t71 = ida10d64194e4ab8c(l, lid0, t61, t70, x2, t79);
					}
					let t80 = eq64(t68, t71);
					x5 = R([vbslq_u32(t61[0], t80[0], x5[0])]);
					let t81: R<1> = R([vandq_u32(t61[0], live[0])]);
					let t82 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t83: R<1> = R([vandq_u32(t58[0], x5[0])]);
				{
					res = R([vbslq_u32(t83[0], x4[0], res[0])]);
					live = R([vbicq_u32(live[0], t83[0])]);
				}
				let t84: R<1> = R([vandq_u32(t58[0], live[0])]);
				x4 = ie47044fa25510567(l, lid0, t84, x3.as_mut_ptr() as *const u8, 0u32);
				t58 = R([vandq_u32(t58[0], live[0])]);
			}
			if any(&live) {
				let t85 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t85[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `po_key_order`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i552d74c646e1f3d0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t0 = splat(24u32);
		let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
		let t2 = splat(x2);
		let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
		let t4 = splat((x2 as u8) as u32);
		let t5 = words1(t3);
		stj_u8(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6 = splat(88u32);
		let t7: R<1> = R([vaddq_u32(x1[0], t6[0])]);
		let t8 = splat(x2);
		let t9: R<1> = R([vaddq_u32(t7[0], t8[0])]);
		let t10 = splat(0u8 as u32);
		let t11 = words1(t9);
		stj_u8(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
		let t12 = splat(152u32);
		let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
		let t14 = splat(4u32.wrapping_mul(x2));
		let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
		let t16 = Z1;
		let t17 = words1(t15);
		stj_u32(live, t16, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		let t18 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5557fd38ef0dfb5f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = if2f75ae2d56bad09(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i6822bfd85dc4834e(l, lid0, t2, x0, x3);
		let t5 = i447d7cfb7a2536ce(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ungiven_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i556e4ea9b21978be(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = i8baf9fbbaf53e8ca(l, lid0, live, t0, t1, t2);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x7 = 0u32;
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x3);
				t9[j] = t11;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12 = idb16c44b2d552bb4(l, lid0, live, x3);
			t7 = splat(t12);
		}
		x8 = t7;
		let mut t13 = live;
		loop {
			let t14 = splat(x7);
			let t15: R<1> = R([vcltq_u32(t14[0], x8[0])]);
			t13 = R([vandq_u32(t13[0], t15[0])]);
			if !any(&t13) { break; }
			let t16: R<1>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x3, x7);
					t18[j] = t20 as u32;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				let t21 = i831f1dd950df02ec(l, lid0, t13, x3, x7);
				t16 = splat(t21 as u32);
			}
			let t22 = splat(0i32 as u32);
			let t23: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t16[0]), vreinterpretq_s32_u32(t22[0]))]);
			let t24: R<1> = R([vandq_u32(t13[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26 = splat(x7);
				let t27 = i93c491a5d5bb4d01(l, lid0, t24, arg0, x1, t2, x3, t26, x4);
				t25 = R([vbslq_u32(t24[0], t27[0], t25[0])]);
			}
			let t28: R<1> = R([vandq_u32(t13[0], t25[0])]);
			{
				let t29 = Z1;
				res = R([vbslq_u32(t28[0], t29[0], res[0])]);
				live = R([vbicq_u32(live[0], t28[0])]);
			}
			let t30: R<1> = R([vandq_u32(t13[0], live[0])]);
			let t31 = x7;
			x7 = x7.wrapping_add(1u32);
			t13 = R([vandq_u32(t13[0], live[0])]);
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t32 = splat64(arg0 as usize as u64);
					let t33 = splat(x1);
					let t34 = splat(x9);
					let t35 = if51983b66f5be3e4(l, lid0, live, t32, t33, t2, t34);
					let t36 = bits(&live);
					if t36.count_ones() <= 2 {
						let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
						let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
						let mut t39 = t36;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x5, t37[j], x9, ((t38[8 + j] as u64) << 32 | t38[j] as u64) as i64);
						}
					} else {
						let t40 = splat64(x5 as usize as u64);
						let t41 = splat(x9);
						ieada0311f9031904(l, lid0, live, t40, x6, t41, t35);
					}
					let t42 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t43 = splat64(x5 as usize as u64);
				let t44 = splat((-1i32) as u32);
				i1795bd3a2d78c4bf(l, lid0, live, t43, x6, t44);
			}
			let t45 = splat(1u32);
			res = R([vbslq_u32(live[0], t45[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55cb477c6af1e62f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = i25b9200fcee4489d(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(9u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55fab4fe745dd830(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `cache_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5616f881f1d09f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = if6c95a7c3fe7bfbf(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = i811c2976aac694ba(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `po_line_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5618882cb735648f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<1>, x5: R<1>) -> [[u8; 64]; 8] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_60: u32 = 0;
	let [mut x7, mut x8, mut x6_48, mut x6_52, mut x6_56] = [Z1; 5];
	let [mut x6_24, mut x6_32, mut x6_40] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	x6_0 = x1;
	x6_8 = x2;
	x6_16 = x3;
	let t0 = ix_on(live, x5);
	let t1 = ld_u32(x1 as *const u8, t0, 1);
	x6_24 = sx64(t1);
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	x6_32 = sx64(t5);
	let t6: R<1>;
	if ((a0) == (4294967295u32)) {
		t6 = splat(4294967295u32);
	} else {
		t6 = i61802ab4da79407c(l, lid0, live, a1, a0, x6_24, x6_32);
	}
	x7 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x7[0], t7[0])]);
	let mut t9 = Z2;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat64(0i64 as u64);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t12[r], t9[r])));
	}
	if any(&t11) {
		let t13 = splat64(a1 as usize as u64);
		let t14 = splat(a0);
		let t15 = splat(2u32);
		let t16 = ie26c776c012e6ba3(l, lid0, t11, t13, t14, x7, t15);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t16[r], t9[r])));
	}
	x6_40 = t9;
	let t17 = splat(20u32);
	let t18: R<1> = R([vaddq_u32(x5[0], t17[0])]);
	let t19 = ix_on(live, t18);
	let t20 = ld_u32(x1 as *const u8, t19, 1);
	let t21 = splat(2u32);
	let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
	let mut t23 = Z1;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26 = splat(1u32);
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	{
		let t27 = Z1;
		t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
	}
	x6_48 = t23;
	let t28 = splat(1704u32);
	let t29: R<1> = R([vmulq_u32(t28[0], x4[0])]);
	let t30 = splat(336u32);
	x6_56 = R([vaddq_u32(t30[0], t29[0])]);
	x6_52 = Z1;
	let t31 = splat64(0i64 as u64);
	x8 = i4710c361ddf8cade(l, lid0, live, x0, x6_24, x6_32, 1i32 != 0, t31, t31);
	let mut t32 = live;
	loop {
		let t33: R<1> = R([vcneq_u32(x8[0], t7[0])]);
		t32 = R([vandq_u32(t32[0], t33[0])]);
		if !any(&t32) { break; }
		let t34 = x6_52;
		x6_52 = R([vsubq_u32(x6_52[0], t32[0])]);
		let t35: R<1> = R([vandq_u32(t32[0], live[0])]);
		if any(&t35) {
			let t36 = i06075312dc75a2e4(l, lid0, t35, x0, x8);
			let t37 = i42f483990c06e008(l, lid0, t35, x0, x8);
			x8 = i4710c361ddf8cade(l, lid0, t35, x0, x6_24, x6_32, 0i32 != 0, t36, t37);
		}
	}
	let mut t38 = [[0u8; 64]; 8];
	let t39 = core::mem::transmute::<R<2>, [u32; 16]>(x6_24);
	let t40 = core::mem::transmute::<R<2>, [u32; 16]>(x6_32);
	let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x6_40);
	let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x6_48);
	let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x6_52);
	let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x6_56);
	for j in 0..8 { (t38[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t38[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8); (t38[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16); (t38[j].as_mut_ptr().add(24) as *mut i64).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as i64); (t38[j].as_mut_ptr().add(32) as *mut i64).write_unaligned(((t40[8 + j] as u64) << 32 | t40[j] as u64) as i64); (t38[j].as_mut_ptr().add(40) as *mut i64).write_unaligned(((t41[8 + j] as u64) << 32 | t41[j] as u64) as i64); (t38[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t44[j]); (t38[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x6_60); }
	for j in 0..8 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5655fde639848f27(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = ic07ad5e5de381dc4(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `wave_map_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5656c37d649a3662(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i39950462d9c3b019(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i39950462d9c3b019(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_enckeys_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56621dd61f351bb8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `wave_source_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i566eb2ae409047ef(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6c8e98bfafafbb28(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = ibdb7485fa58ac7c8(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (1u32)) {
					break 't12;
				}
				let t14 = i72c8acca3779576b(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = i6c8e98bfafafbb28(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = i6c8e98bfafafbb28(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = ia847df80af381a4b(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = ia847df80af381a4b(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i8127d746dd807508(l, lid0, live, x11, x12, t24, x13, x18, 1u32);
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (1u32)) {
					break 't26;
				}
				let t28 = i72c8acca3779576b(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 1u32 == 1u32;
		if !t32 {
			t32 = 1u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 1u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_part_sizes`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d81a9b3695db628(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: u32, x5: R<1>, x6: R<1>, x7: R<1>, x8: &mut R<1>, x9: &mut R<1>, x10: &mut R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x12 = [[0u8; 208]; 8];
	let [mut x11, mut x13, mut x18, mut x19, mut x20, mut x21] = [Z1; 6];
	let [mut x14, mut x15, mut x16, mut x17] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x11 = t0;
	(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
	(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
	(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = if744221f5e55cc53(l, lid0, live, x0, x2, x3);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x13 = idbb6018b887d2e5d(l, lid0, live, x12.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x13[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = splat64(x1 as usize as u64);
		let t8 = splat(x4);
		let t9 = icc5dad27e794daca(l, lid0, t3, x0, t7, t8, x5, x13);
		let t10: R<1> = R([vmvnq_u32(t9[0])]);
		let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
		if any(&t11) {
			t6 = R([vorrq_u32(t6[0], t11[0])]);
		}
		let t12: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t12) {
			x14 = i28f2cc2fe7408237(l, lid0, t12, x0, x13);
			x15 = ia88efc4e3f2d8073(l, lid0, t12, x0, x13);
			let t13 = splat64(a0 as usize as u64);
			let t14 = splat(a1);
			let t15 = splat(4u32);
			x16 = ie66e47c31f67939d(l, lid0, t12, t13, t14, x13, t15);
			let t16 = splat(5u32);
			x17 = ie66e47c31f67939d(l, lid0, t12, t13, t14, x13, t16);
			x18 = ie8e949bf2fc88d66(l, lid0, t12, x0, x2, x3, x14, x15);
			let t17 = x11;
			x11 = R([vsubq_u32(x11[0], t12[0])]);
			let t18: R<2>;
			let t19 = bits(&t12);
			if t19.count_ones() <= 2 {
				let mut t20 = [0u32; 16];
				let mut t21 = t19;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 28u32);
					let t23: u64 = t22 as u64;
					t20[j] = t23 as u32;
					t20[8 + j] = (t23 >> 32) as u32;
				}
				t18 = core::mem::transmute::<[u32; 16], R<2>>(t20);
			} else {
				let t24 = i33c18fc931fb820f(l, lid0, t12, x1, 28u32);
				t18 = splat64(t24 as u64);
			}
			let t25 = eq64(x16, t18);
			let t26: R<1> = R([vandq_u32(t12[0], t25[0])]);
			{
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x14);
					let mut t32 = [0u32; 8];
					let mut t33 = t28;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i961c7704632f6b18(l, lid0, splat(u32::MAX), x1, t29[j], t30[j], ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
						t32[j] = t34;
					}
					t27 = core::mem::transmute::<[u32; 8], R<1>>(t32);
				} else {
					let t35 = splat64(x1 as usize as u64);
					t27 = i464d7e76580f78b7(l, lid0, t26, t35, x6, x7, x14);
				}
				x19 = t27;
				let t36: R<1> = R([vceqq_u32(x19[0], t4[0])]);
				let mut t37 = Z1;
				let t38: R<1> = R([vandq_u32(t26[0], t36[0])]);
				let t39: R<1> = R([vbicq_u32(t26[0], t36[0])]);
				{
					t37 = R([vbslq_u32(t38[0], t0[0], t37[0])]);
				}
				if any(&t39) {
					let t40: R<1>;
					let t41 = bits(&t39);
					if t41.count_ones() <= 2 {
						let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let mut t43 = [0u32; 8];
						let mut t44 = t41;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t42[j], 12u32);
							t43[j] = t45;
						}
						t40 = core::mem::transmute::<[u32; 8], R<1>>(t43);
					} else {
						let t46 = splat64(x1 as usize as u64);
						t40 = ie9dee7158312ecf0(l, lid0, t39, t46, x19, 12u32);
					}
					t37 = R([vbslq_u32(t39[0], t40[0], t37[0])]);
				}
				let t47 = splat(1u32);
				let t48: R<1> = R([vaddq_u32(t37[0], t47[0])]);
				let t49: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t48[0])]);
				(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t26[0], t49[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
				let t50: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t47[0])]);
				(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t26[0], t50[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
				let t51: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0], t47[0])]);
				(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t26[0], t51[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
			}
			let t52: R<1> = R([vbicq_u32(t12[0], t25[0])]);
			{
				let t53: R<2>;
				let t54 = bits(&t52);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
						let t58: u64 = t57 as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = core::mem::transmute::<[u32; 16], R<2>>(t55);
				} else {
					let t59 = i33c18fc931fb820f(l, lid0, t52, x1, 27u32);
					t53 = splat64(t59 as u64);
				}
				let t60 = eq64(x16, t53);
				let t61: R<1> = R([vandq_u32(t52[0], t60[0])]);
				{
					let t62: R<1> = R([vceqq_u32(x18[0], t0[0])]);
					let mut t63 = Z1;
					let t64: R<1> = R([vandq_u32(t61[0], t62[0])]);
					let t65: R<1> = R([vbicq_u32(t61[0], t62[0])]);
					{
						t63 = R([vbslq_u32(t64[0], t0[0], t63[0])]);
					}
					{
						let t66 = splat(1u32);
						let t67: R<1> = R([vsubq_u32(x18[0], t66[0])]);
						t63 = R([vbslq_u32(t65[0], t67[0], t63[0])]);
					}
					let t68: R<1>;
					let t69 = bits(&t61);
					if t69.count_ones() <= 2 {
						let t70 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
						let t71 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
						let mut t72 = [0u32; 8];
						let mut t73 = t69;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i5b15aa6af28abf99(l, lid0, splat(u32::MAX), x1, ((t70[8 + j] as u64) << 32 | t70[j] as u64) as i64, t71[j]);
							t72[j] = t74;
						}
						t68 = core::mem::transmute::<[u32; 8], R<1>>(t72);
					} else {
						let t75 = splat64(x1 as usize as u64);
						t68 = ib78d51f9eb30ea9d(l, lid0, t61, t75, x17, t63);
					}
					x20 = t68;
					let t76: R<1> = R([vceqq_u32(x20[0], t4[0])]);
					let mut t77 = Z1;
					let t78: R<1> = R([vandq_u32(t61[0], t76[0])]);
					let t79: R<1> = R([vbicq_u32(t61[0], t76[0])]);
					{
						t77 = R([vbslq_u32(t78[0], x18[0], t77[0])]);
					}
					if any(&t79) {
						let t80: R<1>;
						let t81 = bits(&t79);
						if t81.count_ones() <= 2 {
							let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let mut t83 = [0u32; 8];
							let mut t84 = t81;
							while t84 != 0 {
								let j = t84.trailing_zeros() as usize;
								t84 &= t84 - 1;
								let t85 = i8332c41ad38ee3cd(l, lid0, splat(u32::MAX), x1, t82[j]);
								t83[j] = t85;
							}
							t80 = core::mem::transmute::<[u32; 8], R<1>>(t83);
						} else {
							t80 = iebb0680ba54d1fe5(l, lid0, t79, x1, x20);
						}
						t77 = R([vbslq_u32(t79[0], t80[0], t77[0])]);
					}
					x21 = t77;
					let t86: R<1> = R([vcgtq_u32(x21[0], x18[0])]);
					let mut t87 = Z1;
					let t88: R<1> = R([vandq_u32(t61[0], t86[0])]);
					let t89: R<1> = R([vbicq_u32(t61[0], t86[0])]);
					{
						t87 = R([vbslq_u32(t88[0], x21[0], t87[0])]);
					}
					{
						t87 = R([vbslq_u32(t89[0], x18[0], t87[0])]);
					}
					let t90: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t87[0])]);
					(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t61[0], t90[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
				}
				let t91: R<1> = R([vbicq_u32(t52[0], t60[0])]);
				{
					let t92: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], x18[0])]);
					(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t91[0], t92[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
					let t93: R<2>;
					let t94 = bits(&t91);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 16];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
							let t98: u64 = t97 as u64;
							t95[j] = t98 as u32;
							t95[8 + j] = (t98 >> 32) as u32;
						}
						t93 = core::mem::transmute::<[u32; 16], R<2>>(t95);
					} else {
						let t99 = i33c18fc931fb820f(l, lid0, t91, x1, 26u32);
						t93 = splat64(t99 as u64);
					}
					let t100 = ne64(x16, t93);
					let t101: R<1> = R([vandq_u32(t91[0], t100[0])]);
					{
						let t102 = splat(1u32);
						let t103: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0], t102[0])]);
						(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t101[0], t103[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
						let t104: R<1>;
						let t105 = bits(&t101);
						if t105.count_ones() <= 2 {
							let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
							let t107 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
							let mut t108 = [0u32; 8];
							let mut t109 = t105;
							while t109 != 0 {
								let j = t109.trailing_zeros() as usize;
								t109 &= t109 - 1;
								let t110 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t106[8 + j] as u64) << 32 | t106[j] as u64) as i64, t107[j]);
								t108[j] = t110;
							}
							t104 = core::mem::transmute::<[u32; 8], R<1>>(t108);
						} else {
							let t111 = splat64(x1 as usize as u64);
							t104 = if1a36b5535dd44a3(l, lid0, t101, t111, x17, x18);
						}
						let t112: R<1> = R([vceqq_u32(t104[0], t4[0])]);
						let t113: R<1> = R([vandq_u32(t101[0], t112[0])]);
						{
							let t114: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t102[0])]);
							(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t113[0], t114[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
						}
					}
				}
			}
		}
		let t115: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t116 = idbb6018b887d2e5d(l, lid0, t115, x12.as_mut_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t115[0], t116[0], x13[0])]);
	}
	let mut t117 = splat(if x4 == 2u32 { u32::MAX } else { 0 });
	if (((x4) == (2u32))) {
		let t118 = splat64(x1 as usize as u64);
		let t119 = ie9dee7158312ecf0(l, lid0, live, t118, x5, 20u32);
		t117 = R([vcneq_u32(t119[0], t0[0])]);
	}
	let t120: R<1> = R([vandq_u32(live[0], t117[0])]);
	{
		let t121 = x11;
		x11 = R([vsubq_u32(x11[0], t120[0])]);
		let t122: R<1>;
		let t123 = bits(&t120);
		if t123.count_ones() <= 2 {
			let t124 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t125 = [0u32; 8];
			let mut t126 = t123;
			while t126 != 0 {
				let j = t126.trailing_zeros() as usize;
				t126 &= t126 - 1;
				let t127 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t124[j], 16u32);
				t125[j] = t127;
			}
			t122 = core::mem::transmute::<[u32; 8], R<1>>(t125);
		} else {
			let t128 = splat64(x1 as usize as u64);
			t122 = ie9dee7158312ecf0(l, lid0, t120, t128, x5, 16u32);
		}
		let t129: R<1>;
		let t130 = bits(&t120);
		if t130.count_ones() <= 2 {
			let t131 = core::mem::transmute::<R<1>, [u32; 8]>(t122);
			let mut t132 = [0u32; 8];
			let mut t133 = t130;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				let t134 = idcf82539536700f9(l, lid0, splat(u32::MAX), t131[j]);
				t132[j] = t134;
			}
			t129 = core::mem::transmute::<[u32; 8], R<1>>(t132);
		} else {
			t129 = i2b891e2335a1efd6(l, lid0, t120, t122);
		}
		let t135: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t129[0])]);
		(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t120[0], t135[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
		let t136 = splat(1u32);
		let t137: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t136[0])]);
		(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t120[0], t137[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
		let t138: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0], t136[0])]);
		(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t120[0], t138[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
	}
	res = x11;
	return res;
}

/// `merge_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da309614d7326d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_44;
	return res;
}

/// `fx_runs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1dcd8fe2aa850743(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 56);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 56);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i46ba30499d95dd4a(l, lid0, live, x0, t10);
	return res;
}

/// `merge_passes_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e2bad619e76a466(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iff28c07ef302c81e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iff28c07ef302c81e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_col_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e345e2bc00b7dd2(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u32 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u64 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u64 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u64 = 0;
	let mut x42: u8 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u8 = 0;
	let mut x50: u8 = 0;
	let mut x51: u64 = 0;
	let mut x52: u8 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u8 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u8 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u64 = 0;
	let mut x84: u64 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u64 = 0;
	let [mut x9, mut x46, mut x47] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u64;
	x12 = 0u32;
	x13 = 0u64;
	x14 = 0u32;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u32;
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = x5;
	x22 = x6 as u64;
	x23 = x22.wrapping_shr(((x21 & 63u32) as u64) as u32);
	x24 = x23.wrapping_add(1u64);
	x25 = i5923df5ac12442c6(l, lid0, splat(u32::MAX), x24);
	x26 = 63u32.wrapping_sub(x25);
	x27 = 1u64;
	x28 = x27.wrapping_shl(((x26 & 63u32) as u64) as u32);
	x29 = x28.wrapping_add(18446744073709551615u64);
	x30 = x29.wrapping_shl(((x21 & 63u32) as u64) as u32);
	x31 = x22.wrapping_sub(x30);
	x32 = x21.wrapping_add(x26);
	x33 = x32.wrapping_add(18446744073709551614u64 as u32);
	x34 = x31.wrapping_shr(((x33 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x26.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x35 = t0;
	x36 = x35.wrapping_add(x34);
	let t1: u32;
	if ((((x33) & (63u32))) < (32u32)) {
		t1 = (x27 as u32).wrapping_shl((x33 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x37 = t1;
	x38 = x37.wrapping_add(18446744073709551615u64 as u32);
	x7 = (x31 as u32) & x38;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x36.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x39 = t2;
	x40 = x4.wrapping_add(x39);
	x8 = (x0.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	x41 = x8 & 1u64;
	x42 = (x41 != 0u64) as u8;
	if ((((x42) as i32)) != (0i32)) {
		x43 = (x8 as u32) & (18446744073709551614u64 as u32);
		x44 = x4.wrapping_add(x43);
		x45 = x7;
		let t3: R<2>;
		let t4 = bits(&live);
		let mut t5 = [0u32; 16];
		let mut t6 = t4;
		while t6 != 0 {
			let j = t6.trailing_zeros() as usize;
			t6 &= t6 - 1;
			let t7 = i3743a8111a6dfa94(l, lid0, x0, x44, x45);
			let t8: u64 = t7;
			t5[j] = t8 as u32;
			t5[8 + j] = (t8 >> 32) as u32;
		}
		t3 = core::mem::transmute::<[u32; 16], R<2>>(t5);
		x46 = t3;
		x47 = x46;
		x9 = x47;
	} else {
		x48 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
		x10 = i5c06cd8fdc5c23b4(l, lid0, splat(u32::MAX), x0, x4, x5, x6);
		x49 = (x48 == 4u32) as u8;
		if ((((x49) as i32)) != (0i32)) {
			x12 = (x0.wrapping_add((x10 as u64) as usize) as *const u32).read_unaligned();
			x13 = x12 as u64;
			x14 = (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x50 = (x14 == 0u32) as u8;
			if ((((x50) as i32)) != (0i32)) {
				x51 = x13;
				x15 = x51;
			} else {
				x52 = (x14 == (18446744071562067968u64 as u32)) as u8;
				if ((((x52) as i32)) != (0i32)) {
					x53 = ((x12 as i32) as i64) as u64;
					x54 = x53;
					x16 = x54;
				} else {
					x55 = (x14 as i32) as u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x55.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x56 = t9;
					x17 = x4.wrapping_add(x56);
					x57 = (x0.wrapping_add((x17 as u64) as usize) as *const u32).read_unaligned();
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = x59;
					x19 = x60;
					't10: loop {
						if !(1i32 != 0) { break; }
						't11: {
							x61 = (x18 < x19) as u8;
							if ((((x61) as i32)) != (0i32)) {
								x62 = x19.wrapping_sub(x18);
								x63 = x62.wrapping_shr(1u32 as u32);
								x64 = x18.wrapping_add(x63);
								x65 = x64;
								let t12: u32;
								if ((3u32) < (32u32)) {
									t12 = x65.wrapping_shl(3u32 as u32);
								} else {
									t12 = 0u32;
								}
								x66 = t12;
								x67 = x17.wrapping_add(x66);
								x68 = (x0.wrapping_add((x67.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
								x69 = (x68 <= x6) as u8;
								x70 = x64.wrapping_add(1u32);
								let t13: u32;
								if ((((x69) as i32)) != (0i32)) {
									t13 = x70;
								} else {
									t13 = x18;
								}
								x71 = t13;
								let t14: u32;
								if ((((x69) as i32)) != (0i32)) {
									t14 = x19;
								} else {
									t14 = x64;
								}
								x72 = t14;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't11;
							} else {
								x75 = x18;
								x20 = x75;
								break 't10;
							}
						}
					}
					x76 = x20;
					let t15: u32;
					if ((3u32) < (32u32)) {
						t15 = x76.wrapping_shl(3u32 as u32);
					} else {
						t15 = 0u32;
					}
					x77 = t15;
					x78 = x17.wrapping_add(x77);
					x79 = (x0.wrapping_add((x78.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x80 = x79 as u64;
					x81 = x80.wrapping_shl(32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			x86 = (x0.wrapping_add((x10 as u64) as usize) as *const u64).read_unaligned();
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = splat64(x88);
	}
	res = x9;
	return res;
}

/// `phase_ixhash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e40c1fd8bb51811(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 312);
	let t7: R<1> = R([vcgeq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10: R<1>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i3af3ceb5f3563f73(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t10 = i72ab192a562ec65d(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = R([vbslq_u32(t8[0], t10[0], t9[0])]);
	}
	let mut t16 = Z2;
	let t17: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t18: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		let t19 = splat64(0u64);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t17[0], t19[r], t16[r])));
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 312);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..1 { vst1q_u32(t22x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(8 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<1> = R([vld1q_u32(t22x.as_ptr().add(0))]);
		let t24: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
		let t25: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t30: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
		let t34: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = i9b379f983897f05c(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t43[r], t16[r])));
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<1> = R([vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
	let t50: R<1> = R([vaddq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([t50[0]]);
	let t52 = t46 + cat_w(t51, Z1);
	sta_u64(t52, live, t16);
}

/// `rel_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e669210fcfff2be(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<2>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = i122bc9dbc10b6882(l, lid0, live, x0, t1, x2, x3, x4);
}

/// `killed_above`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e6e2dc1079fe8ee(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = i23de7ee9987d4a24(l, lid0, live, x0, x1, x3);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(x4);
			let t6: R<1> = R([vcltq_u32(t5[0], x1[0])]);
			t4 = R([vandq_u32(t4[0], t6[0])]);
			if !any(&t4) { break; }
			let t7 = ic8cb599f3538252b(l, lid0, t4, x0.wrapping_add((x4 as u64).wrapping_mul(80u64) as usize), x0, x1, x2, x3);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t11 = x4;
			x4 = x4.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_map_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1eb34e55893f8a91(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `order_rank_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ebe18e566b968cc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibb116806632ad0f2(l, lid0, live, t11.as_ptr());
		let t13 = i3bc1f18c01000776(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(t12);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()));
		let t19 = words1(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `delta_batch_out_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ef39435bbf68aee(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
			x4 = 0u32;
			loop {
				if !(x4 < a0) { break; }
				x5 = arg1.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let t4: R<1>;
				let t5 = bits(&live);
				let mut t6 = [0u32; 8];
				let mut t7 = t5;
				while t7 != 0 {
					let j = t7.trailing_zeros() as usize;
					t7 &= t7 - 1;
					let t8 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x5);
					t6[j] = if t8 { u32::MAX } else { 0 };
				}
				t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
				let t9 = splat(if (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
				let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
				let t11: R<1> = R([vandq_u32(t10[0], live[0])]);
				if any(&t11) {
					let t12: u32;
					if (((x5.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t12 = 1u32;
					} else {
						t12 = 0u32;
					}
					let t13: u32;
					if (((x5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t13 = 2u32;
					} else {
						t13 = 0u32;
					}
					(arg2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((a1.wrapping_shl(2u32 as u32) | t12) | t13);
					(arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x6 = 0u32;
				loop {
					if !(x6 < a2) { break; }
					x7 = (arg2.wrapping_add((a3.wrapping_add(x4.wrapping_mul(a2)).wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x7) != (4294967295u32)) {
						(arg2.wrapping_add((72u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x5.wrapping_add((60u32.wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t14 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t15 = x4;
				x4 = x4.wrapping_add(1u32);
			}
		}
	}
}

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f036dd376d92b34(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t0: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t0 = -2147483648i32;
		} else {
			t0 = 0i32;
		}
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(4u32) as u64) as usize) as *mut i32).write_unaligned(t0);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	(x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	i0dbf0ffad259971c(l, lid0, live, x0, x1.wrapping_add(24u32), x2, x4, 8u32);
}

/// `fx_inputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f502b1cead83b08(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 <= 1u32;
	if !t0 {
		t0 = a1 == 2u32;
	}
	res = t0;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f5086f597907bbb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia285a6ebcf65d0a0(l, lid0, live, x0, x1);
	}
}

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f69a85d3e802097(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<1>; 6] = [Z1; 6];
	let mut x69: [R<1>; 6] = [Z1; 6];
	let mut x74: [R<1>; 6] = [Z1; 6];
	let mut x79: [R<1>; 6] = [Z1; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x31: u32 = 0;
	let mut x33: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x47: u32 = 0;
	let mut x50: u32 = 0;
	let mut x52: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x62: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let mut x73: u32 = 0;
	let mut x78: u32 = 0;
	let [mut x21, mut x26, mut x27, mut x29, mut x30, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x42, mut x44, mut x45, mut x48, mut x49, mut x51, mut x53, mut x54, mut x55, mut x57, mut x58, mut x61, mut x63, mut x64, mut x65, mut x67, mut x70, mut x72, mut x75, mut x76, mut x77, mut x80, mut x81, mut x82] = [Z1; 35];
	let [mut x23, mut x32, mut x43, mut x46, mut x56] = [Z2; 5];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x20 = i6c8e98bfafafbb28(l, lid0, live, x15);
		let t11 = Z1;
		x21 = t11;
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = ie9b6294900e29a40(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32, t14);
		x23 = splat64(0u64);
		x24 = 0u32;
		loop {
			if !(x24 < x20) { break; }
			let t16 = i7f6b59b2756d2234(l, lid0, live, x11, x14, x15, x24, x17, x18);
			let t17 = splat(4294967295u32);
			let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
			let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
			let mut t20: R<1> = t18;
			if any(&t19) {
				let t21: R<1>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 8];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = i6e9d9b27f60f1712(l, lid0, splat(u32::MAX), x11, x14, x15, x24, x17);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = core::mem::transmute::<[u32; 8], R<1>>(t23);
				} else {
					t21 = i6e9d9b27f60f1712(l, lid0, t19, x11, x14, x15, x24, x17);
				}
				t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
			}
			let t26: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				let t27 = x21;
				x21 = R([vsubq_u32(x21[0], t26[0])]);
			}
			let t28 = splat(x24);
			let t29 = t15.as_ptr();
			x26 = i683ac5461a033cb8(l, lid0, live, arg0, x11, x12, x13, x14, t29, x15, x16, t28, x17, x18, &mut x25);
			let t30: R<1> = R([vcneq_u32(x26[0], t17[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33: R<1>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
					let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x25[1]);
					let mut t37 = [0u32; 8];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = ib7cd043709f96309(l, lid0, x16, t35[j], t36[j], x19);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t33 = i3c3d7e47dd371a0b(l, lid0, t31, x16, x26, x25[1], x19);
				}
				t32 = R([vbslq_u32(t31[0], t33[0], t32[0])]);
			}
			let t40: R<1> = R([vandq_u32(live[0], t32[0])]);
			{
				let t41 = x21;
				x21 = R([vsubq_u32(x21[0], t40[0])]);
			}
			let t42 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t44 = i95883d5f5c3defea(l, lid0, live, t43);
		x27 = splat(t44);
		let t45: R<1> = R([vcgtq_u32(x21[0], t11[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		let mut t47: R<1> = t45;
		if any(&t46) {
			let t48: R<1> = R([vaddq_u32(x27[0], x21[0])]);
			let t49 = splat(32u32);
			let t50: R<1> = R([vmulq_u32(t49[0], t48[0])]);
			let t51 = splat(480u32);
			let t52: R<1> = R([vaddq_u32(t51[0], t50[0])]);
			let t53 = cat_w(lo(t52), Z1);
			let t54 = i33e515bd44c9eac0(l, lid0, t46, arg5, 14u32, t53);
			let t55: R<1> = R([vmvnq_u32(t54[0])]);
			t47 = R([vbslq_u32(t46[0], t55[0], t47[0])]);
		}
		let t56: R<1> = R([vandq_u32(live[0], t47[0])]);
		{
			live = R([vbicq_u32(live[0], t56[0])]);
		}
		if any(&live) {
			x28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t57: bool = (x28.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t57 {
				t57 = (x28.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t57 {
				x29 = t11;
				x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x31 = 0u32;
				loop {
					if !(x31 < 8u32) { break; }
					let mut t58 = Z1;
					let t59 = i793a484afe7d18bd(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x31));
					if !(t59) {
						t58 = R([vorrq_u32(t58[0], live[0])]);
					}
					let t60: R<1> = R([vbicq_u32(vandq_u32(live[0], live[0]), t58[0])]);
					if any(&t60) {
						let t61 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x30 = R([vbslq_u32(t60[0], t61[0], x30[0])]);
						let t62: R<2>;
						let t63 = bits(&t60);
						if t63.count_ones() <= 2 {
							let mut t64 = [0u32; 16];
							let mut t65 = t63;
							while t65 != 0 {
								let j = t65.trailing_zeros() as usize;
								t65 &= t65 - 1;
								let t66: u32 = (arg1.wrapping_add((5u32.wrapping_add(x31) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t67 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t66);
								let t68: u64 = t67 as usize as u64;
								t64[j] = t68 as u32;
								t64[8 + j] = (t68 >> 32) as u32;
							}
							t62 = core::mem::transmute::<[u32; 16], R<2>>(t64);
						} else {
							let t69: u32 = (arg1.wrapping_add((5u32.wrapping_add(x31) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t70 = i23fa898e87babca6(l, lid0, t60, arg0, t69);
							t62 = splat64(t70 as usize as u64);
						}
						x32 = t62;
						let t71 = addrs_w(x32, t60);
						let t72: R<1>;
						let t73 = bits(&t60);
						if t73.count_ones() <= 2 {
							let t74 = core::mem::transmute::<R<2>, [u32; 16]>(x32);
							let mut t75 = [0u32; 8];
							let mut t76 = t73;
							while t76 != 0 {
								let j = t76.trailing_zeros() as usize;
								t76 &= t76 - 1;
								let t77 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8);
								t75[j] = if t77 { u32::MAX } else { 0 };
							}
							t72 = core::mem::transmute::<[u32; 8], R<1>>(t75);
						} else {
							t72 = i4b7806d9e7fd4f05(l, lid0, t60, x32);
						}
						let t78: R<1> = R([vandq_u32(t60[0], t72[0])]);
						{
							let t79 = x32 + splat64(332u64);
							let t80: [usize; 8] = core::array::from_fn(|j| t71[j].wrapping_add(332u64 as u64 as usize));
							let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
							let t82: R<1> = R([vaddq_u32(x29[0], t81[0])]);
							x29 = R([vbslq_u32(t78[0], t82[0], x29[0])]);
						}
					}
					let t83 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				x33 = 0u32;
				let mut t84 = live;
				loop {
					let t85: R<1>;
					let t86 = bits(&t84);
					if t86.count_ones() <= 2 {
						let mut t87 = [0u32; 8];
						let mut t88 = t86;
						while t88 != 0 {
							let j = t88.trailing_zeros() as usize;
							t88 &= t88 - 1;
							let t89 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x14);
							t87[j] = t89;
						}
						t85 = core::mem::transmute::<[u32; 8], R<1>>(t87);
					} else {
						let t90 = i0b93bd43c346be7b(l, lid0, t84, x14);
						t85 = splat(t90);
					}
					let t91 = splat(x33);
					let t92: R<1> = R([vcltq_u32(t91[0], t85[0])]);
					t84 = R([vandq_u32(t84[0], t92[0])]);
					if !any(&t84) { break; }
					let t93: R<1>;
					let t94 = bits(&t84);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 8];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x33, 4u32);
							t95[j] = t97;
						}
						t93 = core::mem::transmute::<[u32; 8], R<1>>(t95);
					} else {
						let t98 = i096e30986a79374c(l, lid0, t84, x14, x33, 4u32);
						t93 = splat(t98);
					}
					x34 = t93;
					let t99 = splat(4294967295u32);
					let t100: R<1> = R([vcneq_u32(x34[0], t99[0])]);
					let t101: R<1> = R([vshlq_u32(x34[0], vdupq_n_s32(-3))]);
					let t102 = splat(x18);
					let t103: R<1> = R([vceqq_u32(t101[0], t102[0])]);
					let t104: R<1> = R([vandq_u32(t100[0], t103[0])]);
					let t105: R<1> = R([vandq_u32(t84[0], t104[0])]);
					let mut t106: R<1> = t104;
					if any(&t105) {
						let t107: R<1>;
						let t108 = bits(&t105);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
							let mut t110 = [0u32; 8];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t109[j]);
								t110[j] = if t112 { u32::MAX } else { 0 };
							}
							t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
						} else {
							let t113 = splat64(x14 as usize as u64);
							t107 = i34384edc517d1117(l, lid0, t105, t113, x34);
						}
						t106 = R([vbslq_u32(t105[0], t107[0], t106[0])]);
					}
					let t114: R<1> = R([vandq_u32(t84[0], t106[0])]);
					if any(&t114) {
						let t115: R<1>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 8];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x33, 2u32);
								t117[j] = t119;
							}
							t115 = core::mem::transmute::<[u32; 8], R<1>>(t117);
						} else {
							let t120 = i096e30986a79374c(l, lid0, t114, x14, x33, 2u32);
							t115 = splat(t120);
						}
						let t121: R<1>;
						let t122 = bits(&t114);
						if t122.count_ones() <= 2 {
							let t123 = core::mem::transmute::<R<1>, [u32; 8]>(t115);
							let mut t124 = [0u32; 8];
							let mut t125 = t122;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, t123[j]);
								t124[j] = t126;
							}
							t121 = core::mem::transmute::<[u32; 8], R<1>>(t124);
						} else {
							let t127 = splat64(arg0 as usize as u64);
							t121 = ibaeba8100e045b96(l, lid0, t114, t127, t115);
						}
						let t128: R<1> = R([vaddq_u32(x29[0], t121[0])]);
						x29 = R([vbslq_u32(t114[0], t128[0], x29[0])]);
					}
					let t129: R<1> = R([vandq_u32(t84[0], live[0])]);
					let t130 = x33;
					x33 = x33.wrapping_add(1u32);
				}
				let t131: R<1> = R([vandq_u32(live[0], x30[0])]);
				if any(&t131) {
					let t132 = splat(16u32);
					x35 = t132;
					let mut t133 = t131;
					loop {
						let t134 = bits(&t133);
						if t134.count_ones() <= 2 {
							let mut t135 = t134;
							while t135 != 0 {
								let j = t135.trailing_zeros() as usize;
								t135 &= t135 - 1;
								let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
								let mut x29_j: u32 = t136[j];
								let t137 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
								let mut x35_j: u32 = t137[j];
								loop {
									if !(x35_j < 2u32.wrapping_mul(x29_j)) { break; }
									x35_j = x35_j.wrapping_mul(2u32);
								}
								let mut t138 = words1(x35);
								t138[j] = x35_j as u32;
								x35 = regs1(t138);
							}
							break;
						}
						let t139 = splat(2u32);
						let t140: R<1> = R([vmulq_u32(t139[0], x29[0])]);
						let t141: R<1> = R([vcltq_u32(x35[0], t140[0])]);
						t133 = R([vandq_u32(t133[0], t141[0])]);
						if !any(&t133) { break; }
						let t142: R<1> = R([vmulq_u32(x35[0], t139[0])]);
						x35 = R([vbslq_u32(t133[0], t142[0], x35[0])]);
					}
					x36 = t11;
					let t143: R<1>;
					let t144 = bits(&t131);
					if t144.count_ones() <= 2 {
						let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
						let mut t146 = [0u32; 8];
						let mut t147 = t144;
						while t147 != 0 {
							let j = t147.trailing_zeros() as usize;
							t147 &= t147 - 1;
							let t148 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t145[j]);
							t146[j] = t148;
						}
						t143 = core::mem::transmute::<[u32; 8], R<1>>(t146);
					} else {
						t143 = i6014be497089977a(l, lid0, t131, x35);
					}
					let t149 = splat(4u32);
					let t150: R<1> = R([vaddq_u32(t143[0], t149[0])]);
					let t151 = splat(160u32);
					x37 = R([vaddq_u32(t150[0], t151[0])]);
					let t152: R<1>;
					let t153 = bits(&t131);
					if t153.count_ones() <= 2 {
						let mut t154 = [0u32; 8];
						let mut t155 = t153;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156 = i85be1d29ea4fe8dc(l, lid0, splat(u32::MAX), x11);
							t154[j] = t156;
						}
						t152 = core::mem::transmute::<[u32; 8], R<1>>(t154);
					} else {
						let t157 = i85be1d29ea4fe8dc(l, lid0, t131, x11);
						t152 = splat(t157);
					}
					x38 = t152;
					x39 = 0u32;
					let mut t158 = t131;
					loop {
						let t159 = splat(x39);
						let t160: R<1> = R([vcltq_u32(t159[0], x38[0])]);
						t158 = R([vandq_u32(t158[0], t160[0])]);
						if !any(&t158) { break; }
						let mut t161 = Z1;
						let t162: R<1>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let mut t164 = [0u32; 8];
							let mut t165 = t163;
							while t165 != 0 {
								let j = t165.trailing_zeros() as usize;
								t165 &= t165 - 1;
								let t166 = ie6fb055942485464(l, lid0, splat(u32::MAX), x11, x39);
								t164[j] = t166;
							}
							t162 = core::mem::transmute::<[u32; 8], R<1>>(t164);
						} else {
							let t167 = ie6fb055942485464(l, lid0, t158, x11, x39);
							t162 = splat(t167);
						}
						let t168: R<1>;
						let t169 = bits(&t158);
						if t169.count_ones() <= 2 {
							let t170 = core::mem::transmute::<R<1>, [u32; 8]>(t162);
							let mut t171 = [0u32; 8];
							let mut t172 = t169;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x11, t170[j]);
								t171[j] = t173;
							}
							t168 = core::mem::transmute::<[u32; 8], R<1>>(t171);
						} else {
							let t174 = splat64(x11 as usize as u64);
							t168 = i3efa102eeb2d1d20(l, lid0, t158, t174, t162);
						}
						let t175 = splat(24u32);
						let t176: R<1> = R([vaddq_u32(t168[0], t175[0])]);
						let t177 = ix_on(t158, t176);
						x40 = ld_u32(x11 as *const u8, t177, 1);
						x41 = 1u32;
						let mut t178 = t158;
						loop {
							let t179 = splat(x41);
							let t180: R<1> = R([vcltq_u32(t179[0], x40[0])]);
							t178 = R([vandq_u32(t178[0], t180[0])]);
							if !any(&t178) { break; }
							let mut t181 = Z1;
							let t182: R<1>;
							let t183 = bits(&t178);
							if t183.count_ones() <= 2 {
								let mut t184 = [0u32; 8];
								let mut t185 = t183;
								while t185 != 0 {
									let j = t185.trailing_zeros() as usize;
									t185 &= t185 - 1;
									let t186 = i92bbc6577fd444bc(l, lid0, splat(u32::MAX), x11, x14, x18, x39, x41);
									t184[j] = vgetq_lane_u32::<0>(t186[0]);
								}
								t182 = core::mem::transmute::<[u32; 8], R<1>>(t184);
							} else {
								t182 = i92bbc6577fd444bc(l, lid0, t178, x11, x14, x18, x39, x41);
							}
							x42 = t182;
							let t187: R<1> = R([vceqq_u32(x42[0], t11[0])]);
							let t188: R<1> = R([vbicq_u32(t178[0], t187[0])]);
							let mut t189: R<1> = t187;
							if any(&t188) {
								let t190: R<1>;
								let t191 = bits(&t188);
								if t191.count_ones() <= 2 {
									let t192 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
									let mut t193 = [0u32; 8];
									let mut t194 = t191;
									while t194 != 0 {
										let j = t194.trailing_zeros() as usize;
										t194 &= t194 - 1;
										let t195 = ia39657748b056f1a(l, lid0, splat(u32::MAX), x11, x14, x18, x39, x41, t192[j]);
										t193[j] = vgetq_lane_u32::<0>(t195[0]);
									}
									t190 = core::mem::transmute::<[u32; 8], R<1>>(t193);
								} else {
									t190 = i9945de2b4f8f24f9(l, lid0, t188, x11, x14, x18, x39, x41, x42);
								}
								let t196: R<1> = R([vmvnq_u32(t190[0])]);
								t189 = R([vbslq_u32(t188[0], t196[0], t189[0])]);
							}
							let t197: R<1> = R([vandq_u32(t178[0], t189[0])]);
							if any(&t197) {
								t181 = R([vorrq_u32(t181[0], t197[0])]);
							}
							let t198: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t181[0])]);
							if any(&t198) {
								let t199 = splat(1u32);
								let t200: R<1> = R([vsubq_u32(x42[0], t199[0])]);
								let t201 = splat(255u32);
								let t202: R<1> = R([vandq_u32(t200[0], t201[0])]);
								let t203 = splat(5u32);
								let t204: R<1> = R([vaddq_u32(t203[0], t202[0])]);
								let t205 = ix_on(t198, t204);
								let t206 = arg1 as *const u32;
								let mut t207 = Z1;
								let t208 = words1(t205);
								t207 = ldj_u32(|j| t206.add(t208[j] as usize) as *const u8);
								let t209: R<2>;
								let t210 = bits(&t198);
								if t210.count_ones() <= 2 {
									let t211 = core::mem::transmute::<R<1>, [u32; 8]>(t207);
									let mut t212 = [0u32; 16];
									let mut t213 = t210;
									while t213 != 0 {
										let j = t213.trailing_zeros() as usize;
										t213 &= t213 - 1;
										let t214 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t211[j]);
										let t215: u64 = t214 as usize as u64;
										t212[j] = t215 as u32;
										t212[8 + j] = (t215 >> 32) as u32;
									}
									t209 = core::mem::transmute::<[u32; 16], R<2>>(t212);
								} else {
									let t216 = splat64(arg0 as usize as u64);
									t209 = i46ba30499d95dd4a(l, lid0, t198, t216, t207);
								}
								x43 = t209;
								let t217 = addrs_w(x43, t198);
								let t218: R<1>;
								let t219 = bits(&t198);
								if t219.count_ones() <= 2 {
									let t220 = core::mem::transmute::<R<2>, [u32; 16]>(x43);
									let mut t221 = [0u32; 8];
									let mut t222 = t219;
									while t222 != 0 {
										let j = t222.trailing_zeros() as usize;
										t222 &= t222 - 1;
										let t223 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t220[8 + j] as u64) << 32 | t220[j] as u64) as usize as *const u8);
										t221[j] = if t223 { u32::MAX } else { 0 };
									}
									t218 = core::mem::transmute::<[u32; 8], R<1>>(t221);
								} else {
									t218 = i4b7806d9e7fd4f05(l, lid0, t198, x43);
								}
								let mut t224 = Z1;
								let t225: R<1> = R([vandq_u32(t198[0], t218[0])]);
								let t226: R<1> = R([vbicq_u32(t198[0], t218[0])]);
								{
									let t227 = x43 + splat64(332u64);
									let t228: [usize; 8] = core::array::from_fn(|j| t217[j].wrapping_add(332u64 as u64 as usize));
									let t229 = ldj_u32(|j| (t228[j] as *const u8) as *const u8);
									t224 = R([vbslq_u32(t225[0], t229[0], t224[0])]);
								}
								{
									t224 = R([vbslq_u32(t226[0], t11[0], t224[0])]);
								}
								x44 = t224;
								x45 = t132;
								let mut t230 = t198;
								loop {
									let t231 = bits(&t230);
									if t231.count_ones() <= 2 {
										let mut t232 = t231;
										while t232 != 0 {
											let j = t232.trailing_zeros() as usize;
											t232 &= t232 - 1;
											let t233 = core::mem::transmute::<R<1>, [u32; 8]>(x44);
											let mut x44_j: u32 = t233[j];
											let t234 = core::mem::transmute::<R<1>, [u32; 8]>(x45);
											let mut x45_j: u32 = t234[j];
											loop {
												if !(x45_j < 2u32.wrapping_mul(x44_j)) { break; }
												x45_j = x45_j.wrapping_mul(2u32);
											}
											let mut t235 = words1(x45);
											t235[j] = x45_j as u32;
											x45 = regs1(t235);
										}
										break;
									}
									let t236 = splat(2u32);
									let t237: R<1> = R([vmulq_u32(t236[0], x44[0])]);
									let t238: R<1> = R([vcltq_u32(x45[0], t237[0])]);
									t230 = R([vandq_u32(t230[0], t238[0])]);
									if !any(&t230) { break; }
									let t239: R<1> = R([vmulq_u32(x45[0], t236[0])]);
									x45 = R([vbslq_u32(t230[0], t239[0], x45[0])]);
								}
								let t240 = x36;
								x36 = R([vsubq_u32(x36[0], t198[0])]);
								let t241: R<1> = R([vaddq_u32(x45[0], x44[0])]);
								let t242: R<1> = R([vmulq_u32(t149[0], t241[0])]);
								let t243: R<1> = R([vaddq_u32(x37[0], t242[0])]);
								x37 = R([vbslq_u32(t198[0], t243[0], x37[0])]);
							}
							let t244: R<1> = R([vandq_u32(t178[0], live[0])]);
							let t245 = x41;
							x41 = x41.wrapping_add(1u32);
						}
						let t246: R<1> = R([vandq_u32(t158[0], live[0])]);
						let t247 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					let t248 = splat(8u32);
					let t249: R<1> = R([vcgtq_u32(x36[0], t248[0])]);
					let t250: R<1> = R([vandq_u32(t131[0], t249[0])]);
					if any(&t250) {
						ib8e5a06b888390a3(l, lid0, t250, x28, arg5, 5u32);
						live = R([vbicq_u32(live[0], t250[0])]);
					}
					let t251: R<1> = R([vandq_u32(t131[0], live[0])]);
					if any(&t251) {
						let t252 = cat_w(lo(x37), Z1);
						let t253 = i33e515bd44c9eac0(l, lid0, t251, arg5, 15u32, t252);
						let t254: R<1> = R([vmvnq_u32(t253[0])]);
						let t255: R<1> = R([vandq_u32(t251[0], t254[0])]);
						{
							live = R([vbicq_u32(live[0], t255[0])]);
						}
						let t256: R<1> = R([vandq_u32(t251[0], live[0])]);
						if any(&t256) {
							let t257: R<2>;
							let t258 = bits(&t256);
							if t258.count_ones() <= 2 {
								let mut t259 = [0u32; 16];
								let mut t260 = t258;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t262: u64 = t261 as usize as u64;
									t259[j] = t262 as u32;
									t259[8 + j] = (t262 >> 32) as u32;
								}
								t257 = core::mem::transmute::<[u32; 16], R<2>>(t259);
							} else {
								let t263 = i23fa898e87babca6(l, lid0, t256, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t257 = splat64(t263 as usize as u64);
							}
							x46 = t257;
							let t264 = addrs_w(x46, t256);
							x47 = 0u32;
							let mut t265 = t256;
							loop {
								let t266 = splat(x47);
								let t267: R<1> = R([vcltq_u32(t266[0], x35[0])]);
								t265 = R([vandq_u32(t265[0], t267[0])]);
								if !any(&t265) { break; }
								let t268 = x46 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x47)) as u64);
								let t269: [usize; 8] = core::array::from_fn(|j| t264[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x47)) as u64) as u64 as usize));
								sta_u32(t268, t265, t11);
								let t270: R<1> = R([vandq_u32(t265[0], live[0])]);
								let t271 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t272 = x46 + splat64(320u64);
							let t273: [usize; 8] = core::array::from_fn(|j| t264[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t272, t256, x35);
							let t274: R<1>;
							let t275 = bits(&t256);
							if t275.count_ones() <= 2 {
								let t276 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
								let mut t277 = [0u32; 8];
								let mut t278 = t275;
								while t278 != 0 {
									let j = t278.trailing_zeros() as usize;
									t278 &= t278 - 1;
									let t279 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t276[j]);
									t277[j] = t279;
								}
								t274 = core::mem::transmute::<[u32; 8], R<1>>(t277);
							} else {
								t274 = i6014be497089977a(l, lid0, t256, x35);
							}
							let t280: R<1> = R([t274[0]]);
							let t281 = x46 + cat_w(t280, Z1);
							sta_u32(t281, t256, x36);
							x48 = t11;
							let t282: R<1>;
							let t283 = bits(&t256);
							if t283.count_ones() <= 2 {
								let t284 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
								let mut t285 = [0u32; 8];
								let mut t286 = t283;
								while t286 != 0 {
									let j = t286.trailing_zeros() as usize;
									t286 &= t286 - 1;
									let t287 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t284[j]);
									t285[j] = t287;
								}
								t282 = core::mem::transmute::<[u32; 8], R<1>>(t285);
							} else {
								t282 = i6014be497089977a(l, lid0, t256, x35);
							}
							let t288: R<1> = R([vaddq_u32(t282[0], t149[0])]);
							x49 = R([vaddq_u32(t288[0], t151[0])]);
							x50 = 0u32;
							let mut t289 = t256;
							loop {
								let t290 = splat(x50);
								let t291: R<1> = R([vcltq_u32(t290[0], x38[0])]);
								t289 = R([vandq_u32(t289[0], t291[0])]);
								if !any(&t289) { break; }
								let mut t292 = Z1;
								let t293: R<1>;
								let t294 = bits(&t289);
								if t294.count_ones() <= 2 {
									let mut t295 = [0u32; 8];
									let mut t296 = t294;
									while t296 != 0 {
										let j = t296.trailing_zeros() as usize;
										t296 &= t296 - 1;
										let t297 = ie6fb055942485464(l, lid0, splat(u32::MAX), x11, x50);
										t295[j] = t297;
									}
									t293 = core::mem::transmute::<[u32; 8], R<1>>(t295);
								} else {
									let t298 = ie6fb055942485464(l, lid0, t289, x11, x50);
									t293 = splat(t298);
								}
								let t299: R<1>;
								let t300 = bits(&t289);
								if t300.count_ones() <= 2 {
									let t301 = core::mem::transmute::<R<1>, [u32; 8]>(t293);
									let mut t302 = [0u32; 8];
									let mut t303 = t300;
									while t303 != 0 {
										let j = t303.trailing_zeros() as usize;
										t303 &= t303 - 1;
										let t304 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x11, t301[j]);
										t302[j] = t304;
									}
									t299 = core::mem::transmute::<[u32; 8], R<1>>(t302);
								} else {
									let t305 = splat64(x11 as usize as u64);
									t299 = i3efa102eeb2d1d20(l, lid0, t289, t305, t293);
								}
								let t306 = splat(24u32);
								let t307: R<1> = R([vaddq_u32(t299[0], t306[0])]);
								let t308 = ix_on(t289, t307);
								x51 = ld_u32(x11 as *const u8, t308, 1);
								x52 = 1u32;
								let mut t309 = t289;
								loop {
									let t310 = splat(x52);
									let t311: R<1> = R([vcltq_u32(t310[0], x51[0])]);
									t309 = R([vandq_u32(t309[0], t311[0])]);
									if !any(&t309) { break; }
									let mut t312 = Z1;
									let t313: R<1>;
									let t314 = bits(&t309);
									if t314.count_ones() <= 2 {
										let mut t315 = [0u32; 8];
										let mut t316 = t314;
										while t316 != 0 {
											let j = t316.trailing_zeros() as usize;
											t316 &= t316 - 1;
											let t317 = i92bbc6577fd444bc(l, lid0, splat(u32::MAX), x11, x14, x18, x50, x52);
											t315[j] = vgetq_lane_u32::<0>(t317[0]);
										}
										t313 = core::mem::transmute::<[u32; 8], R<1>>(t315);
									} else {
										t313 = i92bbc6577fd444bc(l, lid0, t309, x11, x14, x18, x50, x52);
									}
									x53 = t313;
									let t318: R<1> = R([vceqq_u32(x53[0], t11[0])]);
									let t319: R<1> = R([vbicq_u32(t309[0], t318[0])]);
									let mut t320: R<1> = t318;
									if any(&t319) {
										let t321: R<1>;
										let t322 = bits(&t319);
										if t322.count_ones() <= 2 {
											let t323 = core::mem::transmute::<R<1>, [u32; 8]>(x53);
											let mut t324 = [0u32; 8];
											let mut t325 = t322;
											while t325 != 0 {
												let j = t325.trailing_zeros() as usize;
												t325 &= t325 - 1;
												let t326 = ia39657748b056f1a(l, lid0, splat(u32::MAX), x11, x14, x18, x50, x52, t323[j]);
												t324[j] = vgetq_lane_u32::<0>(t326[0]);
											}
											t321 = core::mem::transmute::<[u32; 8], R<1>>(t324);
										} else {
											t321 = i9945de2b4f8f24f9(l, lid0, t319, x11, x14, x18, x50, x52, x53);
										}
										let t327: R<1> = R([vmvnq_u32(t321[0])]);
										t320 = R([vbslq_u32(t319[0], t327[0], t320[0])]);
									}
									let t328: R<1> = R([vandq_u32(t309[0], t320[0])]);
									if any(&t328) {
										t312 = R([vorrq_u32(t312[0], t328[0])]);
									}
									let t329: R<1> = R([vbicq_u32(vandq_u32(t309[0], live[0]), t312[0])]);
									if any(&t329) {
										let t330 = splat(1u32);
										let t331: R<1> = R([vsubq_u32(x53[0], t330[0])]);
										let t332 = splat(255u32);
										x54 = R([vandq_u32(t331[0], t332[0])]);
										let t333: R<1>;
										let t334 = bits(&t329);
										if t334.count_ones() <= 2 {
											let t335 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
											let mut t336 = [0u32; 8];
											let mut t337 = t334;
											while t337 != 0 {
												let j = t337.trailing_zeros() as usize;
												t337 &= t337 - 1;
												let t338 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t335[j]);
												t336[j] = t338;
											}
											t333 = core::mem::transmute::<[u32; 8], R<1>>(t336);
										} else {
											t333 = i6014be497089977a(l, lid0, t329, x35);
										}
										let t339: R<1> = R([vaddq_u32(t333[0], t149[0])]);
										let t340 = splat(20u32);
										let t341: R<1> = R([vmulq_u32(t340[0], x48[0])]);
										x55 = R([vaddq_u32(t339[0], t341[0])]);
										let t342 = splat(5u32);
										let t343: R<1> = R([vaddq_u32(t342[0], x54[0])]);
										let t344 = ix_on(t329, t343);
										let t345 = arg1 as *const u32;
										let mut t346 = Z1;
										let t347 = words1(t344);
										t346 = ldj_u32(|j| t345.add(t347[j] as usize) as *const u8);
										let t348: R<2>;
										let t349 = bits(&t329);
										if t349.count_ones() <= 2 {
											let t350 = core::mem::transmute::<R<1>, [u32; 8]>(t346);
											let mut t351 = [0u32; 16];
											let mut t352 = t349;
											while t352 != 0 {
												let j = t352.trailing_zeros() as usize;
												t352 &= t352 - 1;
												let t353 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t350[j]);
												let t354: u64 = t353 as usize as u64;
												t351[j] = t354 as u32;
												t351[8 + j] = (t354 >> 32) as u32;
											}
											t348 = core::mem::transmute::<[u32; 16], R<2>>(t351);
										} else {
											let t355 = splat64(arg0 as usize as u64);
											t348 = i46ba30499d95dd4a(l, lid0, t329, t355, t346);
										}
										x56 = t348;
										let t356 = addrs_w(x56, t329);
										let t357: R<1>;
										let t358 = bits(&t329);
										if t358.count_ones() <= 2 {
											let t359 = core::mem::transmute::<R<2>, [u32; 16]>(x56);
											let mut t360 = [0u32; 8];
											let mut t361 = t358;
											while t361 != 0 {
												let j = t361.trailing_zeros() as usize;
												t361 &= t361 - 1;
												let t362 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t359[8 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8);
												t360[j] = if t362 { u32::MAX } else { 0 };
											}
											t357 = core::mem::transmute::<[u32; 8], R<1>>(t360);
										} else {
											t357 = i4b7806d9e7fd4f05(l, lid0, t329, x56);
										}
										let mut t363 = Z1;
										let t364: R<1> = R([vandq_u32(t329[0], t357[0])]);
										let t365: R<1> = R([vbicq_u32(t329[0], t357[0])]);
										{
											let t366 = x56 + splat64(332u64);
											let t367: [usize; 8] = core::array::from_fn(|j| t356[j].wrapping_add(332u64 as u64 as usize));
											let t368 = ldj_u32(|j| (t367[j] as *const u8) as *const u8);
											t363 = R([vbslq_u32(t364[0], t368[0], t363[0])]);
										}
										{
											t363 = R([vbslq_u32(t365[0], t11[0], t363[0])]);
										}
										x57 = t363;
										x58 = t132;
										let mut t369 = t329;
										loop {
											let t370 = bits(&t369);
											if t370.count_ones() <= 2 {
												let mut t371 = t370;
												while t371 != 0 {
													let j = t371.trailing_zeros() as usize;
													t371 &= t371 - 1;
													let t372 = core::mem::transmute::<R<1>, [u32; 8]>(x57);
													let mut x57_j: u32 = t372[j];
													let t373 = core::mem::transmute::<R<1>, [u32; 8]>(x58);
													let mut x58_j: u32 = t373[j];
													loop {
														if !(x58_j < 2u32.wrapping_mul(x57_j)) { break; }
														x58_j = x58_j.wrapping_mul(2u32);
													}
													let mut t374 = words1(x58);
													t374[j] = x58_j as u32;
													x58 = regs1(t374);
												}
												break;
											}
											let t375 = splat(2u32);
											let t376: R<1> = R([vmulq_u32(t375[0], x57[0])]);
											let t377: R<1> = R([vcltq_u32(x58[0], t376[0])]);
											t369 = R([vandq_u32(t369[0], t377[0])]);
											if !any(&t369) { break; }
											let t378: R<1> = R([vmulq_u32(x58[0], t375[0])]);
											x58 = R([vbslq_u32(t369[0], t378[0], x58[0])]);
										}
										let t379: R<1> = R([vaddq_u32(x55[0], t11[0])]);
										let t380: R<1> = R([t379[0]]);
										let t381 = x46 + cat_w(t380, Z1);
										sta_u32(t381, t329, x54);
										let t382: R<1> = R([vsubq_u32(x53[0], t330[0])]);
										let t383: R<1> = R([vshlq_u32(t382[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
										let t384: R<1> = R([vaddq_u32(x55[0], t149[0])]);
										let t385: R<1> = R([t384[0]]);
										let t386 = x46 + cat_w(t385, Z1);
										sta_u32(t386, t329, t383);
										let t387: R<1> = R([vaddq_u32(x55[0], t248[0])]);
										let t388: R<1> = R([t387[0]]);
										let t389 = x46 + cat_w(t388, Z1);
										sta_u32(t389, t329, x58);
										let t390 = splat(12u32);
										let t391: R<1> = R([vaddq_u32(x55[0], t390[0])]);
										let t392: R<1> = R([t391[0]]);
										let t393 = x46 + cat_w(t392, Z1);
										sta_u32(t393, t329, x49);
										let t394: R<1> = R([vmulq_u32(t149[0], x58[0])]);
										let t395: R<1> = R([vaddq_u32(x49[0], t394[0])]);
										let t396: R<1> = R([vaddq_u32(x55[0], t132[0])]);
										let t397: R<1> = R([t396[0]]);
										let t398 = x46 + cat_w(t397, Z1);
										sta_u32(t398, t329, t395);
										x59 = 0u32;
										let mut t399 = t329;
										loop {
											let t400 = splat(x59);
											let t401: R<1> = R([vcltq_u32(t400[0], x58[0])]);
											t399 = R([vandq_u32(t399[0], t401[0])]);
											if !any(&t399) { break; }
											let t402 = splat(4u32.wrapping_mul(x59));
											let t403: R<1> = R([vaddq_u32(x49[0], t402[0])]);
											let t404: R<1> = R([t403[0]]);
											let t405 = x46 + cat_w(t404, Z1);
											sta_u32(t405, t399, t11);
											let t406: R<1> = R([vandq_u32(t399[0], live[0])]);
											let t407 = x59;
											x59 = x59.wrapping_add(1u32);
										}
										let t408: R<1> = R([vaddq_u32(x58[0], x57[0])]);
										let t409: R<1> = R([vmulq_u32(t149[0], t408[0])]);
										let t410: R<1> = R([vaddq_u32(x49[0], t409[0])]);
										x49 = R([vbslq_u32(t329[0], t410[0], x49[0])]);
										let t411 = x48;
										x48 = R([vsubq_u32(x48[0], t329[0])]);
									}
									let t412: R<1> = R([vandq_u32(t309[0], live[0])]);
									let t413 = x52;
									x52 = x52.wrapping_add(1u32);
								}
								let t414: R<1> = R([vandq_u32(t289[0], live[0])]);
								let t415 = x50;
								x50 = x50.wrapping_add(1u32);
							}
							let t416 = bits(&t256);
							if t416 != 0 {
							    let j = 31 - t416.leading_zeros() as usize;
							    (x28.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x35)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x60 = 0u32;
				let mut t417 = live;
				loop {
					let t418 = splat(if x60 < 8u32 { u32::MAX } else { 0 });
					t417 = R([vandq_u32(t417[0], t418[0])]);
					if !any(&t417) { break; }
					let mut t419 = Z1;
					x61 = t11;
					x62 = 0u32;
					loop {
						if !(x62 < x20) { break; }
						x63 = i9763af3bb24c3a56(l, lid0, t417, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x62, x17, x18);
						let t420 = splat(4294967295u32);
						let t421: R<1> = R([vcneq_u32(x63[0], t420[0])]);
						let t422: R<1> = R([vandq_u32(t417[0], t421[0])]);
						let mut t423: R<1> = t421;
						if any(&t422) {
							let t424: R<1>;
							let t425 = bits(&t422);
							if t425.count_ones() <= 2 {
								let mut t426 = [0u32; 8];
								let mut t427 = t425;
								while t427 != 0 {
									let j = t427.trailing_zeros() as usize;
									t427 &= t427 - 1;
									let t428 = id14246c281286f5c(l, lid0, splat(u32::MAX), x11, x14, x15, x62, x17);
									t426[j] = vgetq_lane_u32::<0>(t428[0]);
								}
								t424 = core::mem::transmute::<[u32; 8], R<1>>(t426);
							} else {
								t424 = id14246c281286f5c(l, lid0, t422, x11, x14, x15, x62, x17);
							}
							let t429 = splat(x60);
							let t430: R<1> = R([vceqq_u32(t424[0], t429[0])]);
							t423 = R([vbslq_u32(t422[0], t430[0], t423[0])]);
						}
						let t431: R<1> = R([vandq_u32(t417[0], t423[0])]);
						if any(&t431) {
							let t432: R<1>;
							let t433 = bits(&t431);
							if t433.count_ones() <= 2 {
								let t434 = core::mem::transmute::<R<1>, [u32; 8]>(x63);
								let mut t435 = [0u32; 8];
								let mut t436 = t433;
								while t436 != 0 {
									let j = t436.trailing_zeros() as usize;
									t436 &= t436 - 1;
									let t437 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t434[j]);
									t435[j] = t437;
								}
								t432 = core::mem::transmute::<[u32; 8], R<1>>(t435);
							} else {
								t432 = i13a2fef9f00fbee4(l, lid0, t431, x16, x63);
							}
							let t438: R<1> = R([vaddq_u32(x61[0], t432[0])]);
							x61 = R([vbslq_u32(t431[0], t438[0], x61[0])]);
						}
						let t439 = x62;
						x62 = x62.wrapping_add(1u32);
					}
					let t440: R<1> = R([vceqq_u32(x61[0], t11[0])]);
					let t441: R<1> = R([vandq_u32(t417[0], t440[0])]);
					if any(&t441) {
						t419 = R([vorrq_u32(t419[0], t441[0])]);
					}
					let t442: R<1> = R([vbicq_u32(vandq_u32(t417[0], live[0]), t419[0])]);
					if any(&t442) {
						let t443: R<2>;
						let t444 = bits(&t442);
						if t444.count_ones() <= 2 {
							let mut t445 = [0u32; 16];
							let mut t446 = t444;
							while t446 != 0 {
								let j = t446.trailing_zeros() as usize;
								t446 &= t446 - 1;
								let t447: u32 = (arg1.wrapping_add((5u32.wrapping_add(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t448 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t447);
								let t449: u64 = t448 as usize as u64;
								t445[j] = t449 as u32;
								t445[8 + j] = (t449 >> 32) as u32;
							}
							t443 = core::mem::transmute::<[u32; 16], R<2>>(t445);
						} else {
							let t450: u32 = (arg1.wrapping_add((5u32.wrapping_add(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t451 = i23fa898e87babca6(l, lid0, t442, arg0, t450);
							t443 = splat64(t451 as usize as u64);
						}
						x64 = i5e3ec8b09dba24e5(l, lid0, t442, t443, x61);
						let t452 = splat(4294967295u32);
						let t453: R<1> = R([vceqq_u32(x64[0], t452[0])]);
						let mut t454 = Z1;
						let t455: R<1> = R([vandq_u32(t442[0], t453[0])]);
						let t456: R<1> = R([vbicq_u32(t442[0], t453[0])]);
						{
							let t457 = splat(268435455u32);
							t454 = R([vbslq_u32(t455[0], t457[0], t454[0])]);
						}
						{
							t454 = R([vbslq_u32(t456[0], x64[0], t454[0])]);
						}
						x65 = t454;
						x66 = 0u32;
						let mut t458 = t442;
						loop {
							let t459 = splat(if x66 < x20 { u32::MAX } else { 0 });
							t458 = R([vandq_u32(t458[0], t459[0])]);
							if !any(&t458) { break; }
							let mut t460 = Z1;
							x67 = i9763af3bb24c3a56(l, lid0, t458, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x66, x17, x18);
							let t461: R<1> = R([vceqq_u32(x67[0], t452[0])]);
							let t462: R<1> = R([vbicq_u32(t458[0], t461[0])]);
							let mut t463: R<1> = t461;
							if any(&t462) {
								let t464: R<1>;
								let t465 = bits(&t462);
								if t465.count_ones() <= 2 {
									let mut t466 = [0u32; 8];
									let mut t467 = t465;
									while t467 != 0 {
										let j = t467.trailing_zeros() as usize;
										t467 &= t467 - 1;
										let t468 = id14246c281286f5c(l, lid0, splat(u32::MAX), x11, x14, x15, x66, x17);
										t466[j] = vgetq_lane_u32::<0>(t468[0]);
									}
									t464 = core::mem::transmute::<[u32; 8], R<1>>(t466);
								} else {
									t464 = id14246c281286f5c(l, lid0, t462, x11, x14, x15, x66, x17);
								}
								let t469 = splat(x60);
								let t470: R<1> = R([vcneq_u32(t464[0], t469[0])]);
								t463 = R([vbslq_u32(t462[0], t470[0], t463[0])]);
							}
							let t471: R<1> = R([vbicq_u32(t458[0], t463[0])]);
							let mut t472: R<1> = t463;
							if any(&t471) {
								let t473: R<1>;
								let t474 = bits(&t471);
								if t474.count_ones() <= 2 {
									let t475 = core::mem::transmute::<R<1>, [u32; 8]>(x67);
									let mut t476 = [0u32; 8];
									let mut t477 = t474;
									while t477 != 0 {
										let j = t477.trailing_zeros() as usize;
										t477 &= t477 - 1;
										let t478 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t475[j]);
										t476[j] = t478;
									}
									t473 = core::mem::transmute::<[u32; 8], R<1>>(t476);
								} else {
									t473 = i13a2fef9f00fbee4(l, lid0, t471, x16, x67);
								}
								let t479: R<1> = R([vceqq_u32(t473[0], t11[0])]);
								t472 = R([vbslq_u32(t471[0], t479[0], t472[0])]);
							}
							let t480: R<1> = R([vandq_u32(t458[0], t472[0])]);
							if any(&t480) {
								t460 = R([vorrq_u32(t460[0], t480[0])]);
							}
							let t481: R<1> = R([vbicq_u32(vandq_u32(t458[0], live[0]), t460[0])]);
							if any(&t481) {
								let t482 = splat(4u32);
								let t483: R<1> = R([vmulq_u32(t482[0], x67[0])]);
								let t484 = splat(3u32);
								let t485: R<1> = R([vaddq_u32(t483[0], t484[0])]);
								let t486: R<1> = R([vmulq_u32(t482[0], t485[0])]);
								let t487 = splat(384u32);
								let t488: R<1> = R([vaddq_u32(t487[0], t486[0])]);
								let t489 = words1(t488);
								stj_u32(t481, x65, |j| (x16 as *mut u8).add(t489[j] as usize * 1));
								let t490 = splat(268435455u32);
								let t491: R<1> = R([vcneq_u32(x65[0], t490[0])]);
								let t492: R<1> = R([vandq_u32(t481[0], t491[0])]);
								if any(&t492) {
									let t493: R<1>;
									let t494 = bits(&t492);
									if t494.count_ones() <= 2 {
										let t495 = core::mem::transmute::<R<1>, [u32; 8]>(x67);
										let mut t496 = [0u32; 8];
										let mut t497 = t494;
										while t497 != 0 {
											let j = t497.trailing_zeros() as usize;
											t497 &= t497 - 1;
											let t498 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t495[j]);
											t496[j] = t498;
										}
										t493 = core::mem::transmute::<[u32; 8], R<1>>(t496);
									} else {
										t493 = i13a2fef9f00fbee4(l, lid0, t492, x16, x67);
									}
									let t499: R<1> = R([vaddq_u32(x65[0], t493[0])]);
									x65 = R([vbslq_u32(t492[0], t499[0], x65[0])]);
									let t500: R<1>;
									let t501 = bits(&t492);
									if t501.count_ones() <= 2 {
										let t502 = core::mem::transmute::<R<1>, [u32; 8]>(x67);
										let mut t503 = [0u32; 8];
										let mut t504 = t501;
										while t504 != 0 {
											let j = t504.trailing_zeros() as usize;
											t504 &= t504 - 1;
											let t505 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t502[j]);
											t503[j] = t505;
										}
										t500 = core::mem::transmute::<[u32; 8], R<1>>(t503);
									} else {
										t500 = i13a2fef9f00fbee4(l, lid0, t492, x16, x67);
									}
									let t506: R<1> = R([t500[0]]);
									let t507 = x23 + cat_w(t506, Z1);
									x23 = R(core::array::from_fn(|r| vbslq_u32(t492[0], t507[r], x23[r])));
								}
							}
							let t508: R<1> = R([vandq_u32(t458[0], live[0])]);
							let t509 = x66;
							x66 = x66.wrapping_add(1u32);
						}
					}
					let t510: R<1> = R([vandq_u32(t417[0], live[0])]);
					let t511 = x60;
					x60 = x60.wrapping_add(1u32);
				}
				x68 = 0u32;
				let mut t512 = live;
				loop {
					let t513 = splat(if x68 < x20 { u32::MAX } else { 0 });
					t512 = R([vandq_u32(t512[0], t513[0])]);
					if !any(&t512) { break; }
					let mut t514 = Z1;
					let t515: R<1>;
					let t516 = bits(&t512);
					if t516.count_ones() <= 2 {
						let mut t517 = [0u32; 8];
						let mut t518 = t516;
						while t518 != 0 {
							let j = t518.trailing_zeros() as usize;
							t518 &= t518 - 1;
							let t519 = i7f6b59b2756d2234(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
							t517[j] = vgetq_lane_u32::<0>(t519[0]);
						}
						t515 = core::mem::transmute::<[u32; 8], R<1>>(t517);
					} else {
						t515 = i7f6b59b2756d2234(l, lid0, t512, x11, x14, x15, x68, x17, x18);
					}
					let t520 = splat(4294967295u32);
					let t521: R<1> = R([vcneq_u32(t515[0], t520[0])]);
					let t522: R<1> = R([vandq_u32(t512[0], t521[0])]);
					let mut t523: R<1> = t521;
					if any(&t522) {
						let t524: R<1>;
						let t525 = bits(&t522);
						if t525.count_ones() <= 2 {
							let mut t526 = [0u32; 8];
							let mut t527 = t525;
							while t527 != 0 {
								let j = t527.trailing_zeros() as usize;
								t527 &= t527 - 1;
								let t528 = i6e9d9b27f60f1712(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
								t526[j] = vgetq_lane_u32::<0>(t528[0]);
							}
							t524 = core::mem::transmute::<[u32; 8], R<1>>(t526);
						} else {
							t524 = i6e9d9b27f60f1712(l, lid0, t522, x11, x14, x15, x68, x17);
						}
						t523 = R([vbslq_u32(t522[0], t524[0], t523[0])]);
					}
					let t529: R<1> = R([vandq_u32(t512[0], t523[0])]);
					{
						let t530 = splat(1610612736u32);
						let t531: R<1> = R([vorrq_u32(t530[0], x27[0])]);
						let t532: R<1>;
						let t533 = bits(&t529);
						if t533.count_ones() <= 2 {
							let mut t534 = [0u32; 8];
							let mut t535 = t533;
							while t535 != 0 {
								let j = t535.trailing_zeros() as usize;
								t535 &= t535 - 1;
								let t536 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x68, 3u32);
								t534[j] = t536;
							}
							t532 = core::mem::transmute::<[u32; 8], R<1>>(t534);
						} else {
							let t537 = ida1ddee9d697f8f3(l, lid0, t529, x15, x68, 3u32);
							t532 = splat(t537);
						}
						let t538 = words1(t532);
						stj_u32(t529, t531, |j| (x15 as *mut u8).add(t538[j] as usize * 1));
						let t539 = x27;
						x27 = R([vsubq_u32(x27[0], t529[0])]);
					}
					let t540 = splat(x68);
					let t541 = t15.as_ptr();
					x70 = i683ac5461a033cb8(l, lid0, t512, arg0, x11, x12, x13, x14, t541, x15, x16, t540, x17, x18, &mut x69);
					let t542: R<1> = R([vceqq_u32(x70[0], t520[0])]);
					let t543: R<1> = R([vandq_u32(t512[0], t542[0])]);
					if any(&t543) {
						t514 = R([vorrq_u32(t514[0], t543[0])]);
					}
					let t544: R<1> = R([vbicq_u32(vandq_u32(t512[0], live[0]), t514[0])]);
					if any(&t544) {
						let t545: R<1>;
						let t546 = bits(&t544);
						if t546.count_ones() <= 2 {
							let t547 = core::mem::transmute::<R<1>, [u32; 8]>(x70);
							let mut t548 = [0u32; 8];
							let mut t549 = t546;
							while t549 != 0 {
								let j = t549.trailing_zeros() as usize;
								t549 &= t549 - 1;
								let t550 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t547[j]);
								t548[j] = t550;
							}
							t545 = core::mem::transmute::<[u32; 8], R<1>>(t548);
						} else {
							t545 = i2566268ce603d243(l, lid0, t544, x16, x70);
						}
						let t551 = splat(9u32);
						let t552: R<1> = R([vaddq_u32(x69[1][0], t551[0])]);
						let t553 = splat(8u32);
						let t554: R<1> = R([vmulq_u32(t553[0], t552[0])]);
						let t555: R<1> = R([vaddq_u32(t545[0], t554[0])]);
						let t556 = splat64(268435455i64 as u64);
						let t557 = words1(t555);
						stj_u64(t544, t556, |j| (x16 as *mut u8).add(t557[j] as usize * 1));
						let t558: R<1>;
						let t559 = bits(&t544);
						if t559.count_ones() <= 2 {
							let t560 = core::mem::transmute::<R<1>, [u32; 8]>(x70);
							let mut t561 = [0u32; 8];
							let mut t562 = t559;
							while t562 != 0 {
								let j = t562.trailing_zeros() as usize;
								t562 &= t562 - 1;
								let t563 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t560[j]);
								t561[j] = t563;
							}
							t558 = core::mem::transmute::<[u32; 8], R<1>>(t561);
						} else {
							t558 = i2566268ce603d243(l, lid0, t544, x16, x70);
						}
						let t564 = splat(10u32);
						let t565: R<1> = R([vaddq_u32(x69[1][0], t564[0])]);
						let t566: R<1> = R([vmulq_u32(t553[0], t565[0])]);
						let t567: R<1> = R([vaddq_u32(t558[0], t566[0])]);
						let t568 = words1(t567);
						stj_u64(t544, t556, |j| (x16 as *mut u8).add(t568[j] as usize * 1));
						let t569: R<1>;
						let t570 = bits(&t544);
						if t570.count_ones() <= 2 {
							let t571 = core::mem::transmute::<R<1>, [u32; 8]>(x70);
							let t572 = core::mem::transmute::<R<1>, [u32; 8]>(x69[1]);
							let mut t573 = [0u32; 8];
							let mut t574 = t570;
							while t574 != 0 {
								let j = t574.trailing_zeros() as usize;
								t574 &= t574 - 1;
								let t575 = ib7cd043709f96309(l, lid0, x16, t571[j], t572[j], x19);
								t573[j] = vgetq_lane_u32::<0>(t575[0]);
							}
							t569 = core::mem::transmute::<[u32; 8], R<1>>(t573);
						} else {
							t569 = i3c3d7e47dd371a0b(l, lid0, t544, x16, x70, x69[1], x19);
						}
						let t576: R<1> = R([vandq_u32(t544[0], t569[0])]);
						{
							let t577: R<1>;
							let t578 = bits(&t576);
							if t578.count_ones() <= 2 {
								let t579 = core::mem::transmute::<R<1>, [u32; 8]>(x70);
								let mut t580 = [0u32; 8];
								let mut t581 = t578;
								while t581 != 0 {
									let j = t581.trailing_zeros() as usize;
									t581 &= t581 - 1;
									let t582 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t579[j]);
									t580[j] = t582;
								}
								t577 = core::mem::transmute::<[u32; 8], R<1>>(t580);
							} else {
								t577 = i2566268ce603d243(l, lid0, t576, x16, x70);
							}
							let t583: R<1> = R([vaddq_u32(x69[1][0], t564[0])]);
							let t584: R<1> = R([vmulq_u32(t553[0], t583[0])]);
							let t585: R<1> = R([vaddq_u32(t577[0], t584[0])]);
							let t586 = cat_w(lo(x27), Z1);
							let t587 = words1(t585);
							stj_u64(t576, t586, |j| (x16 as *mut u8).add(t587[j] as usize * 1));
							let t588 = x27;
							x27 = R([vsubq_u32(x27[0], t576[0])]);
						}
					}
					let t589: R<1> = R([vandq_u32(t512[0], live[0])]);
					let t590 = x68;
					x68 = x68.wrapping_add(1u32);
				}
				let t591 = bits(&live);
				if t591 != 0 {
				    let j = 31 - t591.leading_zeros() as usize;
				    (x28.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x27)[j]);
				}
				x71 = 0u32;
				let mut t592 = live;
				loop {
					let t593 = splat(if x71 < 8u32 { u32::MAX } else { 0 });
					t592 = R([vandq_u32(t592[0], t593[0])]);
					if !any(&t592) { break; }
					let mut t594 = Z1;
					x72 = t11;
					x73 = 0u32;
					loop {
						if !(x73 < x20) { break; }
						let t595 = splat(x73);
						let t596 = t15.as_ptr();
						x75 = i683ac5461a033cb8(l, lid0, t592, arg0, x11, x12, x13, x14, t596, x15, x16, t595, x17, x18, &mut x74);
						let t597 = splat(4294967295u32);
						let t598: R<1> = R([vcneq_u32(x75[0], t597[0])]);
						let t599 = splat(x71);
						let t600: R<1> = R([vceqq_u32(x74[4][0], t599[0])]);
						let t601: R<1> = R([vandq_u32(t598[0], t600[0])]);
						let t602: R<1> = R([vandq_u32(t592[0], t601[0])]);
						if any(&t602) {
							let t603: R<1>;
							let t604 = bits(&t602);
							if t604.count_ones() <= 2 {
								let t605 = core::mem::transmute::<R<1>, [u32; 8]>(x75);
								let t606 = core::mem::transmute::<R<1>, [u32; 8]>(x74[1]);
								let mut t607 = [0u32; 8];
								let mut t608 = t604;
								while t608 != 0 {
									let j = t608.trailing_zeros() as usize;
									t608 &= t608 - 1;
									let t609 = i91c33df2c4002827(l, lid0, x16, t605[j], t606[j], x19);
									t607[j] = vgetq_lane_u32::<0>(t609[0]);
								}
								t603 = core::mem::transmute::<[u32; 8], R<1>>(t607);
							} else {
								t603 = id115d4bbcc87201c(l, lid0, t602, x16, x75, x74[1], x19);
							}
							let t610: R<1> = R([vaddq_u32(x72[0], t603[0])]);
							x72 = R([vbslq_u32(t602[0], t610[0], x72[0])]);
						}
						let t611: R<1>;
						let t612 = bits(&t592);
						if t612.count_ones() <= 2 {
							let mut t613 = [0u32; 8];
							let mut t614 = t612;
							while t614 != 0 {
								let j = t614.trailing_zeros() as usize;
								t614 &= t614 - 1;
								let t615 = i7f6b59b2756d2234(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
								t613[j] = vgetq_lane_u32::<0>(t615[0]);
							}
							t611 = core::mem::transmute::<[u32; 8], R<1>>(t613);
						} else {
							t611 = i7f6b59b2756d2234(l, lid0, t592, x11, x14, x15, x73, x17, x18);
						}
						let t616 = splat(x71);
						let t617: R<1> = R([vceqq_u32(t611[0], t616[0])]);
						let t618: R<1> = R([vandq_u32(t592[0], t617[0])]);
						let mut t619: R<1> = t617;
						if any(&t618) {
							let t620: R<1>;
							let t621 = bits(&t618);
							if t621.count_ones() <= 2 {
								let mut t622 = [0u32; 8];
								let mut t623 = t621;
								while t623 != 0 {
									let j = t623.trailing_zeros() as usize;
									t623 &= t623 - 1;
									let t624 = i6e9d9b27f60f1712(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17);
									t622[j] = vgetq_lane_u32::<0>(t624[0]);
								}
								t620 = core::mem::transmute::<[u32; 8], R<1>>(t622);
							} else {
								t620 = i6e9d9b27f60f1712(l, lid0, t618, x11, x14, x15, x73, x17);
							}
							let t625: R<1> = R([vmvnq_u32(t620[0])]);
							t619 = R([vbslq_u32(t618[0], t625[0], t619[0])]);
						}
						let t626: R<1> = R([vandq_u32(t592[0], t619[0])]);
						{
							let t627 = x72;
							x72 = R([vsubq_u32(x72[0], t626[0])]);
						}
						let t628: R<1> = R([vbicq_u32(t592[0], t619[0])]);
						if any(&t628) {
							let t629: R<1>;
							let t630 = bits(&t628);
							if t630.count_ones() <= 2 {
								let mut t631 = [0u32; 8];
								let mut t632 = t630;
								while t632 != 0 {
									let j = t632.trailing_zeros() as usize;
									t632 &= t632 - 1;
									let t633 = i9b6a291d6d0ac2a4(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
									t631[j] = vgetq_lane_u32::<0>(t633[0]);
								}
								t629 = core::mem::transmute::<[u32; 8], R<1>>(t631);
							} else {
								t629 = i9b6a291d6d0ac2a4(l, lid0, t628, x11, x14, x15, x73, x17, x18);
							}
							let t634 = splat(x71);
							let t635: R<1> = R([vceqq_u32(t629[0], t634[0])]);
							let t636: R<1> = R([vandq_u32(t628[0], t635[0])]);
							if any(&t636) {
								let t637 = i1724b5b0203db7ac(l, lid0, t636, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x73, x17, x18);
								let t638: R<1>;
								let t639 = bits(&t636);
								if t639.count_ones() <= 2 {
									let mut t640 = [0u32; 8];
									let mut t641 = t639;
									while t641 != 0 {
										let j = t641.trailing_zeros() as usize;
										t641 &= t641 - 1;
										let t642 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x73, 0u32);
										t640[j] = t642;
									}
									t638 = core::mem::transmute::<[u32; 8], R<1>>(t640);
								} else {
									let t643 = ida1ddee9d697f8f3(l, lid0, t636, x15, x73, 0u32);
									t638 = splat(t643);
								}
								let t644 = ix_on(t636, t638);
								let t645 = ld_u32(x15 as *const u8, t644, 1);
								let t646: R<1>;
								let t647 = bits(&t636);
								if t647.count_ones() <= 2 {
									let t648 = core::mem::transmute::<R<1>, [u32; 8]>(t645);
									let mut t649 = [0u32; 8];
									let mut t650 = t647;
									while t650 != 0 {
										let j = t650.trailing_zeros() as usize;
										t650 &= t650 - 1;
										let t651 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x11, t648[j], x17);
										t649[j] = t651;
									}
									t646 = core::mem::transmute::<[u32; 8], R<1>>(t649);
								} else {
									let t652 = splat64(x11 as usize as u64);
									let t653 = splat(x17);
									t646 = ibc0c30cbf3bd0e8e(l, lid0, t636, t652, t645, t653);
								}
								let t654: R<1>;
								let t655 = bits(&t636);
								if t655.count_ones() <= 2 {
									let t656 = core::mem::transmute::<R<1>, [u32; 8]>(t646);
									let mut t657 = [0u32; 8];
									let mut t658 = t655;
									while t658 != 0 {
										let j = t658.trailing_zeros() as usize;
										t658 &= t658 - 1;
										let t659 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t656[j]);
										t657[j] = t659;
									}
									t654 = core::mem::transmute::<[u32; 8], R<1>>(t657);
								} else {
									t654 = ifbdf1c5eaa55e07d(l, lid0, t636, x11, t646);
								}
								let t660: R<1>;
								let t661 = bits(&t636);
								if t661.count_ones() <= 2 {
									let t662 = core::mem::transmute::<R<1>, [u32; 8]>(t637);
									let t663 = core::mem::transmute::<R<1>, [u32; 8]>(t654);
									let mut t664 = [0u32; 8];
									let mut t665 = t661;
									while t665 != 0 {
										let j = t665.trailing_zeros() as usize;
										t665 &= t665 - 1;
										let t666 = i5ec7be106458a0a2(l, lid0, splat(u32::MAX), x16, x15, x73, t662[j], t663[j]);
										t664[j] = t666;
									}
									t660 = core::mem::transmute::<[u32; 8], R<1>>(t664);
								} else {
									t660 = i99996aed896a357e(l, lid0, t636, x16, x15, x73, t637, t654);
								}
								let t667: R<1> = R([vaddq_u32(x72[0], t660[0])]);
								x72 = R([vbslq_u32(t636[0], t667[0], x72[0])]);
							}
						}
						let t668 = x73;
						x73 = x73.wrapping_add(1u32);
					}
					let t669: R<1> = R([vceqq_u32(x72[0], t11[0])]);
					let t670: R<1> = R([vandq_u32(t592[0], t669[0])]);
					if any(&t670) {
						t594 = R([vorrq_u32(t594[0], t670[0])]);
					}
					let t671: R<1> = R([vbicq_u32(vandq_u32(t592[0], live[0]), t594[0])]);
					if any(&t671) {
						let t672: R<2>;
						let t673 = bits(&t671);
						if t673.count_ones() <= 2 {
							let mut t674 = [0u32; 16];
							let mut t675 = t673;
							while t675 != 0 {
								let j = t675.trailing_zeros() as usize;
								t675 &= t675 - 1;
								let t676: u32 = (arg1.wrapping_add((5u32.wrapping_add(x71) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t677 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t676);
								let t678: u64 = t677 as usize as u64;
								t674[j] = t678 as u32;
								t674[8 + j] = (t678 >> 32) as u32;
							}
							t672 = core::mem::transmute::<[u32; 16], R<2>>(t674);
						} else {
							let t679: u32 = (arg1.wrapping_add((5u32.wrapping_add(x71) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t680 = i23fa898e87babca6(l, lid0, t671, arg0, t679);
							t672 = splat64(t680 as usize as u64);
						}
						x76 = i5e3ec8b09dba24e5(l, lid0, t671, t672, x72);
						let t681 = splat(4294967295u32);
						let t682: R<1> = R([vceqq_u32(x76[0], t681[0])]);
						let mut t683 = Z1;
						let t684: R<1> = R([vandq_u32(t671[0], t682[0])]);
						let t685: R<1> = R([vbicq_u32(t671[0], t682[0])]);
						{
							let t686 = splat(268435455u32);
							t683 = R([vbslq_u32(t684[0], t686[0], t683[0])]);
						}
						{
							t683 = R([vbslq_u32(t685[0], x76[0], t683[0])]);
						}
						x77 = t683;
						x78 = 0u32;
						let mut t687 = t671;
						loop {
							let t688 = splat(if x78 < x20 { u32::MAX } else { 0 });
							t687 = R([vandq_u32(t687[0], t688[0])]);
							if !any(&t687) { break; }
							let mut t689 = Z1;
							let t690 = splat(x78);
							let t691 = t15.as_ptr();
							x80 = i683ac5461a033cb8(l, lid0, t687, arg0, x11, x12, x13, x14, t691, x15, x16, t690, x17, x18, &mut x79);
							let t692: R<1> = R([vcneq_u32(x80[0], t681[0])]);
							let t693: R<1> = R([vandq_u32(t687[0], t692[0])]);
							if any(&t693) {
								let t694 = splat(x71);
								let t695: R<1> = R([vceqq_u32(x79[4][0], t694[0])]);
								let mut t696 = Z1;
								let t697: R<1> = R([vandq_u32(t693[0], t695[0])]);
								let t698: R<1> = R([vbicq_u32(t693[0], t695[0])]);
								if any(&t697) {
									let t699: R<1>;
									let t700 = bits(&t697);
									if t700.count_ones() <= 2 {
										let t701 = core::mem::transmute::<R<1>, [u32; 8]>(x80);
										let t702 = core::mem::transmute::<R<1>, [u32; 8]>(x79[1]);
										let mut t703 = [0u32; 8];
										let mut t704 = t700;
										while t704 != 0 {
											let j = t704.trailing_zeros() as usize;
											t704 &= t704 - 1;
											let t705 = i91c33df2c4002827(l, lid0, x16, t701[j], t702[j], x19);
											t703[j] = vgetq_lane_u32::<0>(t705[0]);
										}
										t699 = core::mem::transmute::<[u32; 8], R<1>>(t703);
									} else {
										t699 = id115d4bbcc87201c(l, lid0, t697, x16, x80, x79[1], x19);
									}
									t696 = R([vbslq_u32(t697[0], t699[0], t696[0])]);
								}
								{
									t696 = R([vbslq_u32(t698[0], t11[0], t696[0])]);
								}
								x81 = t696;
								let t706: R<1> = R([vcgtq_u32(x81[0], t11[0])]);
								let t707: R<1> = R([vandq_u32(t693[0], t706[0])]);
								{
									let t708: R<1>;
									let t709 = bits(&t707);
									if t709.count_ones() <= 2 {
										let t710 = core::mem::transmute::<R<1>, [u32; 8]>(x80);
										let mut t711 = [0u32; 8];
										let mut t712 = t709;
										while t712 != 0 {
											let j = t712.trailing_zeros() as usize;
											t712 &= t712 - 1;
											let t713 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t710[j]);
											t711[j] = t713;
										}
										t708 = core::mem::transmute::<[u32; 8], R<1>>(t711);
									} else {
										t708 = i2566268ce603d243(l, lid0, t707, x16, x80);
									}
									let t714 = splat(9u32);
									let t715: R<1> = R([vaddq_u32(x79[1][0], t714[0])]);
									let t716 = splat(8u32);
									let t717: R<1> = R([vmulq_u32(t716[0], t715[0])]);
									let t718: R<1> = R([vaddq_u32(t708[0], t717[0])]);
									let t719 = cat_w(lo(x77), Z1);
									let t720 = words1(t718);
									stj_u64(t707, t719, |j| (x16 as *mut u8).add(t720[j] as usize * 1));
									let t721 = splat(268435455u32);
									let t722: R<1> = R([vcneq_u32(x77[0], t721[0])]);
									let t723: R<1> = R([vandq_u32(t707[0], t722[0])]);
									{
										let t724: R<1> = R([vaddq_u32(x77[0], x81[0])]);
										x77 = R([vbslq_u32(t723[0], t724[0], x77[0])]);
										let t725: R<1> = R([x81[0]]);
										let t726 = x23 + cat_w(t725, Z1);
										x23 = R(core::array::from_fn(|r| vbslq_u32(t723[0], t726[r], x23[r])));
									}
								}
								t689 = R([vorrq_u32(t689[0], t693[0])]);
							}
							let t727: R<1> = R([vbicq_u32(vandq_u32(t687[0], live[0]), t689[0])]);
							if any(&t727) {
								let t728: R<1>;
								let t729 = bits(&t727);
								if t729.count_ones() <= 2 {
									let mut t730 = [0u32; 8];
									let mut t731 = t729;
									while t731 != 0 {
										let j = t731.trailing_zeros() as usize;
										t731 &= t731 - 1;
										let t732 = i9b6a291d6d0ac2a4(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
										t730[j] = vgetq_lane_u32::<0>(t732[0]);
									}
									t728 = core::mem::transmute::<[u32; 8], R<1>>(t730);
								} else {
									t728 = i9b6a291d6d0ac2a4(l, lid0, t727, x11, x14, x15, x78, x17, x18);
								}
								let t733 = splat(x71);
								let t734: R<1> = R([vceqq_u32(t728[0], t733[0])]);
								let mut t735 = Z1;
								let t736: R<1> = R([vandq_u32(t727[0], t734[0])]);
								let t737: R<1> = R([vbicq_u32(t727[0], t734[0])]);
								if any(&t736) {
									let t738 = i1724b5b0203db7ac(l, lid0, t736, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x78, x17, x18);
									let t739: R<1>;
									let t740 = bits(&t736);
									if t740.count_ones() <= 2 {
										let mut t741 = [0u32; 8];
										let mut t742 = t740;
										while t742 != 0 {
											let j = t742.trailing_zeros() as usize;
											t742 &= t742 - 1;
											let t743 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x78, 0u32);
											t741[j] = t743;
										}
										t739 = core::mem::transmute::<[u32; 8], R<1>>(t741);
									} else {
										let t744 = ida1ddee9d697f8f3(l, lid0, t736, x15, x78, 0u32);
										t739 = splat(t744);
									}
									let t745 = ix_on(t736, t739);
									let t746 = ld_u32(x15 as *const u8, t745, 1);
									let t747: R<1>;
									let t748 = bits(&t736);
									if t748.count_ones() <= 2 {
										let t749 = core::mem::transmute::<R<1>, [u32; 8]>(t746);
										let mut t750 = [0u32; 8];
										let mut t751 = t748;
										while t751 != 0 {
											let j = t751.trailing_zeros() as usize;
											t751 &= t751 - 1;
											let t752 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x11, t749[j], x17);
											t750[j] = t752;
										}
										t747 = core::mem::transmute::<[u32; 8], R<1>>(t750);
									} else {
										let t753 = splat64(x11 as usize as u64);
										let t754 = splat(x17);
										t747 = ibc0c30cbf3bd0e8e(l, lid0, t736, t753, t746, t754);
									}
									let t755: R<1>;
									let t756 = bits(&t736);
									if t756.count_ones() <= 2 {
										let t757 = core::mem::transmute::<R<1>, [u32; 8]>(t747);
										let mut t758 = [0u32; 8];
										let mut t759 = t756;
										while t759 != 0 {
											let j = t759.trailing_zeros() as usize;
											t759 &= t759 - 1;
											let t760 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t757[j]);
											t758[j] = t760;
										}
										t755 = core::mem::transmute::<[u32; 8], R<1>>(t758);
									} else {
										t755 = ifbdf1c5eaa55e07d(l, lid0, t736, x11, t747);
									}
									let t761: R<1>;
									let t762 = bits(&t736);
									if t762.count_ones() <= 2 {
										let t763 = core::mem::transmute::<R<1>, [u32; 8]>(t738);
										let t764 = core::mem::transmute::<R<1>, [u32; 8]>(t755);
										let mut t765 = [0u32; 8];
										let mut t766 = t762;
										while t766 != 0 {
											let j = t766.trailing_zeros() as usize;
											t766 &= t766 - 1;
											let t767 = i5ec7be106458a0a2(l, lid0, splat(u32::MAX), x16, x15, x78, t763[j], t764[j]);
											t765[j] = t767;
										}
										t761 = core::mem::transmute::<[u32; 8], R<1>>(t765);
									} else {
										t761 = i99996aed896a357e(l, lid0, t736, x16, x15, x78, t738, t755);
									}
									t735 = R([vbslq_u32(t736[0], t761[0], t735[0])]);
								}
								{
									t735 = R([vbslq_u32(t737[0], t11[0], t735[0])]);
								}
								x82 = t735;
								let t768: R<1> = R([vcgtq_u32(x82[0], t11[0])]);
								let t769: R<1> = R([vandq_u32(t727[0], t768[0])]);
								if any(&t769) {
									let t770 = splat(1610612736u32);
									let t771: R<1> = R([vorrq_u32(t770[0], x77[0])]);
									let t772: R<1>;
									let t773 = bits(&t769);
									if t773.count_ones() <= 2 {
										let mut t774 = [0u32; 8];
										let mut t775 = t773;
										while t775 != 0 {
											let j = t775.trailing_zeros() as usize;
											t775 &= t775 - 1;
											let t776 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x78, 3u32);
											t774[j] = t776;
										}
										t772 = core::mem::transmute::<[u32; 8], R<1>>(t774);
									} else {
										let t777 = ida1ddee9d697f8f3(l, lid0, t769, x15, x78, 3u32);
										t772 = splat(t777);
									}
									let t778 = words1(t772);
									stj_u32(t769, t771, |j| (x15 as *mut u8).add(t778[j] as usize * 1));
									let t779 = splat(268435455u32);
									let t780: R<1> = R([vcneq_u32(x77[0], t779[0])]);
									let t781: R<1> = R([vandq_u32(t769[0], t780[0])]);
									{
										let t782: R<1> = R([vaddq_u32(x77[0], x82[0])]);
										x77 = R([vbslq_u32(t781[0], t782[0], x77[0])]);
										let t783: R<1> = R([x82[0]]);
										let t784 = x23 + cat_w(t783, Z1);
										x23 = R(core::array::from_fn(|r| vbslq_u32(t781[0], t784[r], x23[r])));
									}
									t689 = R([vorrq_u32(t689[0], t769[0])]);
								}
								let t785: R<1> = R([vbicq_u32(vandq_u32(t727[0], live[0]), t689[0])]);
								if any(&t785) {
									let t786: R<1>;
									let t787 = bits(&t785);
									if t787.count_ones() <= 2 {
										let mut t788 = [0u32; 8];
										let mut t789 = t787;
										while t789 != 0 {
											let j = t789.trailing_zeros() as usize;
											t789 &= t789 - 1;
											let t790 = i7f6b59b2756d2234(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
											t788[j] = vgetq_lane_u32::<0>(t790[0]);
										}
										t786 = core::mem::transmute::<[u32; 8], R<1>>(t788);
									} else {
										t786 = i7f6b59b2756d2234(l, lid0, t785, x11, x14, x15, x78, x17, x18);
									}
									let t791 = splat(x71);
									let t792: R<1> = R([vcneq_u32(t786[0], t791[0])]);
									let t793: R<1> = R([vbicq_u32(t785[0], t792[0])]);
									let mut t794: R<1> = t792;
									if any(&t793) {
										let t795: R<1>;
										let t796 = bits(&t793);
										if t796.count_ones() <= 2 {
											let mut t797 = [0u32; 8];
											let mut t798 = t796;
											while t798 != 0 {
												let j = t798.trailing_zeros() as usize;
												t798 &= t798 - 1;
												let t799 = i6e9d9b27f60f1712(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17);
												t797[j] = vgetq_lane_u32::<0>(t799[0]);
											}
											t795 = core::mem::transmute::<[u32; 8], R<1>>(t797);
										} else {
											t795 = i6e9d9b27f60f1712(l, lid0, t793, x11, x14, x15, x78, x17);
										}
										t794 = R([vbslq_u32(t793[0], t795[0], t794[0])]);
									}
									let t800: R<1> = R([vandq_u32(t785[0], t794[0])]);
									if any(&t800) {
										t689 = R([vorrq_u32(t689[0], t800[0])]);
									}
									let t801: R<1> = R([vbicq_u32(vandq_u32(t785[0], live[0]), t689[0])]);
									if any(&t801) {
										let t802 = splat(1610612736u32);
										let t803: R<1> = R([vorrq_u32(t802[0], x77[0])]);
										let t804: R<1>;
										let t805 = bits(&t801);
										if t805.count_ones() <= 2 {
											let mut t806 = [0u32; 8];
											let mut t807 = t805;
											while t807 != 0 {
												let j = t807.trailing_zeros() as usize;
												t807 &= t807 - 1;
												let t808 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x78, 3u32);
												t806[j] = t808;
											}
											t804 = core::mem::transmute::<[u32; 8], R<1>>(t806);
										} else {
											let t809 = ida1ddee9d697f8f3(l, lid0, t801, x15, x78, 3u32);
											t804 = splat(t809);
										}
										let t810 = words1(t804);
										stj_u32(t801, t803, |j| (x15 as *mut u8).add(t810[j] as usize * 1));
										let t811 = splat(268435455u32);
										let t812: R<1> = R([vcneq_u32(x77[0], t811[0])]);
										let t813: R<1> = R([vandq_u32(t801[0], t812[0])]);
										{
											let t814 = x77;
											x77 = R([vsubq_u32(x77[0], t813[0])]);
											let t815 = x23 + splat64(1u64);
											let t816 = x23;
											x23 = R(core::array::from_fn(|r| vbslq_u32(t813[0], t815[r], x23[r])));
										}
									}
								}
							}
							let t817: R<1> = R([vandq_u32(t687[0], live[0])]);
							let t818 = x78;
							x78 = x78.wrapping_add(1u32);
						}
					}
					let t819: R<1> = R([vandq_u32(t592[0], live[0])]);
					let t820 = x71;
					x71 = x71.wrapping_add(1u32);
				}
				let t821 = splat64((x28.wrapping_add(344usize) as *const u64).read_unaligned()) + x23;
				let t822 = core::mem::transmute::<R<2>, [u32; 16]>(t821);
				let t823 = bits(&live);
				if t823 != 0 { let j = 31 - t823.leading_zeros() as usize; (x28.wrapping_add(344usize) as *mut u64).write_unaligned((t822[8 + j] as u64) << 32 | t822[j] as u64); }
			}
		}
	}
}


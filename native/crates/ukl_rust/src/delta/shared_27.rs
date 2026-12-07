//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_shape`.
pub(super) unsafe fn i7dc01fc12c0c341b(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z2; 11];
	let [mut x8, mut x11, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	x4 = t0;
	x5 = *((*x0)[34].as_mut_ptr().add(1 * 2) as *mut R<2>);
	let mut t1 = live;
	let mut t2 = Z2;
	loop {
		let t3 = Z2;
		let t4 = cgt_r(x5, t3);
		t1 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t1[r], t2[r]), t4[r])));
		if !any(&t1) { break; }
		let mut t5 = Z2;
		let t6: R<2>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = words2(*((*x0)[34].as_mut_ptr().add(0 * 2) as *mut R<2>));
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), t8[j]);
				t9[j] = t11;
			}
			t6 = regs2(t9);
		} else {
			t6 = icec6dbe57a59c12f(l, lid0, t1, *((*x0)[34].as_mut_ptr().add(0 * 2) as *mut R<2>));
		}
		let t12: R<2>;
		let t13 = bits(&t1);
		if t13.count_ones() <= 2 {
			let t14 = words4((*x0)[33]);
			let t15 = words2(*((*x0)[34].as_mut_ptr().add(0 * 2) as *mut R<2>));
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i73aee4535311dec9(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i6020f57824623ad6(l, lid0, t1, (*x0)[33], *((*x0)[34].as_mut_ptr().add(0 * 2) as *mut R<2>));
		}
		let t19 = splat(36u32);
		let t20 = t19 * t12;
		let t21 = t6 + t20;
		let t22 = splat(1u32);
		let t23 = x5 - t22;
		let t24 = splat(2u32);
		let t25 = t24 * t23;
		let t26 = t25 + t3;
		let t27 = splat(4u32);
		let t28 = t27 * t26;
		let t29 = t21 + t28;
		let t30: R<2> = lo(t29);
		let t31 = (*x0)[33] + cat_w(t30, Z2);
		let t32 = lda_u32(t31, t1);
		let t33 = cne_r(t32, *((*x0)[35].as_mut_ptr().add(0 * 2) as *mut R<2>));
		let t34 = t1 & t33;
		if any(&t34) {
			t2 = t2 | t34;
		}
		let t35: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t1[r], live[r]), t2[r]), t5[r])));
		if any(&t35) {
			let t36: R<2>;
			let t37 = bits(&t35);
			if t37.count_ones() <= 2 {
				let t38 = words2(*((*x0)[34].as_mut_ptr().add(0 * 2) as *mut R<2>));
				let mut t39 = [0u32; 8];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), t38[j]);
					t39[j] = t41;
				}
				t36 = regs2(t39);
			} else {
				t36 = icec6dbe57a59c12f(l, lid0, t35, *((*x0)[34].as_mut_ptr().add(0 * 2) as *mut R<2>));
			}
			let t42: R<2>;
			let t43 = bits(&t35);
			if t43.count_ones() <= 2 {
				let t44 = words4((*x0)[33]);
				let t45 = words2(*((*x0)[34].as_mut_ptr().add(0 * 2) as *mut R<2>));
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i73aee4535311dec9(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j]);
					t46[j] = t48;
				}
				t42 = regs2(t46);
			} else {
				t42 = i6020f57824623ad6(l, lid0, t35, (*x0)[33], *((*x0)[34].as_mut_ptr().add(0 * 2) as *mut R<2>));
			}
			let t49 = t19 * t42;
			let t50 = t36 + t49;
			let t51 = x5 - t22;
			let t52 = t24 * t51;
			let t53 = t52 + t22;
			let t54 = t27 * t53;
			let t55 = t50 + t54;
			let t56: R<2> = lo(t55);
			let t57 = (*x0)[33] + cat_w(t56, Z2);
			x6 = lda_u32(t57, t35);
			let t58 = i569a3f4a0b351370(l, lid0, t35, &mut (*x0), x6);
			let t59 = t35 & t58;
			if any(&t59) {
				t5 = t5 | t59;
			}
			let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t35[r], live[r]), t2[r]), t5[r])));
			if any(&t60) {
				let t61 = i99a4191c8c8b927e(l, lid0, t60, &mut (*x0), x6);
				let t62 = splat(21u32);
				let t63 = ceq_r(t61, t62);
				let t64 = t60 & t63;
				{
					x4 = bsl_r(t64, x6, x4);
				}
				t2 = t2 | t60;
			}
		}
		let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t2[r])));
		let t66 = x5;
		x5 = x5 + t65;
	}
	let t67 = ceq_r(x4, t0);
	let mut t68 = Z2;
	let t69 = live & t67;
	let t70 = live & !t67;
	{
		t68 = bsl_r(t69, t0, t68);
	}
	if any(&t70) {
		let t71 = i860bfbfeb8515542(l, lid0, t70, &mut (*x0), x4, 26u32);
		t68 = bsl_r(t70, t71, t68);
	}
	x7 = t68;
	let t72 = ceq_r(x7, t0);
	let t73 = live & t72;
	if any(&t73) {
		let mut t74 = t73;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t74, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t75 = splat(14u32);
			res = bsl_r(t74, t75, res);
			live = live & !t74;
			t74 = t74 & live;
			if any(&t74) {
				let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t74 = t74 & t76;
			}
			if !any(&t74) { break; }
		}
	}
	if any(&live) {
		let mut t77 = live;
		loop {
			x9 = i84d31ea10e7221d1(l, lid0, t77, &mut (*x0), x7, &mut x8, &mut (*x3));
			let t78 = cne_r(x9, t0);
			let t79 = t77 & t78;
			{
				res = bsl_r(t79, x9, res);
				live = live & !t79;
			}
			t77 = t77 & live;
			if any(&t77) {
				let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t77 = t77 & t80;
			}
			if !any(&t77) { break; }
		}
		if any(&live) {
			let t81 = Z2;
			x10 = t81;
			let t82 = splat64(0i64 as u64);
			x11 = t82;
			x12 = t82;
			x13 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x2);
			let mut t83 = live;
			loop {
				let t84 = cne_r(x13, t0);
				t83 = t83 & t84;
				if !any(&t83) { break; }
				let mut t85 = Z2;
				let t86 = i316d2a12fcf9c57d(l, lid0, t83, &mut (*x0), x13);
				let t87 = !t86;
				let t88 = t83 & !t87;
				let mut t89: R<2> = t87;
				if any(&t88) {
					let t90 = i79663a4cc72b7b73(l, lid0, t88, &mut (*x0), x13);
					let t91 = splat(12u32);
					let t92 = cne_r(t90, t91);
					t89 = bsl_r(t88, t92, t89);
				}
				let t93 = t83 & t89;
				if any(&t93) {
					t85 = t85 | t93;
				}
				let t94: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t83[r], live[r]), t85[r])));
				if any(&t94) {
					let t95 = i99a4191c8c8b927e(l, lid0, t94, &mut (*x0), x13);
					let t96 = splat(41u32);
					let t97 = cne_r(t95, t96);
					let t98 = t94 & t97;
					if any(&t98) {
						let mut t99 = t98;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t99, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t100 = splat(15u32);
							res = bsl_r(t99, t100, res);
							live = live & !t99;
							t99 = t99 & live;
							if any(&t99) {
								let t101 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t99 = t99 & t101;
							}
							if !any(&t99) { break; }
						}
					}
					let t102: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t85[r])));
					if any(&t102) {
						let t103 = ceq_r(x10, t81);
						let t104 = t102 & t103;
						{
							let t105 = ide7203f96e6b3b64(l, lid0, t104, &mut (*x0), x13);
							x11 = bsl_w(t104, t105, x11);
						}
						let t106 = splat(1u32);
						let t107 = ceq_r(x10, t106);
						let t108 = t102 & t107;
						{
							let t109 = ide7203f96e6b3b64(l, lid0, t108, &mut (*x0), x13);
							x12 = bsl_w(t108, t109, x12);
						}
						let t110 = x10;
						x10 = x10 - t102;
					}
				}
				let t111 = t83 & live;
				let t112 = i9c7fe64791786153(l, lid0, t111, &mut (*x0), x2, x13);
				x13 = bsl_r(t111, t112, x13);
				t83 = t83 & live;
			}
			if any(&live) {
				let t113 = eq64(x12, (*x0)[29]);
				let t114 = ne64((*x0)[29], splat64(0i64 as u64));
				let t115 = t113 & t114;
				let t116 = splat(3u32);
				let t117 = ceq_r(x10, t116);
				x14 = t115 & t117;
				let t118 = eq64(x12, (*x0)[30]);
				let t119 = ne64((*x0)[30], splat64(0i64 as u64));
				x15 = t118 & t119;
				let t120 = clt_r(x10, t116);
				let t121 = x14 | x15;
				let t122 = !t121;
				let t123 = t120 | t122;
				let t124 = live & t123;
				if any(&t124) {
					let mut t125 = t124;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t125, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t126 = splat(15u32);
						res = bsl_r(t125, t126, res);
						live = live & !t125;
						t125 = t125 & live;
						if any(&t125) {
							let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t125 = t125 & t127;
						}
						if !any(&t125) { break; }
					}
				}
				if any(&live) {
					x16 = bsl_r(live, t81, x16);
					let t128 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x2);
					x17 = bsl_r(live, t128, x17);
					let mut t129 = live;
					loop {
						let t130 = cne_r(x17, t0);
						t129 = t129 & t130;
						if !any(&t129) { break; }
						let mut t131 = Z2;
						let t132 = i316d2a12fcf9c57d(l, lid0, t129, &mut (*x0), x17);
						let t133 = !t132;
						let t134 = t129 & !t133;
						let mut t135: R<2> = t133;
						if any(&t134) {
							let t136 = i79663a4cc72b7b73(l, lid0, t134, &mut (*x0), x17);
							let t137 = splat(12u32);
							let t138 = cne_r(t136, t137);
							t135 = bsl_r(t134, t138, t135);
						}
						let t139 = t129 & t135;
						if any(&t139) {
							t131 = t131 | t139;
						}
						let t140: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t129[r], live[r]), t131[r])));
						if any(&t140) {
							let t141 = splat(2u32);
							let t142 = cge_r(x16, t141);
							let t143 = t140 & t142;
							if any(&t143) {
								let t144 = ide7203f96e6b3b64(l, lid0, t143, &mut (*x0), x17);
								let t145 = cat_w(lo(x2), Z2);
								i291dc1c62342b9aa(l, lid0, t143, x1b, x1i, 8u32, (*x0)[22], x8, x11, x12, t144, t145);
							}
							let t146 = x16;
							x16 = x16 - t140;
						}
						let t147 = t129 & live;
						let t148 = i9c7fe64791786153(l, lid0, t147, &mut (*x0), x2, x17);
						x17 = bsl_r(t147, t148, x17);
					}
					res = bsl_r(live, t0, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `atoms_set`.
#[inline]
pub(super) unsafe fn i7dda15b2e283c783(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `consolidate_encplan_items_inner`.
pub(super) unsafe fn i7dfae6501fa9582a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i45e4d7c979133a5b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i45e4d7c979133a5b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_nodes`.
#[inline]
pub(super) unsafe fn i7e1e5d25ad7f6620(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: *const u8 = t1.wrapping_add((x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned() as usize);
	res = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), t2, 24u64);
	return res;
}

/// `i128_lt`.
pub(super) unsafe fn i7e223387545d92bf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> bool {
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

/// `i128_sub`.
pub(super) unsafe fn i7e40a0e4af61aa62(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let [mut x2_0, mut x2_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 16);
	x2_0 = t2 - t5;
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 16);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 16);
	let t10 = t7 - t9;
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b as *const u8, t11, 16);
	let t13 = ix_on(live, t3);
	let t14 = ld_u64(x1b as *const u8, t13, 16);
	let t15 = lt64(t12, t14);
	let mut t16 = Z2;
	let t17 = live & t15;
	let t18 = live & !t15;
	{
		let t19 = splat(1u32);
		t16 = bsl_r(t17, t19, t16);
	}
	{
		let t20 = Z2;
		t16 = bsl_r(t18, t20, t16);
	}
	let t21: R<2> = lo(t16);
	x2_8 = t10 - cat_w(t21, Z2);
	let mut t22 = [[0u8; 16]; 8];
	let t23 = words4(x2_0);
	let t24 = words4(x2_8);
	for j in 0..8 { (t22[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t23[8 + j] as u64) << 32 | t23[j] as u64); (t22[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `choice_bytes`.
pub(super) unsafe fn i7e41c95dae8e91a7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u64 {
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u64 = (x0.wrapping_add(48usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0: u64;
	if ((a0) == (0u32)) {
		t0 = 0u64;
	} else {
		t0 = 8u64.wrapping_mul(a1.wrapping_add(a2));
	}
	res = t0;
	return res;
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i7e4fbc0894b0a7a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	let t0 = iec06a9e3618a3b3a(l, lid0, live, x0, x1, x2);
	res = i6f40dc79b0e1cf37(l, lid0, live, t0, x3 & 268435455u32, x4);
	return res;
}

/// `key_cols`.
pub(super) unsafe fn i7e57535812a06708(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x2 = splat64(0u64);
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words4(x0);
				let mut x0_j: *const u8 = ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8;
				let t4 = words2(x1);
				let mut x1_j: u32 = t4[j];
				let t5 = words4(x2);
				let mut x2_j: u64 = (t5[8 + j] as u64) << 32 | t5[j] as u64;
				let mut x3_j: u32 = x3;
				loop {
					if !(x3_j < x1_j) { break; }
					x2_j = x2_j | ((x0_j.wrapping_add((48u32.wrapping_add(x3_j) as u64) as usize) as *const u8).read_unaligned() as u64).wrapping_shl((4u32.wrapping_mul(x3_j) as u64) as u32);
					let t6 = x3_j;
					x3_j = x3_j.wrapping_add(1u32);
				}
				let mut t7 = words4(x2);
				t7[j] = x2_j as u32;
				t7[8 + j] = (x2_j as u64 >> 32) as u32;
				x2 = regs4(t7);
			}
			break;
		}
		let t8 = splat(x3);
		let t9 = clt_r(t8, x1);
		t0 = t0 & t9;
		if !any(&t0) { break; }
		let t10 = x0 + splat64(48u32.wrapping_add(x3) as u64);
		let t11 = lda_u8(t10, t0);
		let t12: R<2> = lo(t11);
		let t13 = shl64(cat_w(t12, Z2), (4u32.wrapping_mul(x3) as u64) as u32);
		let t14 = x2 | t13;
		x2 = bsl_w(t0, t14, x2);
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `replace_rows_header_items_n`.
#[inline]
pub(super) unsafe fn i7e8ae8518216e1b7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_ends_here`.
pub(super) unsafe fn i7e971682b1fe31dd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x3);
	let t8 = iff65a2ae1240dfca(l, lid0, live, t6, t5, t7);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i57573a10148c7564(l, lid0, live, t9, t8);
	res = i9bf1d2051ef4eca5(l, lid0, live, t10);
	return res;
}

/// `wv_ezero`.
pub(super) unsafe fn i7eb460d1b3f7a4bf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = icbe997ebadc373c4(l, lid0, live, t2, x1);
	let t4 = splat(1u32);
	x2 = t3 - t4;
	let t5 = i2a6e4b0d30a15954(l, lid0, live, x0b, x0i, x1, x2);
	let t6 = !t5;
	let t7 = live & !t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9 = ic90b92861c665381(l, lid0, t7, x0b, x0i, x1, x2);
		let t10 = eq64(t9, splat64(0i64 as u64));
		t8 = bsl_r(t7, t10, t8);
	}
	res = t8;
	return res;
}

/// `tot_a`.
pub(super) unsafe fn i7ec964a92e5c1526(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t3, 192);
	let t5 = x1 * t4;
	let t6 = t5 + x2;
	let t7 = splat(6u32);
	let t8 = t6 * t7;
	let t9 = t8 + x3;
	let t10 = splat(128u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `probe_id`.
#[inline]
pub(super) unsafe fn i7edaf2175777dc02(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn i7ee35b1b067c6292(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(328u32);
	let t3 = t2 + t1;
	res = cat_w(lo(t3), Z2);
	return res;
}

/// `wv_xhash`.
pub(super) unsafe fn i7ee470bf7248ab52(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x11 = Z2;
	let mut x13 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2654435769u32);
	x11 = t0 ^ x10;
	x12 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x12);
		let t3 = clt_r(t2, x9);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = splat(x12);
		x13 = idac7af308089433b(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t4);
		let t5: R<2> = lo(x13);
		let t6 = x11 ^ t5;
		let t7 = splat(2246822519u32);
		let t8 = t6 * t7;
		x11 = bsl_r(t1, t8, x11);
		let t9 = shr64(x13, 32u64 as u32);
		let t10: R<2> = lo(t9);
		let t11 = x11 ^ t10;
		let t12 = splat(3266489917u32);
		let t13 = t11 * t12;
		x11 = bsl_r(t1, t13, x11);
		let t14 = t1 & live;
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x11[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x11 ^ t16;
	return res;
}

/// `house_probe_inner`.
pub(super) unsafe fn i7f0b5e1a746f7202(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z2; 6];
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
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = i1985c62cc6a5e372(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x16);
	let t15 = Z2;
	x20 = t15;
	x21 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18 = clt_r(t16, t17);
		if !all(&t18) { break; }
		let t19 = i931c33643c0449ed(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z2;
		let t21 = !t19;
		{
			let t22 = splat(1u32);
			t20 = bsl_r(t19, t22, t20);
		}
		{
			t20 = bsl_r(t21, t15, t20);
		}
		x20 = x20 + t20;
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26 = clt_r(t24, t25);
		t23 = t23 & t26;
		if !any(&t23) { break; }
		let t27 = i931c33643c0449ed(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z2;
		let t29 = t23 & t27;
		let t30 = t23 & !t27;
		{
			let t31 = splat(1u32);
			t28 = bsl_r(t29, t31, t28);
		}
		{
			t28 = bsl_r(t30, t15, t28);
		}
		let t32 = x20 + t28;
		x20 = bsl_r(t23, t32, x20);
		let t33 = t23 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36 = ceq_r(t35, t15);
		let t37 = live & t36;
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = ifdd8b38b53c3bef1(l, lid0, t37, t38, x20);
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
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43 = clt_r(t41, t42);
		let mut t44: R<2> = t43;
		if any(&t43) {
			let t45 = i931c33643c0449ed(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = bsl_r(t43, t45, t44);
		}
		let mut t46 = Z2;
		let t47 = !t44;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t44, t48, t46);
		}
		{
			t46 = bsl_r(t47, t15, t46);
		}
		x27 = t46;
		let t49 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51 = cne_r(x27, t15);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53 = t51 & t52;
		if any(&t53) {
			let t54 = splat(x23);
			let t55 = t54 + x24;
			x29 = t55 + x28_0;
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<4>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = regs4(t58);
				} else {
					t56 = ia800141171dd07c5(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = words2(x29);
					let t64 = words4(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					let t67 = splat(x30);
					i7c9459bd73b0d288(l, lid0, t53, t66, x29, t67, t56);
				}
				let t68 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t69: R<4>;
				let t70 = bits(&t53);
				if t70.count_ones() <= 2 {
					let mut t71 = [0u32; 16];
					let mut t72 = t70;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[8 + j] = (t74 >> 32) as u32;
					}
					t69 = regs4(t71);
				} else {
					let t75 = splat64(x16 as usize as u64);
					let t76 = splat(x31);
					t69 = i1c5ec8f209decd30(l, lid0, t53, t75, t41, t76);
				}
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = words2(x29);
					let t79 = words4(t69);
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x18, t78[j], 4u32.wrapping_add(x31), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64);
					}
				} else {
					let t81 = splat64(x18 as usize as u64);
					let t82 = splat(4u32.wrapping_add(x31));
					i7c9459bd73b0d288(l, lid0, t53, t81, x29, t82, t69);
				}
				let t83 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t84 = splat64(x18 as usize as u64);
			let t85 = splat(1i32 as u32);
			ifdb3816370b19eb4(l, lid0, t53, t84, x29, t85);
		}
		if (((x26) as u64 + 7) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 7) < ((x19) as u64) {
			let t86 = cne_r(x27, t15);
			let t87 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t88 = t86 & t87;
			let mut t89 = Z2;
			let t90 = !t88;
			{
				let t91 = splat(1u32);
				t89 = bsl_r(t88, t91, t89);
			}
			{
				t89 = bsl_r(t90, t15, t89);
			}
			let t92: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
			let t93 = words2(t92);
			stjf_u32(t89, |j| (x17 as *mut u8).add(t93[j] as usize * 1));
		} else {
			let t94 = splat(x19);
			let t95 = clt_r(t41, t94);
			let t96 = live & t95;
			{
				let t97 = cne_r(x27, t15);
				let t98 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t99 = t97 & t98;
				let mut t100 = Z2;
				let t101 = t96 & t99;
				let t102 = t96 & !t99;
				{
					let t103 = splat(1u32);
					t100 = bsl_r(t101, t103, t100);
				}
				{
					t100 = bsl_r(t102, t15, t100);
				}
				let t104: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
				let t105 = words2(t104);
				stj_u32(t96, t100, |j| (x17 as *mut u8).add(t105[j] as usize * 1));
			}
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `text_next`.
pub(super) unsafe fn i7f1a38ec8da207b9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = Z2;
		return res;
	}
	let t3 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t4 = splat(1u32);
	let t5 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t4;
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	let t6 = ix_on(live, t3);
	x3 = ld_u8(a1 as *const u8, t6, 1);
	let t7 = splat(92u32);
	let t8 = cne_r(x3, t7);
	let t9: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t8[r])));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = splat(128u32);
		let t12 = clt_r(x3, t11);
		let mut t13 = Z2;
		let t14 = live & t12;
		let t15 = live & !t12;
		{
			t13 = bsl_r(t14, t4, t13);
		}
		{
			let t16 = splat(224u32);
			let t17 = clt_r(x3, t16);
			let mut t18 = Z2;
			let t19 = t15 & t17;
			let t20 = t15 & !t17;
			{
				let t21 = splat(2u32);
				t18 = bsl_r(t19, t21, t18);
			}
			{
				let t22 = splat(240u32);
				let t23 = clt_r(x3, t22);
				let mut t24 = Z2;
				let t25 = t20 & t23;
				let t26 = t20 & !t23;
				{
					let t27 = splat(3u32);
					t24 = bsl_r(t25, t27, t24);
				}
				{
					let t28 = splat(4u32);
					t24 = bsl_r(t26, t28, t24);
				}
				t18 = bsl_r(t20, t24, t18);
			}
			t13 = bsl_r(t15, t18, t13);
		}
		x4 = t13;
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
		x5 = 1u32;
		loop {
			let t29 = splat(x5);
			let t30 = clt_r(t29, x4);
			let t31 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
			let t32 = t30 & t31;
			let t33 = t32 & live;
			if !any(&t33) { break; }
			let t34 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
			let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t4;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t35, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t36 = ix_on(live, t34);
			let t37 = ld_u8(a1 as *const u8, t36, 1);
			let t38: R<2> = R(core::array::from_fn(|r| vshlq_u32(t37[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
			let t39 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t38;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t39, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t40 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t41 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t42 = t41 & live;
	if any(&t42) {
		let t43 = ic7522f5274724e6c(l, lid0, live, t7, &mut (*x2));
		res = splat(t43);
		return res;
	}
	let t44 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t45 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t4;
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	let t46 = ix_on(live, t44);
	x6 = ld_u8(a1 as *const u8, t46, 1);
	let t47 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
	let t48: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t47[r])));
	let t49: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t48[r])));
	let t50: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t49[r])));
	let t51: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t50[r])));
	let t52: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t51[r])));
	let t53: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t52[r])));
	let t54 = t53;
	't55: {
		let t56: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], Z))));
		if any(&t56) {
			let t57 = splat(34u32);
			let t58 = ic7522f5274724e6c(l, lid0, t56, t57, &mut (*x2));
			let t59 = splat(t58);
			res = bsl_r(t56, t59, res);
			live = live & !t56;
		}
		let t60: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(1)))));
		if any(&t60) {
			let t61 = ic7522f5274724e6c(l, lid0, t60, t7, &mut (*x2));
			let t62 = splat(t61);
			res = bsl_r(t60, t62, res);
			live = live & !t60;
		}
		let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(2)))));
		if any(&t63) {
			let t64 = splat(10u32);
			let t65 = ic7522f5274724e6c(l, lid0, t63, t64, &mut (*x2));
			let t66 = splat(t65);
			res = bsl_r(t63, t66, res);
			live = live & !t63;
		}
		let t67: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(3)))));
		if any(&t67) {
			let t68 = splat(9u32);
			let t69 = ic7522f5274724e6c(l, lid0, t67, t68, &mut (*x2));
			let t70 = splat(t69);
			res = bsl_r(t67, t70, res);
			live = live & !t67;
		}
		let t71: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(4)))));
		if any(&t71) {
			let t72 = splat(13u32);
			let t73 = ic7522f5274724e6c(l, lid0, t71, t72, &mut (*x2));
			let t74 = splat(t73);
			res = bsl_r(t71, t74, res);
			live = live & !t71;
		}
		let t75: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(5)))));
		if any(&t75) {
			let t76 = i9ade2e9a9ddd9a9e(l, lid0, t75, x0, &mut (*x1));
			x7 = bsl_r(t75, t76, x7);
			let t77 = splat(4294967295u32);
			let t78 = ceq_r(x7, t77);
			let mut t79 = Z2;
			let t80 = t75 & t78;
			let t81 = t75 & !t78;
			{
				t79 = bsl_r(t80, t77, t79);
			}
			if any(&t81) {
				let t82 = ic7522f5274724e6c(l, lid0, t81, x7, &mut (*x2));
				let t83 = splat(t82);
				t79 = bsl_r(t81, t83, t79);
			}
			res = bsl_r(t75, t79, res);
			live = live & !t75;
		}
		let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(6)))));
		if any(&t84) {
			let t85 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
			let t86 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t4;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t84, t86, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t87 = ic7522f5274724e6c(l, lid0, t84, t7, &mut (*x2));
			let t88 = splat(t87);
			res = bsl_r(t84, t88, res);
			live = live & !t84;
		}
	}
	res
}

/// `runs_index`.
pub(super) unsafe fn i7f36615dcdab47b1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i89841401eb335ebe(l, lid0, live, x0, x1);
	idcd9b65822c55cf7(l, lid0, live);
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
		let t11: R<2>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = words4(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = ib6e985dd9d3ad122(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z2;
		let t18 = ceq_r(x8, t17);
		let t19 = t3 & t18;
		if any(&t19) {
			let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
			let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25 = x1 + t24;
			let t26 = ife9d57c6dc79fc4e(l, lid0, t19, t23, t17, t25);
			x8 = bsl_r(t19, t26, x8);
			let t27 = ceq_r(x8, t17);
			let t28 = t19 & t27;
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = bsl_r(t28, t29, x7);
				t4 = t4 | t28;
			}
			let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t19[r], live[r]), t4[r]), t6[r])));
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32 = ceq_r(x8, t31);
				let t33 = t30 & t32;
				if any(&t33) {
					t6 = t6 | t33;
				}
			}
		}
		let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t6[r])));
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					idcd9b65822c55cf7(l, lid0, splat(u32::MAX));
				}
			} else {
				idcd9b65822c55cf7(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38 = x8 - t37;
			let t39: R<2>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = words4(x0);
				let t42 = words2(t38);
				let t43 = words2(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i5eb7d00ccccb48d8(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = regs2(t44);
			} else {
				t39 = ib31cdc434f95ab52(l, lid0, t34, x0, t38, x1);
			}
			let t47 = t34 & t39;
			if any(&t47) {
				t4 = t4 | t47;
			}
			let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t34[r], live[r]), t4[r]), t6[r])));
			if any(&t48) {
				let t49 = x6 + t37;
				let t50 = t49 & x5;
				x6 = bsl_r(t48, t50, x6);
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55 = t54 * x1;
	let t56: R<2> = lo(t55);
	let t57 = t53 + cat_w(t56, Z2);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59 = live & x7;
	if any(&t59) {
		x9 = 0u32;
		let t60: R<2>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = words4(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = regs2(t63);
		} else {
			t60 = i61236e0dd72aa90f(l, lid0, t59, x0);
		}
		x10 = t60;
		let mut t66 = t59;
		loop {
			let t67 = splat(x9);
			let t68 = clt_r(t67, x10);
			t66 = t66 & t68;
			if !any(&t66) { break; }
			let mut t69 = Z2;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t66);
			let t71 = eq64(x11, splat64(0u64));
			let t72 = t66 & t71;
			if any(&t72) {
				t69 = t69 | t72;
			}
			let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t66[r], live[r]), t69[r])));
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<4>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words4(x0);
					let t78 = words2(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = regs4(t79);
				} else {
					let t83 = splat(x9);
					t75 = i1c5ec8f209decd30(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<2>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = words4(t75);
					let t87 = words2(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = regs2(t88);
				} else {
					t84 = i6d69a71eb8b38c81(l, lid0, t73, t75, x5);
				}
				let t91: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t84[r])));
				let t92: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t84[r])));
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96 = x1 + t95;
				x12 = ie4fc8ca953bb18c1(l, lid0, t73, t94, t96);
				let t97: R<4>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = words4(x11);
					let t100 = words2(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = regs4(t101);
				} else {
					t97 = ib9319917d47ffa77(l, lid0, t73, x11, x5);
				}
				let t105 = t54 * x1;
				let t106: R<2> = lo(t105);
				let t107 = t97 + cat_w(t106, Z2);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = t66 & live;
			let t110 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t111 = splat(0i32 as u32);
	let t112: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x2[r]), vreinterpretq_s32_u32(t111[r]))));
	let t113 = live & t112;
	{
		x13 = 0u32;
		let t114: R<2>;
		let t115 = bits(&t113);
		if t115.count_ones() <= 2 {
			let t116 = words4(x0);
			let mut t117 = [0u32; 8];
			let mut t118 = t115;
			while t118 != 0 {
				let j = t118.trailing_zeros() as usize;
				t118 &= t118 - 1;
				let t119 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8);
				t117[j] = t119;
			}
			t114 = regs2(t117);
		} else {
			t114 = i61236e0dd72aa90f(l, lid0, t113, x0);
		}
		x14 = t114;
		let mut t120 = t113;
		loop {
			let t121 = splat(x13);
			let t122 = clt_r(t121, x14);
			t120 = t120 & t122;
			if !any(&t120) { break; }
			let t123: R<4>;
			let t124 = bits(&t120);
			if t124.count_ones() <= 2 {
				let t125 = words4(x0);
				let t126 = words2(x1);
				let mut t127 = [0u32; 16];
				let mut t128 = t124;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t125[8 + j] as u64) << 32 | t125[j] as u64) as usize as *const u8, t126[j], x13);
					let t130: u64 = t129 as u64;
					t127[j] = t130 as u32;
					t127[8 + j] = (t130 >> 32) as u32;
				}
				t123 = regs4(t127);
			} else {
				let t131 = splat(x13);
				t123 = i1c5ec8f209decd30(l, lid0, t120, x0, x1, t131);
			}
			x15 = t123;
			let t132 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t133 = lda_u8(t132, t120);
			let t134 = splat(1u32);
			x16 = ceq_r(t133, t134);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t135 = Z2;
			let t136 = t120 & x16;
			let t137 = t120 & !x16;
			{
				let t138: R<2> = lo(x17);
				t135 = bsl_r(t136, t138, t135);
			}
			{
				let t139: R<2> = lo(x15);
				let t140 = splat(2147483648u32);
				let t141 = t139 ^ t140;
				t135 = bsl_r(t137, t141, t135);
			}
			x18 = t135;
			let mut t142 = Z2;
			let t143 = t120 & x16;
			let t144 = t120 & !x16;
			{
				let t145 = shr64(x17, 32u64 as u32);
				let t146: R<2> = lo(t145);
				t142 = bsl_r(t143, t146, t142);
			}
			{
				let t147 = Z2;
				t142 = bsl_r(t144, t147, t142);
			}
			x19 = t142;
			let t148 = x0 + splat64(776u64);
			x20 = t148 + splat64(16u32.wrapping_mul(x13) as u64);
			let t149 = addrs_w(x20, t120);
			let t150: R<2>;
			let t151 = bits(&t120);
			if t151.count_ones() <= 2 {
				let t152 = words4(x20);
				let mut t153 = [0u32; 8];
				let mut t154 = t151;
				while t154 != 0 {
					let j = t154.trailing_zeros() as usize;
					t154 &= t154 - 1;
					let t155 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8);
					t153[j] = t155;
				}
				t150 = regs2(t153);
			} else {
				t150 = ib6e985dd9d3ad122(l, lid0, t120, x20);
			}
			let t156 = clt_r(x18, t150);
			let t157 = t120 & t156;
			{
				let t158 = i30f3bc89144e4eaa(l, lid0, t157, x20, x18);
			}
			let t159 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t160: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t161: R<2>;
			let t162 = bits(&t120);
			if t162.count_ones() <= 2 {
				let t163 = words4(t159);
				let mut t164 = [0u32; 8];
				let mut t165 = t162;
				while t165 != 0 {
					let j = t165.trailing_zeros() as usize;
					t165 &= t165 - 1;
					let t166 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as u64 as usize as *const u8);
					t164[j] = t166;
				}
				t161 = regs2(t164);
			} else {
				t161 = ib6e985dd9d3ad122(l, lid0, t120, t159);
			}
			let t167 = cgt_r(x18, t161);
			let t168 = t120 & t167;
			{
				let t169 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t170: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t171 = i574d8ee121029aee(l, lid0, t168, t169, x18);
			}
			let t172 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t173: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t174: R<2>;
			let t175 = bits(&t120);
			if t175.count_ones() <= 2 {
				let t176 = words4(t172);
				let mut t177 = [0u32; 8];
				let mut t178 = t175;
				while t178 != 0 {
					let j = t178.trailing_zeros() as usize;
					t178 &= t178 - 1;
					let t179 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t176[8 + j] as u64) << 32 | t176[j] as u64) as u64 as usize as *const u8);
					t177[j] = t179;
				}
				t174 = regs2(t177);
			} else {
				t174 = ib6e985dd9d3ad122(l, lid0, t120, t172);
			}
			let t180 = clt_r(x19, t174);
			let t181 = t120 & t180;
			{
				let t182 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t183: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t184 = i30f3bc89144e4eaa(l, lid0, t181, t182, x19);
			}
			let t185 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t186: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t187: R<2>;
			let t188 = bits(&t120);
			if t188.count_ones() <= 2 {
				let t189 = words4(t185);
				let mut t190 = [0u32; 8];
				let mut t191 = t188;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t189[8 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t187 = regs2(t190);
			} else {
				t187 = ib6e985dd9d3ad122(l, lid0, t120, t185);
			}
			let t193 = cgt_r(x19, t187);
			let t194 = t120 & t193;
			{
				let t195 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t196: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t197 = i574d8ee121029aee(l, lid0, t194, t195, x19);
			}
			let t198 = t120 & live;
			let t199 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t200 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t201: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
	let t202: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
	let t203 = cat_w(t201, t202);
	let t204 = t200 + t203;
	x21 = i1e5b5188ef48fa5e(l, lid0, live, t204, x2);
	let t205 = ceq_r(x21, t111);
	let t206 = cne_r(x2, t111);
	let t207 = t205 & t206;
	let mut t208 = Z2;
	let t209 = live & t207;
	let t210 = live & !t207;
	{
		let t211 = splat(1i32 as u32);
		t208 = bsl_r(t209, t211, t208);
	}
	{
		t208 = bsl_r(t210, t111, t208);
	}
	let t212 = cne_r(x21, t111);
	let t213 = x21 + x2;
	let t214 = ceq_r(t213, t111);
	let t215 = t212 & t214;
	let mut t216 = Z2;
	let t217 = live & t215;
	let t218 = live & !t215;
	{
		let t219 = splat(1i32 as u32);
		t216 = bsl_r(t217, t219, t216);
	}
	{
		t216 = bsl_r(t218, t111, t216);
	}
	x22 = t208 - t216;
	let t220 = cne_r(x22, t111);
	let t221 = live & t220;
	{
		let t222 = x0 + splat64(644u64);
		let t223 = i1e5b5188ef48fa5e(l, lid0, t221, t222, x22);
	}
	let t224 = sx64(x2);
	x23 = x3 * t224;
	let t225 = x0 + splat64(636u64);
	let t226: R<2> = lo(x23);
	x24 = i1e5b5188ef48fa5e(l, lid0, live, t225, t226);
	let t227: R<2> = lo(x23);
	let t228 = x24 + t227;
	let t229 = clt_r(t228, x24);
	let mut t230 = Z2;
	let t231 = live & t229;
	let t232 = live & !t229;
	{
		let t233 = splat(1u32);
		t230 = bsl_r(t231, t233, t230);
	}
	{
		let t234 = Z2;
		t230 = bsl_r(t232, t234, t230);
	}
	x25 = t230;
	let t235 = x0 + splat64(640u64);
	let t236 = shr64(x23, 32u64 as u32);
	let t237: R<2> = lo(t236);
	let t238 = t237 + x25;
	let t239 = i1e5b5188ef48fa5e(l, lid0, live, t235, t238);
}

/// `clif_f16_end`.
pub(super) unsafe fn i7f37d605964808df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i83c91bf0d058a1d6(l, lid0, live, x0, x1, x2);
	let t0 = i2ef7c4dd2d25830d(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `docs_of_docs_of_inner`.
pub(super) unsafe fn i7f4720ea5c1941f7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<2>; 3] = [Z2; 3];
	let mut x26: [R<2>; 3] = [Z2; 3];
	let mut x27: [R<2>; 3] = [Z2; 3];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x32, mut x30_0, mut x30_4] = [Z2; 6];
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
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z2;
	x19 = t15;
	x20 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x16);
	x21 = 4294967295u32;
	x22 = 0u32;
	x23 = 0u32;
	loop {
		if !(x23 < x20) { break; }
		x24 = x9.wrapping_add(x23);
		let t16 = iota(x24);
		let t17 = splat(x20);
		let t18 = clt_r(t16, t17);
		let mut t19: R<2> = t18;
		if any(&t18) {
			let t20: R<2>;
			let t21 = bits(&t18);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 8];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32));
					t22[j] = t24 as u32;
				}
				t20 = regs2(t22);
			} else {
				let t25 = splat64(x16 as usize as u64);
				t20 = i3a9a1e2bf6fa96be(l, lid0, t18, t25, t16);
			}
			let t26 = splat(0i32 as u32);
			let t27: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t20[r]), vreinterpretq_s32_u32(t26[r]))));
			t19 = bsl_r(t18, t27, t19);
		}
		x28 = t19;
		x29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x28) {
			let t28 = ida429672426cc1f8(l, lid0, x28, arg0, x18, x16, t16, x15_12, &mut x25);
			x29 = bsl_r(x28, t28, x29);
			let t29 = ida429672426cc1f8(l, lid0, x28, arg0, x18, x16, t16, x15_16, &mut x26);
			let t30 = t29 & x29;
			x29 = bsl_r(x28, t30, x29);
			let t31 = ida429672426cc1f8(l, lid0, x28, arg0, x18, x16, t16, x15_20, &mut x27);
			let t32 = t31 & x29;
			x29 = bsl_r(x28, t32, x29);
		}
		let mut t33 = Z2;
		let t34 = !x29;
		{
			let t35 = splat(1u32);
			t33 = bsl_r(x29, t35, t33);
		}
		{
			t33 = bsl_r(t34, t15, t33);
		}
		let t36 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t33, x9, x10, arg8);
		let t37 = iota(0u32);
		x30_0 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 8);
		x30_4 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(4) as *const u8, t37, 8);
		let t38 = !x29;
		let t39 = x28 & t38;
		let mut t40 = Z2;
		let t41 = !t39;
		{
			t40 = bsl_r(t39, t16, t40);
		}
		{
			let t42 = splat(4294967295u32);
			t40 = bsl_r(t41, t42, t40);
		}
		x31 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		let t43: u32;
		if ((x31) < (x21)) {
			t43 = x31;
		} else {
			t43 = x21;
		}
		x21 = t43;
		let mut t44 = Z2;
		let t45 = !x29;
		{
			let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(x27[2][r], vdupq_n_s32(-3))));
			t44 = bsl_r(x29, t46, t44);
		}
		{
			t44 = bsl_r(t45, t15, t44);
		}
		let t47 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t44, x9, x10, arg8);
		x22 = x22.wrapping_add(t47);
		{
			x32 = x19 + x30_0;
			let t48: R<4>;
			let t49 = bits(&x29);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 16];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32), x15_8);
					let t53: u64 = t52 as u64;
					t50[j] = t53 as u32;
					t50[8 + j] = (t53 >> 32) as u32;
				}
				t48 = regs4(t50);
			} else {
				let t54 = splat64(x16 as usize as u64);
				let t55 = splat(x15_8);
				t48 = i1c5ec8f209decd30(l, lid0, x29, t54, t16, t55);
			}
			let t56 = splat(8u32);
			let t57 = t56 * x32;
			let t58 = t57 + t15;
			let t59 = t56 * t58;
			let t60 = splat(352u32);
			let t61 = t60 + t59;
			let t62 = words2(t61);
			stj_u64(x29, t48, |j| (x17 as *mut u8).add(t62[j] as usize * 1));
			let t63 = t56 * x32;
			let t64 = splat(1u32);
			let t65 = t63 + t64;
			let t66 = t56 * t65;
			let t67 = t60 + t66;
			let t68: R<2> = lo(x25[0]);
			let t69 = cat_w(t68, Z2);
			let t70 = words2(t67);
			stj_u64(x29, t69, |j| (x17 as *mut u8).add(t70[j] as usize * 1));
			let t71 = t56 * x32;
			let t72 = splat(2u32);
			let t73 = t71 + t72;
			let t74 = t56 * t73;
			let t75 = t60 + t74;
			let t76: R<2> = lo(x26[0]);
			let t77 = cat_w(t76, Z2);
			let t78 = words2(t75);
			stj_u64(x29, t77, |j| (x17 as *mut u8).add(t78[j] as usize * 1));
			let t79 = t56 * x32;
			let t80 = splat(3u32);
			let t81 = t79 + t80;
			let t82 = t56 * t81;
			let t83 = t60 + t82;
			let t84: R<2> = lo(x27[0]);
			let t85 = cat_w(t84, Z2);
			let t86 = words2(t83);
			stj_u64(x29, t85, |j| (x17 as *mut u8).add(t86[j] as usize * 1));
			let t87 = t56 * x32;
			let t88 = splat(4u32);
			let t89 = t87 + t88;
			let t90 = t56 * t89;
			let t91 = t60 + t90;
			let t92: R<2> = lo(x25[1]);
			let t93 = cat_w(t92, Z2);
			let t94 = words2(t91);
			stj_u64(x29, t93, |j| (x17 as *mut u8).add(t94[j] as usize * 1));
			let t95 = t56 * x32;
			let t96 = splat(5u32);
			let t97 = t95 + t96;
			let t98 = t56 * t97;
			let t99 = t60 + t98;
			let t100: R<2> = lo(x25[2]);
			let t101 = cat_w(t100, Z2);
			let t102 = words2(t99);
			stj_u64(x29, t101, |j| (x17 as *mut u8).add(t102[j] as usize * 1));
			let t103 = t56 * x32;
			let t104 = splat(6u32);
			let t105 = t103 + t104;
			let t106 = t56 * t105;
			let t107 = t60 + t106;
			let t108: R<2> = lo(x26[1]);
			let t109 = cat_w(t108, Z2);
			let t110 = words2(t107);
			stj_u64(x29, t109, |j| (x17 as *mut u8).add(t110[j] as usize * 1));
			let t111 = t56 * x32;
			let t112 = splat(7u32);
			let t113 = t111 + t112;
			let t114 = t56 * t113;
			let t115 = t60 + t114;
			let t116: R<2> = lo(x26[2]);
			let t117 = cat_w(t116, Z2);
			let t118 = words2(t115);
			stj_u64(x29, t117, |j| (x17 as *mut u8).add(t118[j] as usize * 1));
		}
		x19 = x19 + x30_4;
		x23 = x23.wrapping_add(x10);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		return;
	} else {
		let t119 = iota(x9);
		let t120 = cne_r(t119, t15);
		let t121 = live & t120;
		{
			live = live & !t121;
		}
		if any(&live) {
			let t122: R<4>;
			if ((x21) != (4294967295u32)) {
				let t123: R<4>;
				let t124 = bits(&live);
				let mut t125 = [0u32; 16];
				let mut t126 = t124;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x16, x21, x15_8);
					let t128: u64 = t127 as u64;
					t125[j] = t128 as u32;
					t125[8 + j] = (t128 >> 32) as u32;
				}
				t123 = regs4(t125);
				t122 = t123;
			} else {
				t122 = splat64((9223372036854775808u64 as i64) as u64);
			}
			let t129 = words4(t122);
			let t130 = bits(&live);
			if t130 != 0 { let j = 31 - t130.leading_zeros() as usize; (x17.wrapping_add(336usize) as *mut i64).write_unaligned(((t129[8 + j] as u64) << 32 | t129[j] as u64) as i64); }
			let t131 = bits(&live);
			let t132 = words2(x19);
			let mut t133 = t131;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				ie0bf86c1849e04e2(l, lid0, x17, t132[j]);
			}
			(x17.wrapping_add(344usize) as *mut u64).write_unaligned(x22 as u64);
			let t134 = splat(64u32);
			let t135 = t134 * x19;
			let t136 = splat(32u32);
			let t137 = t136 + t135;
			let t138 = bits(&live);
			if t138 != 0 {
			    let j = 31 - t138.leading_zeros() as usize;
			    (arg5.wrapping_add(94u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t137)[j]);
			}
		}
	}
}

/// `doc_of`.
pub(super) unsafe fn i7f4ccdb4c2987d5b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [u8; 176] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut x3_24: u64 = 0;
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	x3_24 = (arg2.wrapping_add(24) as *const u64).read_unaligned();
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i36f569fabe94e15a(l, lid0, live, t0, x3_0, t1, x3_16, x3_24, t2, t3);
	res = (t4.as_ptr() as *const [u8; 176]).read_unaligned();
	return res;
}

/// `wave_retract_header_items_inner`.
pub(super) unsafe fn i7f571f81338bdb04(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3420f9cf4ffcaaa4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3420f9cf4ffcaaa4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sw_of`.
pub(super) unsafe fn i7f6576c8cc8f6078(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> [u8; 104] {
    let a0: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x3 = [0u8; 104];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 104] = [0u8; 104];
	if !any(&live) { return res; }
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	let t0 = i506ec0c0a150216d(l, lid0, live, x1);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x5 = a0;
	x6 = x4_0.wrapping_add(x4_8).wrapping_mul(x2);
	let t1 = id485d043f084d5f2(l, lid0, live, 320u32);
	x7 = t1.wrapping_add(4194304u32);
	x8 = x5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x5)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x8.wrapping_add(1u32))));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned(x7);
	let t2 = i407b4bff98b9e255(l, lid0, live, x5);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(16u32.wrapping_mul(t2)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(28usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut u32).write_unaligned(x2);
	let t3 = i20fd5c7dce12d036(l, lid0, live, x1);
	((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *mut u32).write_unaligned(t3);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u32).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *mut u32).write_unaligned(x4_12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x4_8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(x4_0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0));
	((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).checked_div(128u32).unwrap_or(0));
	let t4: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t4 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
	} else {
		t4 = 1u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(t4);
	let t5: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (0u32)) {
		t5 = 0u32;
	} else {
		t5 = ((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()));
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(t5);
	let t6: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t6 = 2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
	} else {
		t6 = 4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_add(6u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	}
	x9 = t6;
	((x3.as_mut_ptr() as *const u8).wrapping_add(36usize) as *mut u32).write_unaligned(x7);
	let t7: u32 = x7.wrapping_add(384u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t7);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(x7);
	let t8: u32 = x7.wrapping_add(768u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(x7);
	let t9: u32 = x7.wrapping_add(128u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(x7);
	let t10: u32 = x7.wrapping_add(256u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t10);
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(x7);
	let t11: u32 = x7.wrapping_add(4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2.wrapping_add(1u32)));
	x7 = id485d043f084d5f2(l, lid0, live, t11);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(x7);
	let t12: u32 = x7.wrapping_add(8u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2));
	x7 = id485d043f084d5f2(l, lid0, live, t12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(64u32).wrapping_add(32u32.wrapping_mul(x9)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(x7);
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 104]).read_unaligned();
	return res;
}

/// `ic_mask`.
pub(super) unsafe fn i7f6e73bf88b6e7ad(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) == (0u32)) {
		t0 = 0u64;
	} else {
		let t1: u64;
		if ((x0) >= (64u32)) {
			t1 = !0u64;
		} else {
			t1 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `clif_rows_put`.
pub(super) unsafe fn i7f76bbd538fb5359(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: R<4>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x5, mut x6, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x24, mut x25, mut x27] = [Z2; 16];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x7 = 0u32;
	x8 = splat64(0u64);
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t1 = splat(4u32);
	let t2 = x5 + t1;
	let t3 = ix_on(live, t2);
	x12 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(20u32);
	let t5 = x5 + t4;
	let t6 = ix_on(live, t5);
	x13 = ld_u32(x0 as *const u8, t6, 1);
	let t7 = clt_r(x6, x12);
	x14 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t7[r])));
	let t8 = splat(x7);
	let t9 = clt_r(t8, x13);
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
	let t10 = x14 & x15;
	x16 = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t11 = splat(0i32 as u32);
	let t12 = cne_r(x16, t11);
	let t13 = live & t12;
	if any(&t13) {
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words2(x5);
			let t17 = words2(x6);
			let mut t18 = [0u32; 8];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i700e2779ad82688c(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x7);
				t18[j] = t20;
			}
			t14 = regs2(t18);
		} else {
			t14 = i5017dbf7737d8b03(l, lid0, t13, x0, x5, x6, x7);
		}
		x10 = t14;
		let t21: R<2>;
		let t22 = bits(&t13);
		if t22.count_ones() <= 2 {
			let t23 = words2(x5);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i958082dde5b34fc0(l, lid0, splat(u32::MAX), x0, t23[j], x7);
				t24[j] = t26;
			}
			t21 = regs2(t24);
		} else {
			t21 = i6cd2522239985681(l, lid0, t13, x0, x5, x7);
		}
		x17 = t21;
		let t27 = ceq_r(x17, t1);
		x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t27[r])));
		let t28 = cne_r(x18, t11);
		let t29 = t13 & t28;
		{
			x19 = lo(x8);
			let t30 = bits(&t29);
			if t30.count_ones() <= 2 {
				let t31 = words2(x10);
				let t32 = words2(x19);
				let mut t33 = t30;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i5e2abd9e06a7ee54(l, lid0, splat(u32::MAX), x0, (t31[j] as usize).wrapping_mul(1) as u64, (t32[j] as usize).wrapping_mul(1) as u64);
				}
			} else {
				let t34 = cat_w(lo(x10), Z2);
				i4080d8288ba4dbeb(l, lid0, t29, x0, t34, core::ptr::null::<u8>(), x19);
			}
			x20 = 1u32;
			x21 = x20;
			let t35 = splat(x21);
			x11 = bsl_r(t29, t35, x11);
		}
		let t36 = t13 & !t28;
		{
			let t37 = bits(&t36);
			if t37.count_ones() <= 2 {
				let t38 = words2(x10);
				let t39 = words4(x8);
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					i39eb7ea86864fd13(l, lid0, splat(u32::MAX), x0, (t38[j] as usize).wrapping_mul(1) as u64, (t39[8 + j] as u64) << 32 | t39[j] as u64);
				}
			} else {
				let t41 = cat_w(lo(x10), Z2);
				i488ccdf68f33ad5e(l, lid0, t36, x0, t41, x8);
			}
			x22 = 1u32;
			x23 = x22;
			let t42 = splat(x23);
			x11 = bsl_r(t36, t42, x11);
		}
		x24 = x11;
		x9 = bsl_r(t13, x24, x9);
	}
	let t43 = live & !t12;
	{
		let t44 = splat(16u32);
		x25 = x5 + t44;
		x26 = 1u32;
		x27 = i28a8f4943cdca8db(l, lid0, t43, x0, core::ptr::null::<u8>(), x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t45 = splat(x29);
		x9 = bsl_r(t43, t45, x9);
	}
	res = x9;
	return res;
}

/// `phase_ixmarks`.
pub(super) unsafe fn i7f9190b12deeb220(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 312);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 312);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = i2363d4b5ee35b12f(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = i102e6ccedea24673(l, lid0, live, x0, x2b, x2i, x5);
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t18 = x3 + t17;
			let t19: R<2> = lo(t18);
			let t20 = t16 + cat_w(t19, Z2);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26 = t25 * x8;
			let t27 = t24 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t22 + cat_w(t28, Z2);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31 = x7 + t30;
			let t32 = splat64(x0 as usize as u64);
			let t33 = i1c43e472eaa43ec5(l, lid0, live, t32, t31, 4u32);
			let t34: R<2> = lo(x9);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 312);
			let t37 = splat(1u32);
			let t38 = t36 - t37;
			let t39 = t34 & t38;
			let t40 = splat(4u32);
			let t41 = t40 * t39;
			let t42 = t33 + t41;
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<2> = lo(t44);
			let t46 = splat(!1u32);
			x11 = t45 & t46;
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z2;
			loop {
				let t49 = cgt_r(x12, x10);
				let t50 = x12 + t25;
				let t51 = cgt_r(t50, x6);
				let t52 = t49 & t51;
				t47 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t47[r], t48[r]), t52[r])));
				if !any(&t47) { break; }
				let mut t53 = Z2;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 312);
				let t58 = x5 * t57;
				let t59 = t58 + x12;
				let t60 = t59 - t37;
				let t61 = t40 * t60;
				let t62 = x3 + t61;
				let t63: R<2> = lo(t62);
				let t64 = t55 + cat_w(t63, Z2);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69 = t25 * x13;
				let t70 = t68 + t69;
				let t71: R<2> = lo(t70);
				let t72 = t66 + cat_w(t71, Z2);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<2> = lo(t74);
				let t76 = splat(!1u32);
				let t77 = t75 & t76;
				let t78 = cne_r(t77, x11);
				let t79 = t47 & t78;
				if any(&t79) {
					t53 = t53 | t79;
				}
				let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t47[r], live[r]), t48[r]), t53[r])));
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 312);
					let mut t83x = [0u32; 8];
					let mut t83y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t83x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(4 * r), t82[r]); }
					for j in 0..8 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<2> = R([vld1q_u32(t83x.as_ptr().add(0)), vld1q_u32(t83x.as_ptr().add(4))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 312);
					let mut t87x = [0u32; 8];
					let mut t87y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t87x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(4 * r), t86[r]); }
					for j in 0..8 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<2> = R([vld1q_u32(t87x.as_ptr().add(0)), vld1q_u32(t87x.as_ptr().add(4))]);
					let t89: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
					let t90: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
					let t95: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
					let t99: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
					let t104: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = ic96277abcc26489d(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109 = t80 & t108;
					if any(&t109) {
						let t110 = splat(48u32);
						let t111 = x7 + t110;
						let t112: R<2>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = words2(t111);
							let mut t115 = [0u32; 8];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = regs2(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i1c43e472eaa43ec5(l, lid0, t109, t118, t111, 4u32);
						}
						let t119 = t40 * x6;
						let t120 = t112 + t119;
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123 = t122 | t37;
						let t124 = words2(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = t48 | t80;
				}
				let t125: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t48[r])));
				let t126 = x12;
				x12 = x12 + t125;
			}
		}
	}
}

/// `hp_push`.
#[inline(never)]
pub(super) unsafe fn i80065aea870f67a3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = x2;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 8);
	let t3 = splat(8u32);
	let t4 = t3 * x4;
	let t5 = t2 + t4;
	let t6 = words2(t5);
	stj_u64(live, x3, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
	let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(x4[r], vdupq_n_u32(1u32))));
	let t8 = splat(1u32);
	let t9 = ceq_r(t7, t8);
	let t10 = live & t9;
	if any(&t10) {
		let t11 = ix_on(t10, t0);
		let t12 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t11, 8);
		let t13 = ix_on(t10, t0);
		let t14 = ld_u32(x1b as *const u8, t13, 8);
		let t15 = x4 - t8;
		let t16 = t3 * t15;
		let t17 = t14 + t16;
		let t18 = ix_on(t10, t17);
		let t19 = ld_u64(x0 as *const u8, t18, 1);
		let t20: R<2>;
		let t21 = bits(&t10);
		if t21.count_ones() <= 2 {
			let t22 = words2(t12);
			let t23 = words4(x3);
			let t24 = words4(t19);
			let mut t25 = [0u32; 8];
			let mut t26 = t21;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i088676441a878bd2(l, lid0, splat(u32::MAX), t22[j], ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64, ((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64);
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t20 = regs2(t25);
		} else {
			t20 = i1a17f54535bbaa2f(l, lid0, t10, t12, x3, t19);
		}
		let t28 = t10 & t20;
		if any(&t28) {
			let t29 = x4 - t8;
			let t30 = bits(&t28);
			if t30.count_ones() <= 2 {
				let t31 = words2(x4);
				let t32 = words2(t29);
				let mut t33 = t30;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					ifdceafa231460336(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t31[j], t32[j]);
				}
			} else {
				i27f3d0f591f912af(l, lid0, t28, x0, x1b, x1i, x4, t29);
			}
			let t34 = x4 - t8;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let t36 = words2(t34);
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					i69855e6137e9a64f(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t36[j]);
				}
			} else {
				ibd95189914c12346(l, lid0, t28, x0, x1b, x1i, t34);
			}
		}
		let t38 = t10 & !t20;
		if any(&t38) {
			let t39 = bits(&t38);
			if t39.count_ones() <= 2 {
				let t40 = words2(x4);
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					ia5a734c5f4c39eac(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t40[j]);
				}
			} else {
				idff8e64316dfccf5(l, lid0, t38, x0, x1b, x1i, x4);
			}
		}
	}
	let t42 = live & !t9;
	if any(&t42) {
		let t43 = Z2;
		let t44 = cgt_r(x4, t43);
		let t45 = t42 & t44;
		if any(&t45) {
			let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32(-1))));
			let t47 = t46 - t8;
			let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32(-1))));
			let t49 = splat(2u32);
			x5 = t49 * t48;
			let t50 = ix_on(t45, t0);
			let t51 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t50, 8);
			let t52 = ix_on(t45, t0);
			let t53 = ld_u32(x1b as *const u8, t52, 8);
			let t54 = t3 * x5;
			let t55 = t53 + t54;
			let t56 = ix_on(t45, t55);
			let t57 = ld_u64(x0 as *const u8, t56, 1);
			let t58: R<2>;
			let t59 = bits(&t45);
			if t59.count_ones() <= 2 {
				let t60 = words2(t51);
				let t61 = words4(x3);
				let t62 = words4(t57);
				let mut t63 = [0u32; 8];
				let mut t64 = t59;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = i088676441a878bd2(l, lid0, splat(u32::MAX), t60[j], ((t61[8 + j] as u64) << 32 | t61[j] as u64) as i64, ((t62[8 + j] as u64) << 32 | t62[j] as u64) as i64);
					t63[j] = if t65 { u32::MAX } else { 0 };
				}
				t58 = regs2(t63);
			} else {
				t58 = i1a17f54535bbaa2f(l, lid0, t45, t51, x3, t57);
			}
			let t66 = t45 & t58;
			if any(&t66) {
				let t67 = bits(&t66);
				if t67.count_ones() <= 2 {
					let t68 = words2(x4);
					let mut t69 = t67;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						i69855e6137e9a64f(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t68[j]);
					}
				} else {
					ibd95189914c12346(l, lid0, t66, x0, x1b, x1i, x4);
				}
			}
			let t70 = t45 & !t58;
			if any(&t70) {
				let t71 = ix_on(t70, t0);
				let t72 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t71, 8);
				let t73 = ix_on(t70, t0);
				let t74 = ld_u32(x1b as *const u8, t73, 8);
				let t75 = x5 + t8;
				let t76 = t3 * t75;
				let t77 = t74 + t76;
				let t78 = ix_on(t70, t77);
				let t79 = ld_u64(x0 as *const u8, t78, 1);
				let t80: R<2>;
				let t81 = bits(&t70);
				if t81.count_ones() <= 2 {
					let t82 = words2(t72);
					let t83 = words4(t79);
					let t84 = words4(x3);
					let mut t85 = [0u32; 8];
					let mut t86 = t81;
					while t86 != 0 {
						let j = t86.trailing_zeros() as usize;
						t86 &= t86 - 1;
						let t87 = i088676441a878bd2(l, lid0, splat(u32::MAX), t82[j], ((t83[8 + j] as u64) << 32 | t83[j] as u64) as i64, ((t84[8 + j] as u64) << 32 | t84[j] as u64) as i64);
						t85[j] = if t87 { u32::MAX } else { 0 };
					}
					t80 = regs2(t85);
				} else {
					t80 = i1a17f54535bbaa2f(l, lid0, t70, t72, t79, x3);
				}
				let t88 = t70 & t80;
				if any(&t88) {
					let t89 = bits(&t88);
					if t89.count_ones() <= 2 {
						let t90 = words2(x4);
						let mut t91 = t89;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							ia5a734c5f4c39eac(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t90[j]);
						}
					} else {
						idff8e64316dfccf5(l, lid0, t88, x0, x1b, x1i, x4);
					}
				}
			}
		}
	}
	res = x2 + t8;
	return res;
}

/// `work_of`.
pub(super) unsafe fn i8011cc25480912c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_60 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `wv_levelled`.
pub(super) unsafe fn i8012ae76150c141c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(128u32);
	let t3 = t2 * x1;
	let t4 = t1 + t3;
	let t5 = splat(8u32);
	let t6 = t4 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = Z2;
	res = cne_r(t9, t10);
	return res;
}

/// `wv_put`.
pub(super) unsafe fn i801f0b8e448c8dac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: i32, x5: u32, x6: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x7 = if736152a29a6eb13(l, lid0, live, x0);
	x8 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x9 = 0u32;
	loop {
		if !(x9 < x7) { break; }
		let t0: u32;
		if ((x9) == (3u32)) {
			t0 = 0u32;
		} else {
			let t1 = i42df9b8a8d868343(l, lid0, live, x0, x1, x9);
			t0 = (x0.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned();
		}
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t2 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t3 = i42df9b8a8d868343(l, lid0, live, x0, x1, 2u32);
	(x2.wrapping_add((x8.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned() as i32).wrapping_mul(x4) as u32);
	if ((x5) != (4294967295u32)) {
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(x5))) as u64) as usize) as *mut u32).write_unaligned(x6);
	}
}

/// `po_waits_on`.
pub(super) unsafe fn i8020151e07b9562b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: bool, x5: R<2>, x6: R<4>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = Z2;
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t2, 128);
		let t4 = splat(x7);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let mut t6 = Z2;
		let t7 = splat(x7);
		let t8 = ceq_r(t7, x2);
		let t9 = shr64(x3, (x7 as u64) as u32);
		let t10 = splat(1u32);
		let t11 = lo(t9) & t10;
		let t12 = eq64(cat_w(t11, Z2), splat64(0u64));
		let t13: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x4 { u32::MAX } else { 0 }), t12[r])));
		let t14 = t8 | t13;
		let t15 = t0 & !t14;
		let mut t16: R<2> = t14;
		if any(&t15) {
			let t17 = splat(x7);
			let t18 = i3979a973b564007c(l, lid0, t15, x0, x1b, x1i, t17);
			let t19 = !t18;
			t16 = bsl_r(t15, t19, t16);
		}
		let t20 = t0 & t16;
		if any(&t20) {
			t6 = t6 | t20;
		}
		let t21: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
		if any(&t21) {
			let t22 = t21 & x5;
			if any(&t22) {
				let t23 = splat(x7);
				let t24 = i03a0909294a60189(l, lid0, t22, x0, x1b, x1i, t23);
				let t25 = eq64(t24, x6);
				let t26 = t22 & t25;
				{
					let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t26, t27, res);
					live = live & !t26;
				}
				let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t22[r], live[r]), t6[r])));
				if any(&t28) {
					t6 = t6 | t28;
				}
			}
			let t29: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t21[r], live[r]), t6[r])));
			if any(&t29) {
				x8 = 0u32;
				let t30 = splat(x7);
				x9 = i56fe35dc4b42b2c4(l, lid0, t29, x0, x1b, x1i, t30);
				let mut t31 = t29;
				loop {
					let t32 = splat(x8);
					let t33 = clt_r(t32, x9);
					t31 = t31 & t33;
					if !any(&t31) { break; }
					let t34 = splat(x7);
					let t35 = i091df44beb712229(l, lid0, t31, x0, x1b, x1i, t34, x8, &mut x10);
					let t36 = ceq_r(t35, t10);
					let t37 = eq64(x10, x6);
					let t38 = t36 & t37;
					let t39 = t31 & t38;
					{
						let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t39, t40, res);
						live = live & !t39;
					}
					let t41 = t31 & live;
					let t42 = x8;
					x8 = x8.wrapping_add(1u32);
					t31 = t31 & live;
				}
			}
		}
		let t43 = t0 & live;
		let t44 = x7;
		x7 = x7.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t45, res);
		live = live & !live;
	}
	res
}

/// `sk_register`.
pub(super) unsafe fn i8023114378e37f59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3 = x1 * t2;
		let t4 = splat(x2);
		let t5 = t3 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z2;
		let t11 = words2(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z2;
		let t13 = cgt_r(t10, t12);
		let t14 = t0 & t13;
		{
			let t15 = splat((x2 as u8) as u32);
			res = bsl_r(t14, t15, res);
			live = live & !t14;
		}
		let t16 = t0 & live;
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `ch_pv_key`.
pub(super) unsafe fn i808c742637b2f003(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: &mut R<4>, x5: &mut R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
		let t6: R<4>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(x1);
			let t9 = words2(t5);
			let mut t10 = [0u32; 16];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				let t13: u64 = t12 as u64;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t6 = regs4(t10);
		} else {
			t6 = i1e933406717761bf(l, lid0, t2, x1, t5);
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t2, t6, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		let t14 = splat64(((-2i32) as i64) as u64);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(t2, t14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		live = live & !t2;
	}
	if any(&live) {
		let t15 = i13051206617fb895(l, lid0, live, x0, x3);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, t15, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		let t16 = i01879d3765351561(l, lid0, live, x0, x3);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
	}
}

/// `sk_register`.
pub(super) unsafe fn i80c36ebfa4a2e5c8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `sk_log2_q30`.
pub(super) unsafe fn i80d8433f1d113168(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x3] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x0i);
	let t1 = splat64(x0b as usize as u64) + cat_w(t0, Z2);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = i0cfeab65699c236e(l, lid0, live, t2);
	let t4: R<2> = lo(t3);
	x1 = splat64(63u64) - cat_w(t4, Z2);
	let t5: R<2> = lo(x0i);
	let t6 = splat64(x0b as usize as u64) + cat_w(t5, Z2);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = shl64(t7, 30u64 as u32);
	let t9: R<2> = lo(x1);
	x2 = shrv64(t8, t9);
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		let t10 = x2 * x2;
		x2 = shr64(t10, 30u64 as u32);
		x3 = shl64(x3, 1u64 as u32);
		let t11 = ge64(x2, splat64(1u64.wrapping_shl(31u64 as u32)));
		let t12 = live & t11;
		{
			let t13 = shr64(x2, 1u64 as u32);
			x2 = bsl_w(t12, t13, x2);
			let t14 = x3 | splat64(1u64);
			x3 = bsl_w(t12, t14, x3);
		}
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16 = shl64(x1, 30u64 as u32);
	res = t16 | x3;
	return res;
}

/// `ranged_get`.
pub(super) unsafe fn i80d994ca27dbd6c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = live & t17;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		let t23: R<4>;
		let t24 = bits(&t18);
		if t24.count_ones() <= 2 {
			let t25 = words4(t22);
			let t26 = words2(x6);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as u64 as usize as *const u8, t26[j]);
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t23 = regs4(t27);
		} else {
			t23 = i9429ea1a8ac414d9(l, lid0, t18, t22, x6);
		}
		res = bsl_w(t18, t23, res);
		live = live & !t18;
	}
	if any(&live) {
		let t31 = splat(2u32);
		let t32 = t31 * x5;
		let t33 = splat(64u32);
		let t34 = t32 * t33;
		let t35: R<2> = lo(t34);
		let t36 = x4 + cat_w(t35, Z2);
		let t37: R<4>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = words4(t36);
			let t40 = words2(x6);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				let t44: u64 = t43 as u64;
				t41[j] = t44 as u32;
				t41[8 + j] = (t44 >> 32) as u32;
			}
			t37 = regs4(t41);
		} else {
			t37 = i9429ea1a8ac414d9(l, lid0, live, t36, x6);
		}
		x7 = t37;
		let t45 = t31 * x5;
		let t46 = t45 + t16;
		let t47 = t46 * t33;
		let t48: R<2> = lo(t47);
		let t49 = x4 + cat_w(t48, Z2);
		let t50: R<4>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = words4(t49);
			let t53 = words2(x6);
			let mut t54 = [0u32; 16];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, t53[j]);
				let t57: u64 = t56 as u64;
				t54[j] = t57 as u32;
				t54[8 + j] = (t57 >> 32) as u32;
			}
			t50 = regs4(t54);
		} else {
			t50 = i9429ea1a8ac414d9(l, lid0, live, t49, x6);
		}
		x8 = t50;
		let t58 = x3 + splat64(4u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
		let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<2> = lo(t60);
		let t62 = shlv64(x7, t61);
		let t63 = t62 | x8;
		res = bsl_w(live, t63, res);
		live = live & !live;
	}
	res
}

/// `wv_xown`.
pub(super) unsafe fn i8108d3fbc5d3a1ac(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x2 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x2, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 144);
		let t12: R<2>;
		let t13 = bits(&t8);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i781c451ddbdf025e(l, lid0, t8, t11, x1);
		}
		let t19 = splat(2u32);
		let t20 = ceq_r(t12, t19);
		t9 = bsl_r(t8, t20, t9);
	}
	let t21 = ix_on(live, t0);
	let t22 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t21, 144);
	let t23 = splat(12u32);
	let t24 = x1 + t23;
	let t25: R<2> = lo(t24);
	let t26 = t22 + cat_w(t25, Z2);
	let t27 = lda_u32(t26, live);
	let t28 = splat(536870912u32);
	let t29 = t27 & t28;
	let t30 = Z2;
	let t31 = cne_r(t29, t30);
	let t32 = t9 | t31;
	let t33 = live & !t32;
	let mut t34: R<2> = t32;
	if any(&t33) {
		let t35 = ix_on(t33, t0);
		let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 144);
		let t37: R<2>;
		let t38 = bits(&t33);
		if t38.count_ones() <= 2 {
			let t39 = words4(t36);
			let t40 = words2(x2);
			let mut t41 = [0u32; 8];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
				let t44 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t43, t40[j]);
				t41[j] = t44;
			}
			t37 = regs2(t41);
		} else {
			t37 = i8ccf176cc15ae152(l, lid0, t33, t36, x0b.wrapping_add(40u64 as usize), x0i, x2);
		}
		let t45 = cne_r(t37, t6);
		t34 = bsl_r(t33, t45, t34);
	}
	res = t34;
	return res;
}

/// `st_col`.
#[inline]
pub(super) unsafe fn i810d499c41928af9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i813e3ae44051dae3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t0.as_ptr().add(0)), vld1q_u32(t0.as_ptr().add(4))]);
	return res;
}


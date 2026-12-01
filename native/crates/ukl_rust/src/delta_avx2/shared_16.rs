//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_group_emit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48fcf99ce2b09a1(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z1; 10];
	let mut x11 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[0])]);
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<1>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 8];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14: R<1> = R(core::array::from_fn(|r| vldw_u8((t13 as *const u8).add(8 * r))));
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(t15[0], x7[0])]);
			let t17: R<1> = R([vaddq_u32(t16[0], t10[0])]);
			let t18 = words1(t17);
			stjf_u8(t14, |j| (x1 as *mut u8).add(t18[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t19 = live;
		loop {
			let t20 = iota(x8);
			let t21 = splat(256u32);
			let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
			t19 = R([vandq_u32(t19[0], t22[0])]);
			if !any(&t19) { break; }
			let t23 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t24: R<1>;
			if all(&t19) {
				t24 = R(core::array::from_fn(|r| vldw_u8((t23 as *const u8).add(8 * r))));
			} else {
				let t25 = ix_on(t19, t20);
				t24 = ld_u8(x0.wrapping_add(80usize) as *const u8, t25, 1);
			}
			let t26 = splat(x2);
			let t27: R<1> = R([vaddq_u32(t26[0], x7[0])]);
			let t28: R<1> = R([vaddq_u32(t27[0], t20[0])]);
			let t29 = words1(t28);
			stj_u8(t19, t24, |j| (x1 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t19[0], live[0])]);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t31 = splat(256u32);
	x7 = R([vaddq_u32(x7[0], t31[0])]);
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t32 = iota(x10);
		let t33: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t34 = Z2;
		let t35: R<1> = R([vmvnq_u32(t33[0])]);
		if any(&t33) {
			let mut t36: R<1>;
			if all(&t33) {
				let t37 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t36 = R([vld1q_u32(t37.add(0))]);
			} else {
				let t38 = ix_on(t33, t32);
				let t39 = x0.wrapping_add(336usize) as *const u32;
				let mut t40 = Z1;
				let t41 = words1(t38);
				t40 = ldj_u32(|j| t39.add(t41[j] as usize) as *const u8);
				t36 = t40;
			}
			let t42 = sx64(t36);
			let t43: R<2>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
				let mut t46 = [0u32; 16];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i421b93e78ad0d1d4(l, lid0, ((t45[8 + j] as u64) << 32 | t45[j] as u64) as i64);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[8 + j] = (t49 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 16], R<2>>(t46);
			} else {
				t43 = i6754608daadf64a0(l, lid0, t33, t42);
			}
			t34 = R(core::array::from_fn(|r| vbslq_u32(t33[0], t43[r], t34[r])));
		}
		{
			let t50 = splat64(0u64);
			t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t50[r], t34[r])));
		}
		x11 = t34;
		let t51: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t52 = Z1;
		let t53: R<1> = R([vmvnq_u32(t51[0])]);
		if any(&t51) {
			let t54: R<1>;
			let t55 = bits(&t51);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t57 = [0u32; 8];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t56[8 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = t59;
				}
				t54 = core::mem::transmute::<[u32; 8], R<1>>(t57);
			} else {
				t54 = ibbee39a3eaa4acd2(l, lid0, t51, x11);
			}
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t2[0], t52[0])]);
		}
		let t60 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t52, x3, x4, arg8);
		let t61 = iota(0u32);
		x12_0 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t61, 8);
		x12_4 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 8);
		let t62: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let t63: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t62[0])]);
		{
			let t64 = splat(x2);
			let t65: R<1> = R([vaddq_u32(t64[0], x7[0])]);
			let t66: R<1> = R([vaddq_u32(t65[0], x12_0[0])]);
			let t67: R<1>;
			let t68 = bits(&t63);
			if t68.count_ones() <= 2 {
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(t66);
				let t70 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t71 = [0u32; 8];
				let mut t72 = t68;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = ic5de1b2bef998174(l, lid0, x1, t69[j], (t70[8 + j] as u64) << 32 | t70[j] as u64);
					t71[j] = t73;
				}
				t67 = core::mem::transmute::<[u32; 8], R<1>>(t71);
			} else {
				t67 = iea1ff49f07fdfdc2(l, lid0, t63, x1, t66, x11);
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = ib74f182592f6f703(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t74: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t75 = i421b93e78ad0d1d4(l, lid0, t74);
			let t76 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t75);
			let t77: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t78 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t77);
			x14 = x14.wrapping_add(t76.wrapping_add(t78));
			let t79 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t80: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t81: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t80[0])]);
		{
			let t82 = splat(x2);
			let t83: R<1> = R([vaddq_u32(t82[0], x7[0])]);
			let t84: R<1>;
			let t85 = bits(&t81);
			let t86 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
			let mut t87 = [0u32; 8];
			let mut t88 = t85;
			while t88 != 0 {
				let j = t88.trailing_zeros() as usize;
				t88 &= t88 - 1;
				let t89 = ic5de1b2bef998174(l, lid0, x1, t86[j], x13 as u64);
				t87[j] = t89;
			}
			t84 = core::mem::transmute::<[u32; 8], R<1>>(t87);
			x16 = t84;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t90: R<2>;
				let t91 = bits(&t81);
				let mut t92 = [0u32; 16];
				let mut t93 = t91;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t95 = i421b93e78ad0d1d4(l, lid0, t94);
					let t96: u64 = t95;
					t92[j] = t96 as u32;
					t92[8 + j] = (t96 >> 32) as u32;
				}
				t90 = core::mem::transmute::<[u32; 16], R<2>>(t92);
				let t97: R<1>;
				let t98 = bits(&t81);
				let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
				let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t90);
				let mut t101 = [0u32; 8];
				let mut t102 = t98;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ic5de1b2bef998174(l, lid0, x1, t99[j], (t100[8 + j] as u64) << 32 | t100[j] as u64);
					t101[j] = t103;
				}
				t97 = core::mem::transmute::<[u32; 8], R<1>>(t101);
				let t104: R<1>;
				let t105 = bits(&t81);
				let t106 = core::mem::transmute::<R<1>, [u32; 8]>(t97);
				let mut t107 = [0u32; 8];
				let mut t108 = t105;
				while t108 != 0 {
					let j = t108.trailing_zeros() as usize;
					t108 &= t108 - 1;
					let t109: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t110 = ic5de1b2bef998174(l, lid0, x1, t106[j], t109);
					t107[j] = t110;
				}
				t104 = core::mem::transmute::<[u32; 8], R<1>>(t107);
				x16 = t104;
				let t111 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t112 = splat(x14);
		res = R([vaddq_u32(x7[0], t112[0])]);
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t113 = iota(x20);
			let t114 = splat(x18);
			let t115: R<1> = R([vcltq_u32(t113[0], t114[0])]);
			if !all(&t115) { break; }
			let t116 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t117 = ne64(t116, splat64((-1i64) as u64));
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t119 = lt64s(splat64(0i64 as u64), t118);
			let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
			let mut t121 = Z1;
			let t122: R<1> = R([vmvnq_u32(t120[0])]);
			{
				let t123 = splat(1u32);
				t121 = R([vbslq_u32(t120[0], t123[0], t121[0])]);
			}
			{
				t121 = R([vbslq_u32(t122[0], t2[0], t121[0])]);
			}
			x19 = R([vaddq_u32(x19[0], t121[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let mut t124 = live;
		loop {
			let t125 = bits(&t124);
			if t125.count_ones() <= 2 {
				let mut t126 = t125;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let mut x19_j: u32 = t127[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t128: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t128 {
							t128 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t129: u32;
						if t128 {
							t129 = 1u32;
						} else {
							t129 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t129);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t130 = words1(x19);
					t130[j] = x19_j as u32;
					x19 = regs1(t130);
				}
				break;
			}
			let t131 = iota(x20);
			let t132 = splat(x18);
			let t133: R<1> = R([vcltq_u32(t131[0], t132[0])]);
			t124 = R([vandq_u32(t124[0], t133[0])]);
			if !any(&t124) { break; }
			let t134 = ix_on(t124, t131);
			let t135 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t134, 16);
			let t136 = ne64(t135, splat64((-1i64) as u64));
			let t137 = ix_on(t124, t131);
			let t138 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t137, 16);
			let t139 = lt64s(splat64(0i64 as u64), t138);
			let t140: R<1> = R([vandq_u32(t136[0], t139[0])]);
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t124[0], t140[0])]);
			let t143: R<1> = R([vbicq_u32(t124[0], t140[0])]);
			{
				let t144 = splat(1u32);
				t141 = R([vbslq_u32(t142[0], t144[0], t141[0])]);
			}
			{
				t141 = R([vbslq_u32(t143[0], t2[0], t141[0])]);
			}
			let t145: R<1> = R([vaddq_u32(x19[0], t141[0])]);
			x19 = R([vbslq_u32(t124[0], t145[0], x19[0])]);
			let t146: R<1> = R([vandq_u32(t124[0], live[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let t147 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t147);
		let t148: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t149: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t148[0])]);
		{
			let t150 = splat(x2);
			let t151: R<1> = R([vaddq_u32(t150[0], x7[0])]);
			let t152: R<1>;
			let t153 = bits(&t149);
			let t154 = core::mem::transmute::<R<1>, [u32; 8]>(t151);
			let t155 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
			let mut t156 = [0u32; 8];
			let mut t157 = t153;
			while t157 != 0 {
				let j = t157.trailing_zeros() as usize;
				t157 &= t157 - 1;
				let t158 = ic5de1b2bef998174(l, lid0, x1, t154[j], (t155[j] as usize).wrapping_mul(1) as u64);
				t156[j] = t158;
			}
			t152 = core::mem::transmute::<[u32; 8], R<1>>(t156);
		}
		let t159 = cat_w(lo(x19), Z1);
		let t160 = ibbee39a3eaa4acd2(l, lid0, splat(u32::MAX), t159);
		x7 = R([vaddq_u32(x7[0], t160[0])]);
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t161 = iota(x22);
			let t162 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t163 = ne64(t162, splat64((-1i64) as u64));
			let t164 = splat(x18);
			let t165: R<1> = R([vcltq_u32(t161[0], t164[0])]);
			let t166: R<1> = R([vandq_u32(t165[0], t163[0])]);
			let t167 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t168 = lt64s(splat64(0i64 as u64), t167);
			x23 = R([vandq_u32(t166[0], t168[0])]);
			let mut t169 = Z1;
			let t170: R<1> = R([vmvnq_u32(x23[0])]);
			if any(&x23) {
				let t171 = ix_on(x23, t161);
				let t172 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t171, 16);
				let t173: R<1>;
				let t174 = bits(&x23);
				if t174.count_ones() <= 2 {
					let t175 = core::mem::transmute::<R<2>, [u32; 16]>(t172);
					let mut t176 = [0u32; 8];
					let mut t177 = t174;
					while t177 != 0 {
						let j = t177.trailing_zeros() as usize;
						t177 &= t177 - 1;
						let t178 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t175[8 + j] as u64) << 32 | t175[j] as u64);
						t176[j] = t178;
					}
					t173 = core::mem::transmute::<[u32; 8], R<1>>(t176);
				} else {
					t173 = ibbee39a3eaa4acd2(l, lid0, x23, t172);
				}
				let t179 = ix_on(x23, t161);
				let t180 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t179, 16);
				let t181: R<1>;
				let t182 = bits(&x23);
				if t182.count_ones() <= 2 {
					let t183 = core::mem::transmute::<R<2>, [u32; 16]>(t180);
					let mut t184 = [0u32; 8];
					let mut t185 = t182;
					while t185 != 0 {
						let j = t185.trailing_zeros() as usize;
						t185 &= t185 - 1;
						let t186 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t183[8 + j] as u64) << 32 | t183[j] as u64);
						t184[j] = t186;
					}
					t181 = core::mem::transmute::<[u32; 8], R<1>>(t184);
				} else {
					t181 = ibbee39a3eaa4acd2(l, lid0, x23, t180);
				}
				let t187: R<1> = R([vaddq_u32(t173[0], t181[0])]);
				t169 = R([vbslq_u32(x23[0], t187[0], t169[0])]);
			}
			{
				t169 = R([vbslq_u32(t170[0], t2[0], t169[0])]);
			}
			let t188 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t169, x3, x4, arg8);
			let t189 = iota(0u32);
			x24_0 = ld_u32((t188.as_ptr() as *const u8) as *const u8, t189, 8);
			x24_4 = ld_u32((t188.as_ptr() as *const u8).wrapping_add(4) as *const u8, t189, 8);
			let t190: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[0])]);
			if any(&t190) {
				let t191 = splat(x2);
				let t192: R<1> = R([vaddq_u32(t191[0], x7[0])]);
				let t193: R<1> = R([vaddq_u32(t192[0], x24_0[0])]);
				let t194 = ix_on(t190, t161);
				let t195 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t194, 16);
				let t196: R<1>;
				let t197 = bits(&t190);
				if t197.count_ones() <= 2 {
					let t198 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
					let t199 = core::mem::transmute::<R<2>, [u32; 16]>(t195);
					let mut t200 = [0u32; 8];
					let mut t201 = t197;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = ic5de1b2bef998174(l, lid0, x1, t198[j], (t199[8 + j] as u64) << 32 | t199[j] as u64);
						t200[j] = t202;
					}
					t196 = core::mem::transmute::<[u32; 8], R<1>>(t200);
				} else {
					t196 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t193, t195);
				}
				let t203 = ix_on(t190, t161);
				let t204 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t203, 16);
				let t205: R<1>;
				let t206 = bits(&t190);
				if t206.count_ones() <= 2 {
					let t207 = core::mem::transmute::<R<1>, [u32; 8]>(t196);
					let t208 = core::mem::transmute::<R<2>, [u32; 16]>(t204);
					let mut t209 = [0u32; 8];
					let mut t210 = t206;
					while t210 != 0 {
						let j = t210.trailing_zeros() as usize;
						t210 &= t210 - 1;
						let t211 = ic5de1b2bef998174(l, lid0, x1, t207[j], (t208[8 + j] as u64) << 32 | t208[j] as u64);
						t209[j] = t211;
					}
					t205 = core::mem::transmute::<[u32; 8], R<1>>(t209);
				} else {
					t205 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t196, t204);
				}
			}
			x7 = R([vaddq_u32(x7[0], x24_4[0])]);
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t212: *const u8;
	if x25 {
		t212 = x0.wrapping_add(2384usize);
	} else {
		t212 = x0.wrapping_add(51536usize);
	}
	x26 = t212;
	let t213: u32;
	if x25 {
		t213 = 4096u32;
	} else {
		t213 = 8192u32;
	}
	x27 = t213;
	x28 = t2;
	x29 = x3;
	loop {
		let t214 = iota(x29);
		let t215 = splat(x27);
		let t216: R<1> = R([vcltq_u32(t214[0], t215[0])]);
		if !all(&t216) { break; }
		let t217 = (x26 as *const u32).add(x29 as usize);
		let t218: R<1> = R([vld1q_u32(t217.add(0))]);
		let t219: R<1> = R([vcneq_u32(t218[0], t2[0])]);
		let mut t220 = Z1;
		let t221: R<1> = R([vmvnq_u32(t219[0])]);
		{
			let t222 = splat(1u32);
			t220 = R([vbslq_u32(t219[0], t222[0], t220[0])]);
		}
		{
			t220 = R([vbslq_u32(t221[0], t2[0], t220[0])]);
		}
		x28 = R([vaddq_u32(x28[0], t220[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let mut t223 = live;
	loop {
		let t224 = bits(&t223);
		if t224.count_ones() <= 2 {
			let mut t225 = t224;
			while t225 != 0 {
				let j = t225.trailing_zeros() as usize;
				t225 &= t225 - 1;
				let t226 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
				let mut x28_j: u32 = t226[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t227: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t227 = 1u32;
					} else {
						t227 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t227);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t228 = words1(x28);
				t228[j] = x28_j as u32;
				x28 = regs1(t228);
			}
			break;
		}
		let t229 = iota(x29);
		let t230 = splat(x27);
		let t231: R<1> = R([vcltq_u32(t229[0], t230[0])]);
		t223 = R([vandq_u32(t223[0], t231[0])]);
		if !any(&t223) { break; }
		let mut t232: R<1>;
		if all(&t223) {
			let t233 = (x26 as *const u32).add(x29 as usize);
			t232 = R([vld1q_u32(t233.add(0))]);
		} else {
			let t234 = ix_on(t223, t229);
			let t235 = x26 as *const u32;
			let mut t236 = Z1;
			let t237 = words1(t234);
			t236 = ldj_u32(|j| t235.add(t237[j] as usize) as *const u8);
			t232 = t236;
		}
		let t238: R<1> = R([vcneq_u32(t232[0], t2[0])]);
		let mut t239 = Z1;
		let t240: R<1> = R([vandq_u32(t223[0], t238[0])]);
		let t241: R<1> = R([vbicq_u32(t223[0], t238[0])]);
		{
			let t242 = splat(1u32);
			t239 = R([vbslq_u32(t240[0], t242[0], t239[0])]);
		}
		{
			t239 = R([vbslq_u32(t241[0], t2[0], t239[0])]);
		}
		let t243: R<1> = R([vaddq_u32(x28[0], t239[0])]);
		x28 = R([vbslq_u32(t223[0], t243[0], x28[0])]);
		let t244: R<1> = R([vandq_u32(t223[0], live[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let t245 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t245);
	let t246: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t247: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t246[0])]);
	{
		let t248 = splat(x2);
		let t249: R<1> = R([vaddq_u32(t248[0], x7[0])]);
		let t250: R<1>;
		let t251 = bits(&t247);
		let t252 = core::mem::transmute::<R<1>, [u32; 8]>(t249);
		let t253 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
		let mut t254 = [0u32; 8];
		let mut t255 = t251;
		while t255 != 0 {
			let j = t255.trailing_zeros() as usize;
			t255 &= t255 - 1;
			let t256 = ic5de1b2bef998174(l, lid0, x1, t252[j], (t253[j] as usize).wrapping_mul(1) as u64);
			t254[j] = t256;
		}
		t250 = core::mem::transmute::<[u32; 8], R<1>>(t254);
		x30 = t250;
		if x25 {
			let t257: R<2>;
			let t258 = bits(&t247);
			let mut t259 = [0u32; 16];
			let mut t260 = t258;
			while t260 != 0 {
				let j = t260.trailing_zeros() as usize;
				t260 &= t260 - 1;
				let t261 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t262: u64 = t261;
				t259[j] = t262 as u32;
				t259[8 + j] = (t262 >> 32) as u32;
			}
			t257 = core::mem::transmute::<[u32; 16], R<2>>(t259);
			let t263: R<1>;
			let t264 = bits(&t247);
			let t265 = core::mem::transmute::<R<1>, [u32; 8]>(x30);
			let t266 = core::mem::transmute::<R<2>, [u32; 16]>(t257);
			let mut t267 = [0u32; 8];
			let mut t268 = t264;
			while t268 != 0 {
				let j = t268.trailing_zeros() as usize;
				t268 &= t268 - 1;
				let t269 = ic5de1b2bef998174(l, lid0, x1, t265[j], (t266[8 + j] as u64) << 32 | t266[j] as u64);
				t267[j] = t269;
			}
			t263 = core::mem::transmute::<[u32; 8], R<1>>(t267);
		}
	}
	let t270 = cat_w(lo(x28), Z1);
	let t271 = ibbee39a3eaa4acd2(l, lid0, splat(u32::MAX), t270);
	let t272: u32;
	if x25 {
		let t273 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t272 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t273);
	} else {
		t272 = 0u32;
	}
	let t274 = splat(t272);
	let t275: R<1> = R([vaddq_u32(t271[0], t274[0])]);
	x7 = R([vaddq_u32(x7[0], t275[0])]);
	res = ia01531419c4b9ef8(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `k0_term`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic49de5321d8bea5c(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = ie25ff1a8c290d453(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ie8a881b8ff706423(l, lid0, t2, &mut (*x0), x2);
		let t4 = cat_w(lo(x2), Z1);
		let t5 = splat64(0i64 as u64);
		i8a6df3dfa18763b3(l, lid0, t2, x1b, x1i, 3u32, (*x0)[21], t4, t3, 0i64, t5, t5);
	}
	let t6: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t6) {
		let t7 = splat(46u32);
		let t8: R<1> = R([vceqq_u32(x4[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		if any(&t9) {
			let t10 = idc180c11ec9ead05(l, lid0, t9, &mut (*x0), x2);
			let t11 = Z1;
			let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t9[0], t12[0])]);
			if any(&t13) {
				let mut t14 = t13;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t14[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					res = R([vbslq_u32(t14[0], t11[0], res[0])]);
					live = R([vbicq_u32(live[0], t14[0])]);
					t14 = R([vandq_u32(t14[0], live[0])]);
					if any(&t14) {
						let t15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t14 = R([vandq_u32(t14[0], t15[0])]);
					}
					if !any(&t14) { break; }
				}
			}
			let t16: R<1> = R([vandq_u32(t9[0], live[0])]);
			if any(&t16) {
				let t17 = idc180c11ec9ead05(l, lid0, t16, &mut (*x0), x2);
				let t18 = cat_w(lo(x2), Z1);
				let t19 = cat_w(lo(t17), Z1);
				let t20 = splat64(0i64 as u64);
				i8a6df3dfa18763b3(l, lid0, t16, x1b, x1i, 4u32, (*x0)[21], t18, t19, 0i64, t20, t20);
			}
		}
		let t21: R<1> = R([vbicq_u32(t6[0], t8[0])]);
		if any(&t21) {
			let t22 = splat(44u32);
			let t23: R<1> = R([vceqq_u32(x4[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t21[0], t23[0])]);
			if any(&t24) {
				let t25 = idc587d40ce488aea(l, lid0, t24, &mut (*x0), x2, &mut x5);
				let t26: R<1> = R([vmvnq_u32(t25[0])]);
				let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
				if any(&t27) {
					let mut t28 = t27;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t28[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t29 = splat(1u32);
						res = R([vbslq_u32(t28[0], t29[0], res[0])]);
						live = R([vbicq_u32(live[0], t28[0])]);
						t28 = R([vandq_u32(t28[0], live[0])]);
						if any(&t28) {
							let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t28 = R([vandq_u32(t28[0], t30[0])]);
						}
						if !any(&t28) { break; }
					}
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = cat_w(lo(x2), Z1);
					let t33 = splat64(0i64 as u64);
					i8a6df3dfa18763b3(l, lid0, t31, x1b, x1i, 5u32, (*x0)[21], t32, x5, 0i64, t33, t33);
				}
			}
			let t34: R<1> = R([vbicq_u32(t21[0], t23[0])]);
			if any(&t34) {
				let t35 = splat(43u32);
				let t36: R<1> = R([vceqq_u32(x4[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				if any(&t37) {
					let t38 = cat_w(lo(x2), Z1);
					let t39 = splat64(0i64 as u64);
					i8a6df3dfa18763b3(l, lid0, t37, x1b, x1i, 6u32, (*x0)[21], t38, t39, 0i64, t39, t39);
				}
				let t40: R<1> = R([vbicq_u32(t34[0], t36[0])]);
				if any(&t40) {
					let mut t41 = t40;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t41[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t42 = splat(2u32);
						res = R([vbslq_u32(t41[0], t42[0], res[0])]);
						live = R([vbicq_u32(live[0], t41[0])]);
						t41 = R([vandq_u32(t41[0], live[0])]);
						if any(&t41) {
							let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t41 = R([vandq_u32(t41[0], t43[0])]);
						}
						if !any(&t41) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t44 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t44[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4cea1b766a37e5c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = id29635c653196f5d(l, lid0, live, x0, x1, x2);
	let t0 = i278d7c4ee0d6a800(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `ukl_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4e8f11043595ce3(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `semi_change_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic50a14c65176b902(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = ib6dea6191f6242a9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib6dea6191f6242a9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `replaced_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic50f70242492a25c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13 = [[0u8; 136]; 8];
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x8, mut x10, mut x14, mut x15, mut x16, mut x19] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = i1c16358baa90b734(l, lid0, live, t0, t1);
	let t3 = splat(0i32 as u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32));
				t9[j] = t11 as u32;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12 = splat64(x2 as usize as u64);
			t7 = i1c16358baa90b734(l, lid0, live, t12, t1);
		}
		let t13: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t3[0]))]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let mut t15: bool = x1 == 4294967295u32;
			if !t15 {
				t15 = x5 == 0u32;
			}
			if t15 {
				let t16 = Z1;
				res = R([vbslq_u32(t14[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t14[0])]);
			}
			let t17: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t17) {
				x8 = Z1;
				let t18 = i1f7a77f15da9d528(l, lid0, t17, arg0, x1, x2, t1, x5);
				x10 = icb9da9d9215c0e25(l, lid0, t17, t18.as_ptr() as *const u8, 0u32);
				let mut t19 = t17;
				loop {
					let t20 = splat(4294967295u32);
					let t21: R<1> = R([vcneq_u32(x10[0], t20[0])]);
					t19 = R([vandq_u32(t19[0], t21[0])]);
					if !any(&t19) { break; }
					let t22 = ifa15c3ddd4d311e8(l, lid0, t19, arg0, x1, x10, x2, t1, x5);
					let t23: R<1> = R([vandq_u32(t19[0], t22[0])]);
					if any(&t23) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x11 = 0u32;
							loop {
								if !(x11 < x4) { break; }
								let t24: R<1> = R([vaddq_u32(x7[0], x8[0])]);
								let t25 = splat(x1);
								let t26 = splat(x11);
								let t27 = i6050cb7505f316b0(l, lid0, t23, arg0, t25, x10, t26);
								let t28 = bits(&t23);
								if t28.count_ones() <= 2 {
									let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
									let t30 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
									let mut t31 = t28;
									while t31 != 0 {
										let j = t31.trailing_zeros() as usize;
										t31 &= t31 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t29[j], x11, ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64);
									}
								} else {
									let t32 = splat64(x6 as usize as u64);
									iafb49baa218721ba(l, lid0, t23, t32, t24, x11, t27);
								}
								let t33 = x11;
								x11 = x11.wrapping_add(1u32);
							}
							let t34: R<1> = R([vaddq_u32(x7[0], x8[0])]);
							let t35 = splat64(x6 as usize as u64);
							let t36 = splat((-1i32) as u32);
							i94ba7b7d4e35c103(l, lid0, t23, t35, t34, t36);
						}
						let t37 = x8;
						x8 = R([vsubq_u32(x8[0], t23[0])]);
					}
					let t38: R<1> = R([vandq_u32(t19[0], live[0])]);
					x10 = icb9da9d9215c0e25(l, lid0, t38, t18.as_ptr() as *const u8, 0u32);
				}
				res = R([vbslq_u32(t17[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
		}
		if any(&live) {
			if ((x1) == (4294967295u32)) {
				if ((x6) != (((0u64) as u64 as usize as *const u8))) {
					x12 = 0u32;
					loop {
						if !(x12 < x4) { break; }
						let t39: R<2>;
						let t40 = bits(&live);
						if t40.count_ones() <= 2 {
							let mut t41 = [0u32; 16];
							let mut t42 = t40;
							while t42 != 0 {
								let j = t42.trailing_zeros() as usize;
								t42 &= t42 - 1;
								let t43 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x12);
								let t44: u64 = t43 as u64;
								t41[j] = t44 as u32;
								t41[8 + j] = (t44 >> 32) as u32;
							}
							t39 = core::mem::transmute::<[u32; 16], R<2>>(t41);
						} else {
							let t45 = splat64(x2 as usize as u64);
							let t46 = splat(x12);
							t39 = ida10d64194e4ab8c(l, lid0, live, t45, t1, t46);
						}
						let t47 = bits(&live);
						if t47.count_ones() <= 2 {
							let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
							let mut t50 = t47;
							while t50 != 0 {
								let j = t50.trailing_zeros() as usize;
								t50 &= t50 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t48[j], x12, ((t49[8 + j] as u64) << 32 | t49[j] as u64) as i64);
							}
						} else {
							let t51 = splat64(x6 as usize as u64);
							iafb49baa218721ba(l, lid0, live, t51, x7, x12, t39);
						}
						let t52 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t53 = splat64(x6 as usize as u64);
					let t54 = splat(1i32 as u32);
					i94ba7b7d4e35c103(l, lid0, live, t53, x7, t54);
				}
				let t55 = splat(1u32);
				res = R([vbslq_u32(live[0], t55[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t56 = i1f7a77f15da9d528(l, lid0, live, arg0, x1, x2, t1, x5);
				let t57 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 136); } }
				x14 = icb9da9d9215c0e25(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t58 = live;
				loop {
					let t59 = splat(4294967295u32);
					let t60: R<1> = R([vcneq_u32(x14[0], t59[0])]);
					t58 = R([vandq_u32(t58[0], t60[0])]);
					if !any(&t58) { break; }
					let t61 = ifa15c3ddd4d311e8(l, lid0, t58, arg0, x1, x14, x2, t1, x4);
					let t62: R<1> = R([vandq_u32(t58[0], t61[0])]);
					{
						let t63 = Z1;
						res = R([vbslq_u32(t62[0], t63[0], res[0])]);
						live = R([vbicq_u32(live[0], t62[0])]);
					}
					let t64: R<1> = R([vandq_u32(t58[0], live[0])]);
					x14 = icb9da9d9215c0e25(l, lid0, t64, x13.as_mut_ptr() as *const u8, 0u32);
					t58 = R([vandq_u32(t58[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t65 = i1f7a77f15da9d528(l, lid0, live, arg0, x1, x2, t1, x5);
						let t66 = core::mem::transmute::<R<1>, [u32; 8]>(live);
						for j in 0..8 { if t66[j] != 0 { core::ptr::copy(((t65.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 136); } }
						x16 = icb9da9d9215c0e25(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t67 = live;
						loop {
							let t68 = splat(4294967295u32);
							let t69: R<1> = R([vcneq_u32(x16[0], t68[0])]);
							t67 = R([vandq_u32(t67[0], t69[0])]);
							if !any(&t67) { break; }
							let t70 = ifa15c3ddd4d311e8(l, lid0, t67, arg0, x1, x16, x2, t1, x5);
							let t71: R<1> = R([vandq_u32(t67[0], t70[0])]);
							if any(&t71) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x17 = 0u32;
									loop {
										if !(x17 < x4) { break; }
										let t72: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t73 = splat(x1);
										let t74 = splat(x17);
										let t75 = i6050cb7505f316b0(l, lid0, t71, arg0, t73, x16, t74);
										let t76 = bits(&t71);
										if t76.count_ones() <= 2 {
											let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
											let t78 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
											let mut t79 = t76;
											while t79 != 0 {
												let j = t79.trailing_zeros() as usize;
												t79 &= t79 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t77[j], x17, ((t78[8 + j] as u64) << 32 | t78[j] as u64) as i64);
											}
										} else {
											let t80 = splat64(x6 as usize as u64);
											iafb49baa218721ba(l, lid0, t71, t80, t72, x17, t75);
										}
										let t81 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t82: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t83 = splat64(x6 as usize as u64);
									let t84 = splat((-1i32) as u32);
									i94ba7b7d4e35c103(l, lid0, t71, t83, t82, t84);
								}
								let t85 = x15;
								x15 = R([vsubq_u32(x15[0], t71[0])]);
							}
							let t86: R<1> = R([vandq_u32(t67[0], live[0])]);
							x16 = icb9da9d9215c0e25(l, lid0, t86, x13.as_mut_ptr() as *const u8, 0u32);
						}
					} else {
						x18 = 0u32;
						let t87: R<1>;
						let t88 = bits(&live);
						if t88.count_ones() <= 2 {
							let mut t89 = [0u32; 8];
							let mut t90 = t88;
							while t90 != 0 {
								let j = t90.trailing_zeros() as usize;
								t90 &= t90 - 1;
								let t91 = i98acd104ae3a4b06(l, lid0, splat(u32::MAX), arg0, x1);
								t89[j] = t91;
							}
							t87 = core::mem::transmute::<[u32; 8], R<1>>(t89);
						} else {
							let t92 = i98acd104ae3a4b06(l, lid0, live, arg0, x1);
							t87 = splat(t92);
						}
						x19 = t87;
						loop {
							let t93 = splat(x18);
							let t94: R<1> = R([vcltq_u32(t93[0], x19[0])]);
							let t95: R<1> = R([vandq_u32(t94[0], live[0])]);
							if !any(&t95) { break; }
							let t96 = iea29cdd0c2d0963c(l, lid0, live, arg0, x1, x18);
							let t97: R<1> = R([vandq_u32(live[0], t96[0])]);
							{
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t98: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t99 = i98ce3111c6351c97(l, lid0, t97, arg0, x1, x18, x20);
										let t100 = bits(&t97);
										if t100.count_ones() <= 2 {
											let t101 = core::mem::transmute::<R<1>, [u32; 8]>(t98);
											let t102 = core::mem::transmute::<R<2>, [u32; 16]>(t99);
											let mut t103 = t100;
											while t103 != 0 {
												let j = t103.trailing_zeros() as usize;
												t103 &= t103 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t101[j], x20, ((t102[8 + j] as u64) << 32 | t102[j] as u64) as i64);
											}
										} else {
											let t104 = splat64(x6 as usize as u64);
											iafb49baa218721ba(l, lid0, t97, t104, t98, x20, t99);
										}
										let t105 = x20;
										x20 = x20.wrapping_add(1u32);
									}
									let t106: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t107 = splat64(x6 as usize as u64);
									let t108 = splat((-1i32) as u32);
									i94ba7b7d4e35c103(l, lid0, t97, t107, t106, t108);
								}
								let t109 = x15;
								x15 = R([vsubq_u32(x15[0], t97[0])]);
							}
							let t110 = x18;
							x18 = x18.wrapping_add(1u32);
						}
					}
					if ((x6) != (((0u64) as u64 as usize as *const u8))) {
						x21 = 0u32;
						loop {
							if !(x21 < x4) { break; }
							let t111: R<1> = R([vaddq_u32(x7[0], x15[0])]);
							let t112: R<2>;
							let t113 = bits(&live);
							if t113.count_ones() <= 2 {
								let mut t114 = [0u32; 16];
								let mut t115 = t113;
								while t115 != 0 {
									let j = t115.trailing_zeros() as usize;
									t115 &= t115 - 1;
									let t116 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x21);
									let t117: u64 = t116 as u64;
									t114[j] = t117 as u32;
									t114[8 + j] = (t117 >> 32) as u32;
								}
								t112 = core::mem::transmute::<[u32; 16], R<2>>(t114);
							} else {
								let t118 = splat64(x2 as usize as u64);
								let t119 = splat(x21);
								t112 = ida10d64194e4ab8c(l, lid0, live, t118, t1, t119);
							}
							let t120 = bits(&live);
							if t120.count_ones() <= 2 {
								let t121 = core::mem::transmute::<R<1>, [u32; 8]>(t111);
								let t122 = core::mem::transmute::<R<2>, [u32; 16]>(t112);
								let mut t123 = t120;
								while t123 != 0 {
									let j = t123.trailing_zeros() as usize;
									t123 &= t123 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t121[j], x21, ((t122[8 + j] as u64) << 32 | t122[j] as u64) as i64);
								}
							} else {
								let t124 = splat64(x6 as usize as u64);
								iafb49baa218721ba(l, lid0, live, t124, t111, x21, t112);
							}
							let t125 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						let t126: R<1> = R([vaddq_u32(x7[0], x15[0])]);
						let t127 = splat64(x6 as usize as u64);
						let t128 = splat(1i32 as u32);
						i94ba7b7d4e35c103(l, lid0, live, t127, t126, t128);
					}
					let t129 = splat(1u32);
					let t130: R<1> = R([vaddq_u32(x15[0], t129[0])]);
					res = R([vbslq_u32(live[0], t130[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `sk_clear_form`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic51006b3beebfbb2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
			if !all(&t3) { break; }
			let t4 = Z1;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9: R<1> = R([vcltq_u32(t7[0], t8[0])]);
			t6 = R([vandq_u32(t6[0], t9[0])]);
			if !any(&t6) { break; }
			let t10 = Z1;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15: R<1> = R([vcltq_u32(t13[0], t14[0])]);
			if !all(&t15) { break; }
			let t16 = Z1;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
			t18 = R([vandq_u32(t18[0], t21[0])]);
			if !any(&t18) { break; }
			let t22 = Z1;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24: R<1> = R([vandq_u32(t18[0], live[0])]);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic546366a8c1a5d55(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = i11147e2cfb25aaf0(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x2[0], t2[0])]);
	let t4 = ic446c714f591ebb4(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = R([t4[0]]);
	x4 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5: R<1> = R([vcltq_u32(x3[0], x4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = i5e634edca2e8a489(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = R([t7[0]]);
		let t8: R<1> = R([vsubq_u32(x3[0], x4[0])]);
		let t9 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10: R<1> = R([vmulq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vaddq_u32(x4[0], t10[0])]);
		let t12: R<1> = R([vaddq_u32(t11[0], x5[0])]);
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_vput`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `refs_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic655205f4cd1e91a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(0usize), 30u32);
	}
}

/// `merge_sketch_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6a0b01a4abd655a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i43d89b4c1f6b75f4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i43d89b4c1f6b75f4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_atomic_load`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6a60a85d1b7b2a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0 as *const u32).read_unaligned();
	return res;
}

/// `rr_nodes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c76029baab2bd9(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(32usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `parts_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `rel_continue_far`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a97ec65ebd02c0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(x4);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = splat(x2);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words1(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17: R<1> = R([vorrq_u32(t15[0], t16[0])]);
	let t18 = words1(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `drop_parts_drop_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b9d6ba740827b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7e049031eecdb1c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	let t0: R<2>;
	if ((x3) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(4u32);
		let t2: R<1> = R([vmulq_u32(t1[0], x2[0])]);
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(a1 as *const u8, t5, 1);
		let t7 = splat(x3);
		t0 = i9db8f2b4601e2adc(l, lid0, live, x0, t6, t7);
	}
	res = t0;
	return res;
}

/// `consolidate_xpasses_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7fcea7edd6fb57e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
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
					let t15: R<1>;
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
						let t23 = ida03a254b9efc8ce(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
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
								let t41 = i549883539ed5c1f2(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i549883539ed5c1f2(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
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

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8a858791d76dd34(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t2, 64);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i638e7a81910889e0(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 64);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 64);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t48, 64);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 64);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i638e7a81910889e0(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 64);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `merge_stats_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8e6ee316e6bf561(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i405af21accca9465(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i405af21accca9465(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b2a2b6cf15b18b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `refs_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c5ec104d5cbdcc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `kill_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica97e196d42c3aff(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
			} else {
				t14 = i2c6b2c14cad040fb(l, lid0, t12, x0, x6, t0);
			}
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t22: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t23 = splat(1u32);
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			let t24 = Z1;
			t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
		}
		let t25: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		x5 = R([vbslq_u32(t9[0], t25[0], x5[0])]);
		let t26: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t27 = splat(1u32);
		let t28: R<1> = R([vaddq_u32(x6[0], t27[0])]);
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb50dad11b4d16d0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z1; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z1;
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
	x15 = R([vshrq_n_u32::<31>(t3[0])]);
	let t4 = splat(0i32 as u32);
	let t5: R<1> = R([vcneq_u32(x15[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = live;
		let mut t8 = Z1;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R([vandq_u32(vbicq_u32(t7[0], t8[0]), t9[0])]);
			if !any(&t7) { break; }
			let mut t10 = Z1;
			let t11 = splat(8u32);
			let t12: R<1> = R([vaddq_u32(x10[0], t11[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = x0 + cat_w(t13, Z1);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16: R<1> = R([vaddq_u32(x10[0], t15[0])]);
			let t17: R<1> = R([t16[0]]);
			let t18 = x0 + cat_w(t17, Z1);
			x13 = lda_u64(t18, t7);
			let t19: R<1> = R([vcltq_u32(x6[0], x17[0])]);
			x18 = R([vshrq_n_u32::<31>(t19[0])]);
			let t20 = ne64(x13, splat64(0u64));
			x19 = R([vshrq_n_u32::<31>(t20[0])]);
			let t21: R<1> = R([vandq_u32(x18[0], x19[0])]);
			x20 = R([vandq_u32(t21[0], vdupq_n_u32(255))]);
			let t22: R<1> = R([vcneq_u32(x20[0], t4[0])]);
			let t23: R<1> = R([vandq_u32(t7[0], t22[0])]);
			if any(&t23) {
				let t24 = splat(4u32);
				let t25: R<1> = R([vaddq_u32(x10[0], t24[0])]);
				let t26: R<1> = R([t25[0]]);
				let t27 = x0 + cat_w(t26, Z1);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = R([vandq_u32(x21[0], t28[0])]);
				let t29: R<1> = R([vcneq_u32(x22[0], t0[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t23[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t23[0], t29[0])]);
				{
					let t33 = splat(x8);
					t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
				}
				{
					t30 = R([vbslq_u32(t32[0], x10[0], t30[0])]);
				}
				x23 = t30;
				let t34: R<1> = R([x13[0]]);
				x24 = R([vaddq_u32(x23[0], t34[0])]);
				let t35 = splat(152u32);
				let t36: R<1> = R([vaddq_u32(x10[0], t35[0])]);
				let t37: R<1> = R([t36[0]]);
				let t38 = x0 + cat_w(t37, Z1);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40: R<1> = R([vaddq_u32(x10[0], t39[0])]);
				let t41: R<1> = R([t40[0]]);
				let t42 = x0 + cat_w(t41, Z1);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R([vshrq_n_u32::<31>(t43[0])]);
				let t44: R<1> = R([vcltq_u32(x6[0], x26[0])]);
				x28 = R([vshrq_n_u32::<31>(t44[0])]);
				let t45: R<1> = R([vandq_u32(x27[0], x28[0])]);
				x29 = R([vandq_u32(t45[0], vdupq_n_u32(255))]);
				let t46: R<1> = R([x25[0]]);
				x30 = R([vaddq_u32(x10[0], t46[0])]);
				let t47: R<1> = R([vcneq_u32(x29[0], t4[0])]);
				let mut t48 = Z1;
				let t49: R<1> = R([vandq_u32(t23[0], t47[0])]);
				let t50: R<1> = R([vbicq_u32(t23[0], t47[0])]);
				{
					t48 = R([vbslq_u32(t49[0], x30[0], t48[0])]);
				}
				{
					t48 = R([vbslq_u32(t50[0], x24[0], t48[0])]);
				}
				x31 = t48;
				x32 = x31;
				x10 = R([vbslq_u32(t23[0], x32[0], x10[0])]);
				t10 = R([vorrq_u32(t10[0], t23[0])]);
			}
			let t51: R<1> = R([vbicq_u32(t7[0], t22[0])]);
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = R([vbslq_u32(t51[0], x33[0], x11[0])]);
				x12 = R([vbslq_u32(t51[0], x34[0], x12[0])]);
				t8 = R([vorrq_u32(t8[0], t51[0])]);
			}
		}
		x35 = R([vsubq_u32(x6[0], x12[0])]);
		let t52 = splat(40u32);
		x36 = R([vaddq_u32(x11[0], t52[0])]);
		x37 = ib3a71fb5f5be7744(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t53 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t53, live);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t54 = splat(x41);
		x42 = ib3a71fb5f5be7744(l, lid0, live, x0, t54, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `probe_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb9da9d9215c0e25(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t5, 136);
			let t7 = ix_on(t3, t4);
			let t8 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t7, 136);
			let t9: R<1> = R([vcltq_u32(t6[0], t8[0])]);
			t3 = R([vandq_u32(t3[0], t9[0])]);
			if !any(&t3) { break; }
			let mut t10 = Z1;
			let t11 = ix_on(t3, t4);
			let t12 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t11, 136);
			let t13 = splat(1u32);
			let t14: R<1> = R([vceqq_u32(t12[0], t13[0])]);
			let mut t15 = Z1;
			let t16: R<1> = R([vandq_u32(t3[0], t14[0])]);
			let t17: R<1> = R([vbicq_u32(t3[0], t14[0])]);
			if any(&t16) {
				let t18 = ix_on(t16, t4);
				let t19 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t18, 136);
				let t20 = ix_on(t16, t4);
				let t21 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t20, 136);
				let t22 = ix_on(t16, t4);
				let t23 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t22, 136);
				let t24: R<1>;
				let t25 = bits(&t16);
				if t25.count_ones() <= 2 {
					let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
					let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
					let t28 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
					let mut t29 = [0u32; 8];
					let mut t30 = t25;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, 0u32, t27[j], t28[j]);
						t29[j] = t31;
					}
					t24 = core::mem::transmute::<[u32; 8], R<1>>(t29);
				} else {
					t24 = ibaa008ab1e0cd56f(l, lid0, t16, t19, 0u32, t21, t23);
				}
				t15 = R([vbslq_u32(t16[0], t24[0], t15[0])]);
			}
			if any(&t17) {
				let t32 = ix_on(t17, t4);
				let t33 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t32, 136);
				t15 = R([vbslq_u32(t17[0], t33[0], t15[0])]);
			}
			x1 = t15;
			let t34 = ix_on(t3, t4);
			let t35 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t34, 136);
			let t36 = t35;
			let t37: R<1> = R([vaddq_u32(t35[0], t13[0])]);
			let t38 = words1(t4);
			stj_u32(t3, t37, |j| (x0b.wrapping_add(112u64 as usize) as *mut u8).add(t38[j] as usize * 136));
			let t39 = ix_on(t3, t4);
			let t40 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t39, 136);
			let t41: R<1> = R([vcltq_u32(x1[0], t40[0])]);
			let t42 = ix_on(t3, t4);
			let t43 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(36u64 as usize) as *const u8, t42, 136);
			let t44: R<1> = R([vcgeq_u32(x1[0], t43[0])]);
			let t45: R<1> = R([vorrq_u32(t41[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(t3[0], t45[0])]);
			if any(&t46) {
				t10 = R([vorrq_u32(t10[0], t46[0])]);
			}
			let t47: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t10[0])]);
			if any(&t47) {
				let t48 = ix_on(t47, t4);
				let t49 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t48, 136);
				let t50 = Z1;
				let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
				let t52 = ix_on(t47, t4);
				let t53 = ld_u32(x0b.wrapping_add(128u64 as usize) as *const u8, t52, 136);
				let t54: R<1> = R([vcgtq_u32(t53[0], t13[0])]);
				let t55: R<1> = R([vandq_u32(t51[0], t54[0])]);
				let mut t56 = Z1;
				let t57: R<1> = R([vandq_u32(t47[0], t55[0])]);
				let t58: R<1> = R([vbicq_u32(t47[0], t55[0])]);
				if any(&t57) {
					let t59 = ix_on(t57, t4);
					let t60 = ld_u32(x0b.wrapping_add(128u64 as usize) as *const u8, t59, 136);
					let t61 = ie9c2b42087844463(l, lid0, t57, x0b, x0i, x0b.wrapping_add(16u64 as usize), x0i, x1, t60);
					let t62 = splat(0i32 as u32);
					let t63: R<1> = R([vcneq_u32(t61[0], t62[0])]);
					let t64: R<1> = R([vshrq_n_u32::<31>(t63[0])]);
					t56 = R([vbslq_u32(t57[0], t64[0], t56[0])]);
				}
				if any(&t58) {
					let t65 = ix_on(t58, t4);
					let t66 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t65, 136);
					let t67 = ic17f7d5c40846bfe(l, lid0, t58, x0b.wrapping_add(16u64 as usize), x0i, x1, t66);
					let t68 = ix_on(t58, t4);
					let t69 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t68, 136);
					let t70 = ne64(t67, t69);
					let t71: R<1> = R([vshrq_n_u32::<31>(t70[0])]);
					t56 = R([vbslq_u32(t58[0], t71[0], t56[0])]);
				}
				x2 = R([vtstq_u32(t56[0], t56[0])]);
				let t72: R<1> = R([vandq_u32(t47[0], x2[0])]);
				if any(&t72) {
					let t73 = ix_on(t72, t4);
					let t74 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t73, 136);
					let t75: R<1> = R([vceqq_u32(t74[0], t50[0])]);
					let t76: R<1> = R([vandq_u32(t72[0], t75[0])]);
					if any(&t76) {
						let t77 = ix_on(t76, t4);
						let t78 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t77, 136);
						let t79 = words1(t4);
						stj_u32(t76, t78, |j| (x0b.wrapping_add(112u64 as usize) as *mut u8).add(t79[j] as usize * 136));
					}
					t10 = R([vorrq_u32(t10[0], t72[0])]);
				}
				let t80: R<1> = R([vbicq_u32(vandq_u32(t47[0], live[0]), t10[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t4);
					let t82 = ld_u64(x0b as *const u8, t81, 136);
					let t83 = ix_on(t80, t4);
					let t84 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t83, 136);
					let t85 = ix_on(t80, t4);
					let t86 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t85, 136);
					let t87 = ia27229b58b20d3dd(l, lid0, t80, t82, t84, t86, x0b.wrapping_add(16u64 as usize), x0i, x1);
					let t88: R<1> = R([vandq_u32(t80[0], t87[0])]);
					{
						res = R([vbslq_u32(t88[0], x1[0], res[0])]);
						live = R([vbicq_u32(live[0], t88[0])]);
					}
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t89: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t89) {
			let t90 = iota(x0i);
			let t91 = ix_on(t89, t90);
			let t92 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t91, 136);
			let t93 = splat(4294967295u32);
			let t94: R<1> = R([vceqq_u32(t92[0], t93[0])]);
			let t95: R<1> = R([vandq_u32(t89[0], t94[0])]);
			{
				res = R([vbslq_u32(t95[0], t93[0], res[0])]);
				live = R([vbicq_u32(live[0], t95[0])]);
			}
			let t96: R<1> = R([vbicq_u32(vandq_u32(t89[0], live[0]), t2[0])]);
			if any(&t96) {
				let t97 = ix_on(t96, t90);
				let t98 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t97, 136);
				ic2225bc492d899e1(l, lid0, t96, x0b, x0i, t98);
			}
		}
		let t99: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `delta_sort_to`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbb71b0266e4bfc8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc415fb23895d727(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if08c45f306bdab5c(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i9590188bda3ff516(l, lid0, live, x0, &mut (*x1), x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `src_arity`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc6aaa53443cdadb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd0fd3a615a6c529(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 136);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 136);
		let t11 = ic17f7d5c40846bfe(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `cache_slots`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdebbcf750390b4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32;
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `row_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice428322cbf1de79(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: R<1>, x3: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		x5 = (a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = i838c6623acac8166(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = ia9c343eab85a0631(l, lid0, t0, x2b, x2i, x3, t3);
		let t4 = ne64(x6, x7);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t6 = lt64s(x6, x7);
			res = R([vbslq_u32(t5[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_rows_width`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice917ba9f9d7e38d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = Z1;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x4);
	x5 = i4d811ae6bb673851(l, lid0, live, t0, x3, t1);
	let t2 = ix_on(live, x5);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	res = x6;
	return res;
}

/// `ix_ordered`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icee69bb5ece9cecd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ib3d2cb72f158fd81(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `ix_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icef0c0fa5b07427b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = ife8caae31023a113(l, lid0, live, x0, t4, 8u32);
	let t6 = splat(120u32);
	let t7: R<1> = R([vmulq_u32(x2[0], t6[0])]);
	res = R([vaddq_u32(t5[0], t7[0])]);
	return res;
}

/// `runs_net_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf1759c879d72208(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if3dd915c981a8c52(l, lid0, live, x0);
	let t1: R<1> = R([vshlq_n_u32::<2>(x1[0])]);
	let t2: R<1> = R([vshrq_n_u32::<30>(x1[0])]);
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	res = i37864869d0862691(l, lid0, live, t4);
	return res;
}

/// `r64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf62698554079511(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(63u32);
	let t1: R<1> = R([vaddq_u32(x0[0], t0[0])]);
	let t2 = splat(!63u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf82ceb38bc2948b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `cache_index_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf96c2d4c774a9d8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x5: [R<1>; 4] = [Z1; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = iedeb92724043aa38(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = R([vbslq_u32(live[0], t2[0], x5[t1][0])]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i80d297bd6c8e7a1c(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = R([vandq_u32(t5[0], t6[0])]);
	let mut t7 = live;
	loop {
		let t8 = bits(&t7);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut x7_j: u32 = t10[j];
				loop {
					if !((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t11 = words1(x7);
				t11[j] = x7_j as u32;
				x7 = regs1(t11);
			}
			break;
		}
		let t12 = splat(4u32);
		let t13: R<1> = R([vmulq_u32(t12[0], x7[0])]);
		let t14 = splat(x3);
		let t15: R<1> = R([vaddq_u32(t14[0], t13[0])]);
		let t16 = ix_on(t7, t15);
		let t17 = ld_u32(x0 as *const u8, t16, 1);
		let t18 = Z1;
		let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
		t7 = R([vandq_u32(t7[0], t19[0])]);
		if !any(&t7) { break; }
		let t20 = splat(1u32);
		let t21: R<1> = R([vaddq_u32(x7[0], t20[0])]);
		let t22 = splat(x2.wrapping_sub(1u32));
		let t23: R<1> = R([vandq_u32(t21[0], t22[0])]);
		x7 = R([vbslq_u32(t7[0], t23[0], x7[0])]);
	}
	let t24 = splat(4u32);
	let t25: R<1> = R([vmulq_u32(t24[0], x7[0])]);
	let t26 = splat(x3);
	let t27: R<1> = R([vaddq_u32(t26[0], t25[0])]);
	let t28 = splat(x1);
	let t29 = words1(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `clif_rows_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfa297f5b042d1cb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x5 as i32) as u32;
	x7 = x3.wrapping_add(24u32);
	x8 = x7 & (18446744073709551608u64 as u32);
	x9 = x6.wrapping_mul(8u32);
	x10 = x8.wrapping_add(x9);
	x11 = x4;
	x12 = x11.wrapping_mul(776u32);
	x13 = x10.wrapping_add(x12);
	res = x13;
	return res;
}

/// `clif_col_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfaa2b786918e018(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x14: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x12, mut x13, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z1; 22];
	let [mut x9, mut x10, mut x11, mut x15, mut x16, mut x17, mut x18] = [Z2; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = ix_on(live, x4);
	x7 = ld_u32(x0 as *const u8, t1, 1);
	x8 = x5;
	x9 = cat_w(lo(x6), Z1);
	let t2 = splat(63u32);
	let t3: R<1> = R([vandq_u32(x8[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	x10 = shrv64(x9, t4);
	x11 = x10 + splat64(1u64);
	x12 = i61797481f6227663(l, lid0, live, x11);
	x13 = R([vsubq_u32(t2[0], x12[0])]);
	x14 = 1u64;
	let t5: R<1> = R([vandq_u32(x13[0], t2[0])]);
	let t6: R<1> = R([t5[0]]);
	x15 = shlv64(splat64(x14), t6);
	x16 = x15 + splat64(18446744073709551615u64);
	let t7: R<1> = R([vandq_u32(x8[0], t2[0])]);
	let t8: R<1> = R([t7[0]]);
	x17 = shlv64(x16, t8);
	x18 = x9 - x17;
	x19 = R([vaddq_u32(x8[0], x13[0])]);
	let t9 = splat(18446744073709551614u64 as u32);
	x20 = R([vaddq_u32(x19[0], t9[0])]);
	let t10: R<1> = R([vandq_u32(x20[0], t2[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = shrv64(x18, t11);
	x21 = R([t12[0]]);
	let t13: R<1>;
	if ((2u32) < (32u32)) {
		t13 = R([vshlq_u32(x13[0], vdupq_n_s32((2u32 & 31) as i32))]);
	} else {
		t13 = t0;
	}
	x22 = t13;
	x23 = R([vaddq_u32(x22[0], x21[0])]);
	let t14: R<1> = R([vandq_u32(x20[0], t2[0])]);
	let t15 = splat(32u32);
	let t16: R<1> = R([vcltq_u32(t14[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		let t20 = splat(31u32);
		let t21: R<1> = R([vandq_u32(x20[0], t20[0])]);
		let t22 = splat(x14 as u32);
		let t23: R<1> = R([vshlq_u32(t22[0], vreinterpretq_s32_u32(vandq_u32(t21[0], vdupq_n_u32(31))))]);
		t17 = R([vbslq_u32(t18[0], t23[0], t17[0])]);
	}
	{
		t17 = R([vbslq_u32(t19[0], t0[0], t17[0])]);
	}
	x24 = t17;
	let t24 = splat(18446744073709551615u64 as u32);
	x25 = R([vaddq_u32(x24[0], t24[0])]);
	let t25: R<1> = R([x18[0]]);
	x26 = R([vandq_u32(t25[0], x25[0])]);
	let t26: R<1>;
	if ((3u32) < (32u32)) {
		t26 = R([vshlq_u32(x23[0], vdupq_n_s32((3u32 & 31) as i32))]);
	} else {
		t26 = t0;
	}
	x27 = t26;
	x28 = R([vaddq_u32(x4[0], x27[0])]);
	let t27 = splat(8u32);
	let t28: R<1> = R([vaddq_u32(x28[0], t27[0])]);
	let t29 = ix_on(live, t28);
	x29 = ld_u32(x0 as *const u8, t29, 1);
	x30 = R([vaddq_u32(x4[0], x29[0])]);
	x31 = x7;
	x32 = R([vmulq_u32(x26[0], x31[0])]);
	x33 = R([vaddq_u32(x30[0], x32[0])]);
	res = x33;
	return res;
}

/// `cache_next`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfbf9a2ce19e136f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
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

/// `merge_segments_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0e4187d79eac924(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i8d374ed90ec60160(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i93afe40a8b0d7907(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x10);
	}
}

/// `consolidate_ranks_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1002e70f13d629e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i12117c2ff0df5d61(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i12117c2ff0df5d61(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_alive`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id20d64d15cca418c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(52u64 as usize) as *const u8, t1, 64);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t6, 64);
		x2 = R([vsubq_u32(x1[0], t7[0])]);
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 64);
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t10 = i2af5ae17bf97d19d(l, lid0, live, t9, x2);
		}
		let t17: R<1> = R([vandq_u32(live[0], t10[0])]);
		let mut t18: R<1> = t10;
		if any(&t17) {
			let t19 = ix_on(t17, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 64);
			let t21: R<1>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
				let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
					t25[j] = t27 as u32;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				t21 = i04388703f7e34912(l, lid0, t17, t20, x2);
			}
			let t28 = splat(0i32 as u32);
			let t29: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t21[0]), vreinterpretq_s32_u32(t28[0]))]);
			t18 = R([vbslq_u32(t17[0], t29[0], t18[0])]);
		}
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}


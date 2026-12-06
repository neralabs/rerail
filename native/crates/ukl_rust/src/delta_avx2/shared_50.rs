//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `enc_word`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1b42198321b184a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>, x5: R<1>, x6: R<1>) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x25, mut x27, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x41, mut x44, mut x45, mut x46, mut x47, mut x48, mut x51, mut x52, mut x53, mut x54, mut x56, mut x57, mut x58] = [Z1; 36];
	let [mut x12, mut x13, mut x14, mut x15, mut x18, mut x23, mut x24, mut x26, mut x32, mut x33, mut x39, mut x42, mut x43, mut x49, mut x50, mut x55] = [Z2; 16];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, t1);
	x7 = ld_u32(x1 as *const u8, t2, 1);
	let t3 = splat(4u32);
	let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
	let t5 = ix_on(live, t4);
	x8 = ld_u32(x1 as *const u8, t5, 1);
	let t6 = splat(8u32);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8 = ix_on(live, t7);
	x9 = ld_u32(x1 as *const u8, t8, 1);
	let t9 = splat(12u32);
	let t10: R<1> = R([vaddq_u32(x2[0], t9[0])]);
	let t11 = ix_on(live, t10);
	x10 = ld_u32(x1 as *const u8, t11, 1);
	let t12 = splat(16u32);
	let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
	let t14 = ix_on(live, t13);
	x11 = ld_u32(x1 as *const u8, t14, 1);
	let t15 = splat(24u32);
	let t16: R<1> = R([vaddq_u32(x2[0], t15[0])]);
	let t17 = ix_on(live, t16);
	x12 = ld_u64(x1 as *const u8, t17, 1);
	let t18 = splat(32u32);
	let t19: R<1> = R([vaddq_u32(x2[0], t18[0])]);
	let t20 = ix_on(live, t19);
	x13 = ld_u64(x1 as *const u8, t20, 1);
	let t21 = splat(40u32);
	let t22: R<1> = R([vaddq_u32(x2[0], t21[0])]);
	let t23 = ix_on(live, t22);
	x14 = ld_u64(x1 as *const u8, t23, 1);
	let t24 = splat64(0u64);
	x15 = t24;
	let t25 = splat(1u32);
	let t26: R<1> = R([vceqq_u32(x7[0], t25[0])]);
	let t27 = splat(3u32);
	let t28: R<1> = R([vceqq_u32(x7[0], t27[0])]);
	let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
	let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
	if any(&t30) {
		let t31: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t32[0], t24[r], res[r])));
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		let t33: R<1> = R([vandq_u32(t30[0], live[0])]);
		if any(&t33) {
			let t34: R<1>;
			let t35 = bits(&t33);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				t34 = i8858b01465edf2a2(l, lid0, t33, x6, x8);
			}
			x16 = t34;
			let t41: R<1>;
			let t42 = bits(&t33);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let mut t46 = [0u32; 8];
				let mut t47 = t42;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t43[j], t44[j], t45[j]);
					t46[j] = t48;
				}
				t41 = core::mem::transmute::<[u32; 8], R<1>>(t46);
			} else {
				t41 = ic6997628f4ae36ea(l, lid0, t33, x6, x8, x9);
			}
			x17 = t41;
			let mut t49 = t33;
			loop {
				let t50: R<1> = R([vcltq_u32(x16[0], x17[0])]);
				t49 = R([vandq_u32(t49[0], t50[0])]);
				if !any(&t49) { break; }
				let t51 = i22627972c4818d3f(l, lid0, t49, x0b, x0i, x3b, x3i, x16);
				x18 = t51 - x12;
				let t52: R<1> = R([vceqq_u32(x7[0], t27[0])]);
				let t53: R<1> = R([vandq_u32(t49[0], t52[0])]);
				{
					let t54: R<2>;
					let t55 = bits(&t53);
					if t55.count_ones() <= 2 {
						let t56 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
						let mut t58 = [0u32; 16];
						let mut t59 = t55;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = ib8e16e74bc527b71(l, lid0, splat(u32::MAX), t56[j], ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64);
							let t61: u64 = t60 as u64;
							t58[j] = t61 as u32;
							t58[8 + j] = (t61 >> 32) as u32;
						}
						t54 = core::mem::transmute::<[u32; 16], R<2>>(t58);
					} else {
						t54 = ic6522407b9f492f1(l, lid0, t53, x16, x13);
					}
					let t62 = x18 - t54;
					let t63 = t62 - x14;
					x18 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t63[r], x18[r])));
				}
				let t64: R<1> = R([x16[0]]);
				let t65: R<1> = R([x8[0]]);
				let t66 = cat_w(t64, Z1) * cat_w(t65, Z1);
				let t67: R<2>;
				let t68 = bits(&t49);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<2>, [u32; 16]>(t66);
					let t70 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let t71 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
					let t72 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t73 = [0u32; 16];
					let mut t74 = t68;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t69[8 + j] as u64) << 32 | t69[j] as u64, t70[j], (t71[8 + j] as u64) << 32 | t71[j] as u64, t72[j]);
						let t76: u64 = t75;
						t73[j] = t76 as u32;
						t73[8 + j] = (t76 >> 32) as u32;
					}
					t67 = core::mem::transmute::<[u32; 16], R<2>>(t73);
				} else {
					t67 = i23cab893f6e9a37b(l, lid0, t49, t66, x8, x18, x6);
				}
				let t77 = x15 | t67;
				x15 = R(core::array::from_fn(|r| vbslq_u32(t49[0], t77[r], x15[r])));
				let t78: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t79: R<1> = R([vaddq_u32(x16[0], t25[0])]);
				let t80 = x16;
				x16 = t79;
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t33[0], x15[r], res[r])));
			live = R([vbicq_u32(live[0], t33[0])]);
		}
	}
	if any(&live) {
		let t81 = splat(2u32);
		let t82: R<1> = R([vceqq_u32(x7[0], t81[0])]);
		let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
		if any(&t83) {
			let t84: R<1> = R([vceqq_u32(x4[0], t0[0])]);
			let mut t85 = Z1;
			let t86: R<1> = R([vandq_u32(t83[0], t84[0])]);
			let t87: R<1> = R([vbicq_u32(t83[0], t84[0])]);
			{
				t85 = R([vbslq_u32(t86[0], x8[0], t85[0])]);
			}
			{
				t85 = R([vbslq_u32(t87[0], x10[0], t85[0])]);
			}
			x19 = t85;
			let t88: R<1>;
			let t89 = bits(&t83);
			if t89.count_ones() <= 2 {
				let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let t91 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
				let mut t92 = [0u32; 8];
				let mut t93 = t89;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t90[j], t91[j]);
					t92[j] = t94;
				}
				t88 = core::mem::transmute::<[u32; 8], R<1>>(t92);
			} else {
				t88 = i8858b01465edf2a2(l, lid0, t83, x6, x19);
			}
			x20 = t88;
			let t95: R<1>;
			let t96 = bits(&t83);
			if t96.count_ones() <= 2 {
				let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
				let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t100 = [0u32; 8];
				let mut t101 = t96;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t97[j], t98[j], t99[j]);
					t100[j] = t102;
				}
				t95 = core::mem::transmute::<[u32; 8], R<1>>(t100);
			} else {
				t95 = ic6997628f4ae36ea(l, lid0, t83, x6, x19, x11);
			}
			x21 = t95;
			let mut t103 = t83;
			loop {
				let t104: R<1> = R([vcltq_u32(x20[0], x21[0])]);
				t103 = R([vandq_u32(t103[0], t104[0])]);
				if !any(&t103) { break; }
				x22 = i7b1b5c2f47d7e4c4(l, lid0, t103, x0b, x0i, x3b, x3i, x20);
				let t105: R<1> = R([vceqq_u32(x4[0], t0[0])]);
				let mut t106 = Z2;
				let t107: R<1> = R([vandq_u32(t103[0], t105[0])]);
				let t108: R<1> = R([vbicq_u32(t103[0], t105[0])]);
				if any(&t107) {
					let t109 = i22627972c4818d3f(l, lid0, t107, x0b, x0i, x3b, x3i, x22);
					let t110 = t109 - x12;
					t106 = R(core::array::from_fn(|r| vbslq_u32(t107[0], t110[r], t106[r])));
				}
				{
					let t111 = cat_w(lo(x22), Z1);
					t106 = R(core::array::from_fn(|r| vbslq_u32(t108[0], t111[r], t106[r])));
				}
				x23 = t106;
				let t112: R<1> = R([x20[0]]);
				let t113: R<1> = R([x19[0]]);
				let t114 = cat_w(t112, Z1) * cat_w(t113, Z1);
				let t115: R<2>;
				let t116 = bits(&t103);
				if t116.count_ones() <= 2 {
					let t117 = core::mem::transmute::<R<2>, [u32; 16]>(t114);
					let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let t119 = core::mem::transmute::<R<2>, [u32; 16]>(x23);
					let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t121 = [0u32; 16];
					let mut t122 = t116;
					while t122 != 0 {
						let j = t122.trailing_zeros() as usize;
						t122 &= t122 - 1;
						let t123 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t117[8 + j] as u64) << 32 | t117[j] as u64, t118[j], (t119[8 + j] as u64) << 32 | t119[j] as u64, t120[j]);
						let t124: u64 = t123;
						t121[j] = t124 as u32;
						t121[8 + j] = (t124 >> 32) as u32;
					}
					t115 = core::mem::transmute::<[u32; 16], R<2>>(t121);
				} else {
					t115 = i23cab893f6e9a37b(l, lid0, t103, t114, x19, x23, x6);
				}
				let t125 = x15 | t115;
				x15 = R(core::array::from_fn(|r| vbslq_u32(t103[0], t125[r], x15[r])));
				let t126: R<1> = R([vandq_u32(t103[0], live[0])]);
				let t127: R<1> = R([vaddq_u32(x20[0], t25[0])]);
				let t128 = x20;
				x20 = t127;
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t83[0], x15[r], res[r])));
			live = R([vbicq_u32(live[0], t83[0])]);
		}
		if any(&live) {
			let t129: R<1> = R([vceqq_u32(x7[0], t3[0])]);
			let t130: R<1> = R([vandq_u32(live[0], t129[0])]);
			if any(&t130) {
				let t131 = iota(x0i);
				let t132 = ix_on(t130, t131);
				x24 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t132, 192);
				let t133 = addrs_w(x24, t130);
				x25 = x11;
				let t134: R<1> = R([vceqq_u32(x4[0], t0[0])]);
				let t135: R<1> = R([vandq_u32(t130[0], t134[0])]);
				if any(&t135) {
					let t136: R<1> = R([vshlq_n_u32::<6>(x6[0])]);
					let t137: R<1> = R([vshrq_n_u32::<26>(x6[0])]);
					x26 = cat_w(t136, t137);
					x27 = t0;
					x28 = x25;
					let mut t138 = t135;
					loop {
						let t139 = bits(&t138);
						if t139.count_ones() <= 2 {
							let mut t140 = t139;
							while t140 != 0 {
								let j = t140.trailing_zeros() as usize;
								t140 &= t140 - 1;
								let t141 = core::mem::transmute::<R<2>, [u32; 16]>(x24);
								let mut x24_j: *const u8 = ((t141[8 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8;
								let t142 = core::mem::transmute::<R<2>, [u32; 16]>(x26);
								let mut x26_j: u64 = (t142[8 + j] as u64) << 32 | t142[j] as u64;
								let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
								let mut x27_j: u32 = t143[j];
								let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
								let mut x28_j: u32 = t144[j];
								let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
								let mut x29_j: u32 = t145[j];
								loop {
									if !(x28_j.wrapping_sub(x27_j) > 1u32) { break; }
									x29_j = x27_j.wrapping_add(x28_j).checked_div(2u32).unwrap_or(0);
									if (((x24_j.wrapping_add((((((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x29_j).wrapping_mul((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(48u32)) as u64) as usize) as *const u64).read_unaligned()) <= (x26_j)) {
										x27_j = x29_j;
									} else {
										x28_j = x29_j;
									}
								}
								let mut t146 = words1(x27);
								t146[j] = x27_j as u32;
								x27 = regs1(t146);
								let mut t147 = words1(x28);
								t147[j] = x28_j as u32;
								x28 = regs1(t147);
								let mut t148 = words1(x29);
								t148[j] = x29_j as u32;
								x29 = regs1(t148);
							}
							break;
						}
						let t149: R<1> = R([vsubq_u32(x28[0], x27[0])]);
						let t150: R<1> = R([vcgtq_u32(t149[0], t25[0])]);
						t138 = R([vandq_u32(t138[0], t150[0])]);
						if !any(&t138) { break; }
						let t151: R<1> = R([vaddq_u32(x27[0], x28[0])]);
						x29 = R([vshlq_u32(t151[0], vdupq_n_s32(-1))]);
						let t152 = iota(x3i);
						let t153 = ix_on(t138, t152);
						let t154 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t153, 32);
						let t155 = ix_on(t138, t152);
						let t156 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t155, 32);
						let t157: R<1> = R([vmulq_u32(x29[0], t156[0])]);
						let t158: R<1> = R([vaddq_u32(t154[0], t157[0])]);
						let t159 = splat(48u32);
						let t160: R<1> = R([vaddq_u32(t158[0], t159[0])]);
						let t161: R<1> = R([t160[0]]);
						let t162 = x24 + cat_w(t161, Z1);
						let t163 = lda_u64(t162, t138);
						let t164 = ge64(x26, t163);
						let t165: R<1> = R([vandq_u32(t138[0], t164[0])]);
						{
							x27 = R([vbslq_u32(t165[0], x29[0], x27[0])]);
						}
						let t166: R<1> = R([vbicq_u32(t138[0], t164[0])]);
						{
							x28 = R([vbslq_u32(t166[0], x29[0], x28[0])]);
						}
					}
					x30 = x27;
					let mut t167 = t135;
					let mut t168 = Z1;
					loop {
						let t169: R<1> = R([vcltq_u32(x30[0], x25[0])]);
						t167 = R([vandq_u32(vbicq_u32(t167[0], t168[0]), t169[0])]);
						if !any(&t167) { break; }
						let mut t170 = Z1;
						let t171 = iota(x3i);
						let t172 = ix_on(t167, t171);
						let t173 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t172, 32);
						let t174 = ix_on(t167, t171);
						let t175 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t174, 32);
						let t176: R<1> = R([vmulq_u32(x30[0], t175[0])]);
						x31 = R([vaddq_u32(t173[0], t176[0])]);
						let t177 = splat(48u32);
						let t178: R<1> = R([vaddq_u32(x31[0], t177[0])]);
						let t179: R<1> = R([t178[0]]);
						let t180 = x24 + cat_w(t179, Z1);
						x32 = lda_u64(t180, t167);
						let t181 = x26 + splat64(64u64);
						let t182 = ge64(x32, t181);
						let t183: R<1> = R([vandq_u32(t167[0], t182[0])]);
						if any(&t183) {
							t168 = R([vorrq_u32(t168[0], t183[0])]);
						}
						let t184: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t167[0], live[0]), t168[0]), t170[0])]);
						if any(&t184) {
							let t185: R<1> = R([x31[0]]);
							let t186 = x24 + cat_w(t185, Z1);
							x33 = lda_u64(t186, t184);
							let t187: R<1> = R([vaddq_u32(x31[0], t6[0])]);
							let t188: R<1> = R([t187[0]]);
							let t189 = x24 + cat_w(t188, Z1);
							let t190 = lda_u64(t189, t184);
							let t191 = t190 - x33;
							let t192: R<1>;
							let t193 = bits(&t184);
							if t193.count_ones() <= 2 {
								let t194 = core::mem::transmute::<R<2>, [u32; 16]>(t191);
								let mut t195 = [0u32; 8];
								let mut t196 = t193;
								while t196 != 0 {
									let j = t196.trailing_zeros() as usize;
									t196 &= t196 - 1;
									let t197 = i8e8c8f05a0dfba13(l, lid0, splat(u32::MAX), (t194[8 + j] as u64) << 32 | t194[j] as u64);
									t195[j] = t197;
								}
								t192 = core::mem::transmute::<[u32; 8], R<1>>(t195);
							} else {
								t192 = i36ce1f07c91d220a(l, lid0, t184, t191);
							}
							x34 = t192;
							let t198 = splat(128u32);
							let t199: R<1> = R([vmulq_u32(x30[0], t198[0])]);
							let t200: R<1> = R([vsubq_u32(x9[0], t199[0])]);
							let t201: R<1>;
							let t202 = bits(&t184);
							if t202.count_ones() <= 2 {
								let t203 = core::mem::transmute::<R<1>, [u32; 8]>(t200);
								let mut t204 = [0u32; 8];
								let mut t205 = t202;
								while t205 != 0 {
									let j = t205.trailing_zeros() as usize;
									t205 &= t205 - 1;
									let t206 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), 128u32, t203[j]);
									t204[j] = t206;
								}
								t201 = core::mem::transmute::<[u32; 8], R<1>>(t204);
							} else {
								t201 = i64966da535ac2d9c(l, lid0, t184, t198, t200);
							}
							x35 = t201;
							let t207: R<1> = R([vceqq_u32(x34[0], t0[0])]);
							let t208: R<1> = R([vandq_u32(t184[0], t207[0])]);
							if any(&t208) {
								t170 = R([vorrq_u32(t170[0], t208[0])]);
							}
							let t209: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t184[0], live[0]), t168[0]), t170[0])]);
							if any(&t209) {
								let t210 = ge64(x32, x26);
								let mut t211 = Z1;
								let t212: R<1> = R([vandq_u32(t209[0], t210[0])]);
								let t213: R<1> = R([vbicq_u32(t209[0], t210[0])]);
								{
									t211 = R([vbslq_u32(t212[0], t0[0], t211[0])]);
								}
								{
									let t214 = x26 - x32;
									let (mut t215xl, mut t215xh, mut t215yl, mut t215yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t215xl.as_mut_ptr().add(0), t214[0]); vst1q_u32(t215xh.as_mut_ptr().add(0), t214[1]); vst1q_u32(t215yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t215yh.as_mut_ptr().add(0), Z);
									for j in 0..8 { let q = (((t215xh[j] as u64) << 32 | t215xl[j] as u64) as u64).checked_div(((t215yh[j] as u64) << 32 | t215yl[j] as u64) as u64).unwrap_or(0) as u64; t215xl[j] = q as u32; t215xh[j] = (q >> 32) as u32; }
									let t216: R<1> = R([vld1q_u32(t215xl.as_ptr().add(0))]);
									let t217: R<1> = R([vld1q_u32(t215xh.as_ptr().add(0))]);
									let t218 = cat_w(t216, t217);
									let t219: R<1> = R([t218[0]]);
									t211 = R([vbslq_u32(t213[0], t219[0], t211[0])]);
								}
								x36 = t211;
								let t220 = x26 + splat64(63u64);
								let t221 = t220 - x32;
								let (mut t222xl, mut t222xh, mut t222yl, mut t222yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
								vst1q_u32(t222xl.as_mut_ptr().add(0), t221[0]); vst1q_u32(t222xh.as_mut_ptr().add(0), t221[1]); vst1q_u32(t222yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t222yh.as_mut_ptr().add(0), Z);
								for j in 0..8 { let q = (((t222xh[j] as u64) << 32 | t222xl[j] as u64) as u64).checked_div(((t222yh[j] as u64) << 32 | t222yl[j] as u64) as u64).unwrap_or(0) as u64; t222xl[j] = q as u32; t222xh[j] = (q >> 32) as u32; }
								let t223: R<1> = R([vld1q_u32(t222xl.as_ptr().add(0))]);
								let t224: R<1> = R([vld1q_u32(t222xh.as_ptr().add(0))]);
								let t225 = cat_w(t223, t224);
								let t226: R<1> = R([t225[0]]);
								let t227: R<1> = R([vaddq_u32(t226[0], t25[0])]);
								let t228: R<1>;
								let t229 = bits(&t209);
								if t229.count_ones() <= 2 {
									let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
									let t231 = core::mem::transmute::<R<1>, [u32; 8]>(t227);
									let mut t232 = [0u32; 8];
									let mut t233 = t229;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), t230[j], t231[j]);
										t232[j] = t234;
									}
									t228 = core::mem::transmute::<[u32; 8], R<1>>(t232);
								} else {
									t228 = i64966da535ac2d9c(l, lid0, t209, x35, t227);
								}
								x37 = t228;
								let t235 = x26 + splat64(63u64);
								let t236 = lt64(t235, x32);
								let t237: R<1> = R([vandq_u32(t209[0], t236[0])]);
								{
									x37 = R([vbslq_u32(t237[0], t0[0], x37[0])]);
								}
								x38 = x36;
								let mut t238 = t209;
								loop {
									let t239: R<1> = R([vcltq_u32(x38[0], x37[0])]);
									t238 = R([vandq_u32(t238[0], t239[0])]);
									if !any(&t238) { break; }
									let t240: R<1> = R([vmulq_u32(x30[0], t198[0])]);
									let t241: R<1> = R([vaddq_u32(t240[0], x38[0])]);
									let t242 = i22627972c4818d3f(l, lid0, t238, x0b, x0i, x3b, x3i, t241);
									x39 = t242 - x33;
									let t243: R<1> = R([x38[0]]);
									let t244: R<1> = R([x34[0]]);
									let t245 = cat_w(t243, Z1) * cat_w(t244, Z1);
									let t246 = x32 + t245;
									let t247: R<2>;
									let t248 = bits(&t238);
									if t248.count_ones() <= 2 {
										let t249 = core::mem::transmute::<R<2>, [u32; 16]>(t246);
										let t250 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
										let t251 = core::mem::transmute::<R<2>, [u32; 16]>(x39);
										let t252 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t253 = [0u32; 16];
										let mut t254 = t248;
										while t254 != 0 {
											let j = t254.trailing_zeros() as usize;
											t254 &= t254 - 1;
											let t255 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t249[8 + j] as u64) << 32 | t249[j] as u64, t250[j], (t251[8 + j] as u64) << 32 | t251[j] as u64, t252[j]);
											let t256: u64 = t255;
											t253[j] = t256 as u32;
											t253[8 + j] = (t256 >> 32) as u32;
										}
										t247 = core::mem::transmute::<[u32; 16], R<2>>(t253);
									} else {
										t247 = i23cab893f6e9a37b(l, lid0, t238, t246, x34, x39, x6);
									}
									let t257 = x15 | t247;
									x15 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t257[r], x15[r])));
									let t258: R<1> = R([vandq_u32(t238[0], live[0])]);
									let t259 = x38;
									x38 = R([vsubq_u32(x38[0], t258[0])]);
								}
							}
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t167[0], live[0]), t168[0])]);
						let t261 = x30;
						x30 = R([vsubq_u32(x30[0], t260[0])]);
					}
					res = R(core::array::from_fn(|r| vbslq_u32(t135[0], x15[r], res[r])));
					live = R([vbicq_u32(live[0], t135[0])]);
				}
				let t262: R<1> = R([vandq_u32(t130[0], live[0])]);
				if any(&t262) {
					let t263: R<1> = R([vcgtq_u32(x8[0], t0[0])]);
					let t264: R<1> = R([vandq_u32(t262[0], t263[0])]);
					if any(&t264) {
						let t265: R<1>;
						let t266 = bits(&t264);
						if t266.count_ones() <= 2 {
							let t267 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
							let t268 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
							let mut t269 = [0u32; 8];
							let mut t270 = t266;
							while t270 != 0 {
								let j = t270.trailing_zeros() as usize;
								t270 &= t270 - 1;
								let t271 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t267[j], t268[j]);
								t269[j] = t271;
							}
							t265 = core::mem::transmute::<[u32; 8], R<1>>(t269);
						} else {
							t265 = i8858b01465edf2a2(l, lid0, t264, x6, x8);
						}
						x40 = t265;
						let t272: R<1>;
						let t273 = bits(&t264);
						if t273.count_ones() <= 2 {
							let t274 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
							let t275 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
							let t276 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
							let mut t277 = [0u32; 8];
							let mut t278 = t273;
							while t278 != 0 {
								let j = t278.trailing_zeros() as usize;
								t278 &= t278 - 1;
								let t279 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t274[j], t275[j], t276[j]);
								t277[j] = t279;
							}
							t272 = core::mem::transmute::<[u32; 8], R<1>>(t277);
						} else {
							t272 = ic6997628f4ae36ea(l, lid0, t264, x6, x8, x25);
						}
						x41 = t272;
						let mut t280 = t264;
						loop {
							let t281: R<1> = R([vcltq_u32(x40[0], x41[0])]);
							t280 = R([vandq_u32(t280[0], t281[0])]);
							if !any(&t280) { break; }
							let t282: R<1> = R([x40[0]]);
							let t283: R<1> = R([x8[0]]);
							let t284 = cat_w(t282, Z1) * cat_w(t283, Z1);
							let t285 = iota(x3i);
							let t286 = ix_on(t280, t285);
							let t287 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t286, 32);
							let t288 = ix_on(t280, t285);
							let t289 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t288, 32);
							let t290: R<1> = R([vmulq_u32(x40[0], t289[0])]);
							let t291: R<1> = R([vaddq_u32(t287[0], t290[0])]);
							let t292: R<1> = R([t291[0]]);
							let t293 = x24 + cat_w(t292, Z1);
							let t294 = lda_u64(t293, t280);
							let t295 = t294 - x12;
							let t296: R<2>;
							let t297 = bits(&t280);
							if t297.count_ones() <= 2 {
								let t298 = core::mem::transmute::<R<2>, [u32; 16]>(t284);
								let t299 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
								let t300 = core::mem::transmute::<R<2>, [u32; 16]>(t295);
								let t301 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t302 = [0u32; 16];
								let mut t303 = t297;
								while t303 != 0 {
									let j = t303.trailing_zeros() as usize;
									t303 &= t303 - 1;
									let t304 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t298[8 + j] as u64) << 32 | t298[j] as u64, t299[j], (t300[8 + j] as u64) << 32 | t300[j] as u64, t301[j]);
									let t305: u64 = t304;
									t302[j] = t305 as u32;
									t302[8 + j] = (t305 >> 32) as u32;
								}
								t296 = core::mem::transmute::<[u32; 16], R<2>>(t302);
							} else {
								t296 = i23cab893f6e9a37b(l, lid0, t280, t284, x8, t295, x6);
							}
							let t306 = x15 | t296;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t280[0], t306[r], x15[r])));
							let t307: R<1> = R([vandq_u32(t280[0], live[0])]);
							let t308: R<1> = R([vaddq_u32(x40[0], t25[0])]);
							let t309 = x40;
							x40 = t308;
						}
					}
					let t310: R<2>;
					let t311 = bits(&t262);
					if t311.count_ones() <= 2 {
						let t312 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let t313 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
						let mut t314 = [0u32; 16];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = i0923fb02808295b1(l, lid0, splat(u32::MAX), (t312[j] as usize).wrapping_mul(1) as u64, t313[j]);
							let t317: u64 = t316;
							t314[j] = t317 as u32;
							t314[8 + j] = (t317 >> 32) as u32;
						}
						t310 = core::mem::transmute::<[u32; 16], R<2>>(t314);
					} else {
						let t318 = cat_w(lo(x25), Z1);
						t310 = if6dd6dcdac8c3b8a(l, lid0, t262, t318, x8);
					}
					x42 = t310 * splat64(64u64);
					let t319: R<1> = R([vshlq_n_u32::<6>(x6[0])]);
					let t320: R<1> = R([vshrq_n_u32::<26>(x6[0])]);
					x43 = cat_w(t319, t320);
					let t321 = x43 + splat64(64u64);
					let t322 = ge64(x42, t321);
					let t323: R<1> = R([vandq_u32(t262[0], t322[0])]);
					{
						res = R(core::array::from_fn(|r| vbslq_u32(t323[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t323[0])]);
					}
					let t324: R<1> = R([vandq_u32(t262[0], live[0])]);
					if any(&t324) {
						let t325 = lt64(x42, x43);
						let mut t326 = Z1;
						let t327: R<1> = R([vandq_u32(t324[0], t325[0])]);
						let t328: R<1> = R([vbicq_u32(t324[0], t325[0])]);
						{
							let t329 = x43 - x42;
							let (mut t330xl, mut t330xh, mut t330yl, mut t330yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t330xl.as_mut_ptr().add(0), t329[0]); vst1q_u32(t330xh.as_mut_ptr().add(0), t329[1]); vst1q_u32(t330yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t330yh.as_mut_ptr().add(0), Z);
							for j in 0..8 { let q = (((t330xh[j] as u64) << 32 | t330xl[j] as u64) as u64).checked_div(((t330yh[j] as u64) << 32 | t330yl[j] as u64) as u64).unwrap_or(0) as u64; t330xl[j] = q as u32; t330xh[j] = (q >> 32) as u32; }
							let t331: R<1> = R([vld1q_u32(t330xl.as_ptr().add(0))]);
							let t332: R<1> = R([vld1q_u32(t330xh.as_ptr().add(0))]);
							let t333 = cat_w(t331, t332);
							let t334: R<1> = R([t333[0]]);
							t326 = R([vbslq_u32(t327[0], t334[0], t326[0])]);
						}
						{
							t326 = R([vbslq_u32(t328[0], t0[0], t326[0])]);
						}
						x44 = t326;
						let t335 = x43 + splat64(63u64);
						let t336 = t335 - x42;
						let (mut t337xl, mut t337xh, mut t337yl, mut t337yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t337xl.as_mut_ptr().add(0), t336[0]); vst1q_u32(t337xh.as_mut_ptr().add(0), t336[1]); vst1q_u32(t337yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t337yh.as_mut_ptr().add(0), Z);
						for j in 0..8 { let q = (((t337xh[j] as u64) << 32 | t337xl[j] as u64) as u64).checked_div(((t337yh[j] as u64) << 32 | t337yl[j] as u64) as u64).unwrap_or(0) as u64; t337xl[j] = q as u32; t337xh[j] = (q >> 32) as u32; }
						let t338: R<1> = R([vld1q_u32(t337xl.as_ptr().add(0))]);
						let t339: R<1> = R([vld1q_u32(t337xh.as_ptr().add(0))]);
						let t340 = cat_w(t338, t339);
						let t341: R<1> = R([t340[0]]);
						let t342: R<1> = R([vaddq_u32(t341[0], t25[0])]);
						let t343: R<1>;
						let t344 = bits(&t324);
						if t344.count_ones() <= 2 {
							let t345 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
							let t346 = core::mem::transmute::<R<1>, [u32; 8]>(t342);
							let mut t347 = [0u32; 8];
							let mut t348 = t344;
							while t348 != 0 {
								let j = t348.trailing_zeros() as usize;
								t348 &= t348 - 1;
								let t349 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), t345[j], t346[j]);
								t347[j] = t349;
							}
							t343 = core::mem::transmute::<[u32; 8], R<1>>(t347);
						} else {
							t343 = i64966da535ac2d9c(l, lid0, t324, x25, t342);
						}
						x45 = t343;
						x46 = x44;
						let mut t350 = t324;
						loop {
							let t351: R<1> = R([vcltq_u32(x46[0], x45[0])]);
							t350 = R([vandq_u32(t350[0], t351[0])]);
							if !any(&t350) { break; }
							let t352 = iota(x3i);
							let t353 = ix_on(t350, t352);
							let t354 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t353, 32);
							let t355 = ix_on(t350, t352);
							let t356 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t355, 32);
							let t357: R<1> = R([vmulq_u32(x46[0], t356[0])]);
							x47 = R([vaddq_u32(t354[0], t357[0])]);
							let t358: R<1> = R([vaddq_u32(x47[0], t6[0])]);
							let t359: R<1> = R([t358[0]]);
							let t360 = x24 + cat_w(t359, Z1);
							let t361 = lda_u64(t360, t350);
							let t362: R<1> = R([x47[0]]);
							let t363 = x24 + cat_w(t362, Z1);
							let t364 = lda_u64(t363, t350);
							let t365 = t361 - t364;
							let t366: R<1>;
							let t367 = bits(&t350);
							if t367.count_ones() <= 2 {
								let t368 = core::mem::transmute::<R<2>, [u32; 16]>(t365);
								let mut t369 = [0u32; 8];
								let mut t370 = t367;
								while t370 != 0 {
									let j = t370.trailing_zeros() as usize;
									t370 &= t370 - 1;
									let t371 = i8e8c8f05a0dfba13(l, lid0, splat(u32::MAX), (t368[8 + j] as u64) << 32 | t368[j] as u64);
									t369[j] = t371;
								}
								t366 = core::mem::transmute::<[u32; 8], R<1>>(t369);
							} else {
								t366 = i36ce1f07c91d220a(l, lid0, t350, t365);
							}
							x48 = t366;
							let t372 = splat(48u32);
							let t373: R<1> = R([vaddq_u32(x47[0], t372[0])]);
							let t374: R<1> = R([t373[0]]);
							let t375 = x24 + cat_w(t374, Z1);
							let t376 = lda_u64(t375, t350);
							let t377 = shl64(t376, 7u64 as u32);
							let t378: R<1> = R([x48[0]]);
							x49 = t377 | cat_w(t378, Z1);
							let t379: R<1> = R([x46[0]]);
							let t380: R<1> = R([x10[0]]);
							let t381 = cat_w(t379, Z1) * cat_w(t380, Z1);
							let t382 = x42 + t381;
							let t383: R<2>;
							let t384 = bits(&t350);
							if t384.count_ones() <= 2 {
								let t385 = core::mem::transmute::<R<2>, [u32; 16]>(t382);
								let t386 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
								let t387 = core::mem::transmute::<R<2>, [u32; 16]>(x49);
								let t388 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t389 = [0u32; 16];
								let mut t390 = t384;
								while t390 != 0 {
									let j = t390.trailing_zeros() as usize;
									t390 &= t390 - 1;
									let t391 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t385[8 + j] as u64) << 32 | t385[j] as u64, t386[j], (t387[8 + j] as u64) << 32 | t387[j] as u64, t388[j]);
									let t392: u64 = t391;
									t389[j] = t392 as u32;
									t389[8 + j] = (t392 >> 32) as u32;
								}
								t383 = core::mem::transmute::<[u32; 16], R<2>>(t389);
							} else {
								t383 = i23cab893f6e9a37b(l, lid0, t350, t382, x10, x49, x6);
							}
							let t393 = x15 | t383;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t350[0], t393[r], x15[r])));
							let t394: R<1> = R([vandq_u32(t350[0], live[0])]);
							let t395: R<1> = R([vaddq_u32(x46[0], t25[0])]);
							let t396 = x46;
							x46 = t395;
						}
						res = R(core::array::from_fn(|r| vbslq_u32(t324[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t324[0])]);
					}
				}
			}
			if any(&live) {
				let t397 = splat(5u32);
				let t398: R<1> = R([vceqq_u32(x7[0], t397[0])]);
				let t399: R<1> = R([vandq_u32(live[0], t398[0])]);
				if any(&t399) {
					let t400 = iota(x0i);
					let t401 = ix_on(t399, t400);
					let t402 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t401, 192);
					let t403 = ix_on(t399, t400);
					let t404 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(56u64 as usize) as *const u8, t403, 192);
					let t405: R<1> = R([t404[0]]);
					let t406 = t402 + cat_w(t405, Z1);
					let t407: R<1> = R([vmulq_u32(t6[0], x5[0])]);
					let t408 = ix_on(t399, t400);
					let t409 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t408, 192);
					let t410: R<1> = R([vmulq_u32(t407[0], t409[0])]);
					let t411: R<1> = R([t410[0]]);
					x50 = t406 + cat_w(t411, Z1);
					let t412 = addrs_w(x50, t399);
					let t413: R<1> = R([vceqq_u32(x4[0], t25[0])]);
					let t414: R<1> = R([vandq_u32(t399[0], t413[0])]);
					if any(&t414) {
						let t415: R<1>;
						let t416 = bits(&t414);
						if t416.count_ones() <= 2 {
							let t417 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
							let t418 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
							let mut t419 = [0u32; 8];
							let mut t420 = t416;
							while t420 != 0 {
								let j = t420.trailing_zeros() as usize;
								t420 &= t420 - 1;
								let t421 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t417[j], t418[j]);
								t419[j] = t421;
							}
							t415 = core::mem::transmute::<[u32; 8], R<1>>(t419);
						} else {
							t415 = i8858b01465edf2a2(l, lid0, t414, x6, x8);
						}
						x51 = t415;
						let t422: R<1>;
						let t423 = bits(&t414);
						if t423.count_ones() <= 2 {
							let t424 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
							let t425 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
							let t426 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
							let mut t427 = [0u32; 8];
							let mut t428 = t423;
							while t428 != 0 {
								let j = t428.trailing_zeros() as usize;
								t428 &= t428 - 1;
								let t429 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t424[j], t425[j], t426[j]);
								t427[j] = t429;
							}
							t422 = core::mem::transmute::<[u32; 8], R<1>>(t427);
						} else {
							t422 = ic6997628f4ae36ea(l, lid0, t414, x6, x8, x11);
						}
						x52 = t422;
						let mut t430 = t414;
						loop {
							let t431: R<1> = R([vcltq_u32(x51[0], x52[0])]);
							t430 = R([vandq_u32(t430[0], t431[0])]);
							if !any(&t430) { break; }
							let t432: R<1> = R([x51[0]]);
							let t433: R<1> = R([x8[0]]);
							let t434 = cat_w(t432, Z1) * cat_w(t433, Z1);
							let t435: R<1> = R([vmulq_u32(t6[0], x51[0])]);
							let t436: R<1> = R([t435[0]]);
							let t437 = x50 + cat_w(t436, Z1);
							let t438 = lda_u64(t437, t430);
							let t439 = t438 - x12;
							let t440: R<2>;
							let t441 = bits(&t430);
							if t441.count_ones() <= 2 {
								let t442 = core::mem::transmute::<R<2>, [u32; 16]>(t434);
								let t443 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
								let t444 = core::mem::transmute::<R<2>, [u32; 16]>(t439);
								let t445 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t446 = [0u32; 16];
								let mut t447 = t441;
								while t447 != 0 {
									let j = t447.trailing_zeros() as usize;
									t447 &= t447 - 1;
									let t448 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t442[8 + j] as u64) << 32 | t442[j] as u64, t443[j], (t444[8 + j] as u64) << 32 | t444[j] as u64, t445[j]);
									let t449: u64 = t448;
									t446[j] = t449 as u32;
									t446[8 + j] = (t449 >> 32) as u32;
								}
								t440 = core::mem::transmute::<[u32; 16], R<2>>(t446);
							} else {
								t440 = i23cab893f6e9a37b(l, lid0, t430, t434, x8, t439, x6);
							}
							let t450 = x15 | t440;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t430[0], t450[r], x15[r])));
							let t451: R<1> = R([vandq_u32(t430[0], live[0])]);
							let t452: R<1> = R([vaddq_u32(x51[0], t25[0])]);
							let t453 = x51;
							x51 = t452;
						}
						res = R(core::array::from_fn(|r| vbslq_u32(t414[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t414[0])]);
					}
					let t454: R<1> = R([vandq_u32(t399[0], live[0])]);
					if any(&t454) {
						let t455: R<1>;
						let t456 = bits(&t454);
						if t456.count_ones() <= 2 {
							let t457 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
							let t458 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
							let mut t459 = [0u32; 8];
							let mut t460 = t456;
							while t460 != 0 {
								let j = t460.trailing_zeros() as usize;
								t460 &= t460 - 1;
								let t461 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t457[j], t458[j]);
								t459[j] = t461;
							}
							t455 = core::mem::transmute::<[u32; 8], R<1>>(t459);
						} else {
							t455 = i8858b01465edf2a2(l, lid0, t454, x6, x10);
						}
						x53 = t455;
						let t462: R<1>;
						let t463 = bits(&t454);
						if t463.count_ones() <= 2 {
							let t464 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
							let t465 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
							let t466 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
							let mut t467 = [0u32; 8];
							let mut t468 = t463;
							while t468 != 0 {
								let j = t468.trailing_zeros() as usize;
								t468 &= t468 - 1;
								let t469 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t464[j], t465[j], t466[j]);
								t467[j] = t469;
							}
							t462 = core::mem::transmute::<[u32; 8], R<1>>(t467);
						} else {
							t462 = ic6997628f4ae36ea(l, lid0, t454, x6, x10, x9);
						}
						x54 = t462;
						let mut t470 = t454;
						loop {
							let t471: R<1> = R([vcltq_u32(x53[0], x54[0])]);
							t470 = R([vandq_u32(t470[0], t471[0])]);
							if !any(&t470) { break; }
							x55 = i22627972c4818d3f(l, lid0, t470, x0b, x0i, x3b, x3i, x53);
							x56 = t0;
							x57 = x11;
							let mut t472 = t470;
							loop {
								let t473 = bits(&t472);
								if t473.count_ones() <= 2 {
									let mut t474 = t473;
									while t474 != 0 {
										let j = t474.trailing_zeros() as usize;
										t474 &= t474 - 1;
										let t475 = core::mem::transmute::<R<2>, [u32; 16]>(x50);
										let mut x50_j: *const u8 = ((t475[8 + j] as u64) << 32 | t475[j] as u64) as usize as *const u8;
										let t476 = core::mem::transmute::<R<2>, [u32; 16]>(x55);
										let mut x55_j: i64 = ((t476[8 + j] as u64) << 32 | t476[j] as u64) as i64;
										let t477 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
										let mut x56_j: u32 = t477[j];
										let t478 = core::mem::transmute::<R<1>, [u32; 8]>(x57);
										let mut x57_j: u32 = t478[j];
										let t479 = core::mem::transmute::<R<1>, [u32; 8]>(x58);
										let mut x58_j: u32 = t479[j];
										loop {
											if !(x56_j < x57_j) { break; }
											x58_j = x56_j.wrapping_add(x57_j).checked_div(2u32).unwrap_or(0);
											if (((x50_j.wrapping_add((((8u32).wrapping_mul(x58_j)) as u64) as usize) as *const i64).read_unaligned()) < (x55_j)) {
												x56_j = x58_j.wrapping_add(1u32);
											} else {
												x57_j = x58_j;
											}
										}
										let mut t480 = words1(x56);
										t480[j] = x56_j as u32;
										x56 = regs1(t480);
										let mut t481 = words1(x57);
										t481[j] = x57_j as u32;
										x57 = regs1(t481);
										let mut t482 = words1(x58);
										t482[j] = x58_j as u32;
										x58 = regs1(t482);
									}
									break;
								}
								let t483: R<1> = R([vcltq_u32(x56[0], x57[0])]);
								t472 = R([vandq_u32(t472[0], t483[0])]);
								if !any(&t472) { break; }
								let t484: R<1> = R([vaddq_u32(x56[0], x57[0])]);
								x58 = R([vshlq_u32(t484[0], vdupq_n_s32(-1))]);
								let t485: R<1> = R([vmulq_u32(t6[0], x58[0])]);
								let t486: R<1> = R([t485[0]]);
								let t487 = x50 + cat_w(t486, Z1);
								let t488 = lda_u64(t487, t472);
								let t489 = lt64s(t488, x55);
								let t490: R<1> = R([vandq_u32(t472[0], t489[0])]);
								{
									let t491: R<1> = R([vaddq_u32(x58[0], t25[0])]);
									x56 = R([vbslq_u32(t490[0], t491[0], x56[0])]);
								}
								let t492: R<1> = R([vbicq_u32(t472[0], t489[0])]);
								{
									x57 = R([vbslq_u32(t492[0], x58[0], x57[0])]);
								}
							}
							let t493: R<1> = R([x53[0]]);
							let t494: R<1> = R([x10[0]]);
							let t495 = cat_w(t493, Z1) * cat_w(t494, Z1);
							let t496: R<2>;
							let t497 = bits(&t470);
							if t497.count_ones() <= 2 {
								let t498 = core::mem::transmute::<R<2>, [u32; 16]>(t495);
								let t499 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
								let t500 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
								let t501 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t502 = [0u32; 16];
								let mut t503 = t497;
								while t503 != 0 {
									let j = t503.trailing_zeros() as usize;
									t503 &= t503 - 1;
									let t504 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t498[8 + j] as u64) << 32 | t498[j] as u64, t499[j], (t500[j] as usize).wrapping_mul(1) as u64, t501[j]);
									let t505: u64 = t504;
									t502[j] = t505 as u32;
									t502[8 + j] = (t505 >> 32) as u32;
								}
								t496 = core::mem::transmute::<[u32; 16], R<2>>(t502);
							} else {
								let t506 = cat_w(lo(x56), Z1);
								t496 = i23cab893f6e9a37b(l, lid0, t470, t495, x10, t506, x6);
							}
							let t507 = x15 | t496;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t470[0], t507[r], x15[r])));
							let t508: R<1> = R([vandq_u32(t470[0], live[0])]);
							let t509: R<1> = R([vaddq_u32(x53[0], t25[0])]);
							let t510 = x53;
							x53 = t509;
						}
						res = R(core::array::from_fn(|r| vbslq_u32(t454[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t454[0])]);
					}
				}
				if any(&live) {
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t24[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `wv_rwalk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1ce21c2b20cca6d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>, x5: bool) -> R<1> {
	let mut x16 = [[0u8; 208]; 8];
	let mut x30 = [[0u8; 208]; 8];
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x31, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z1; 28];
	let [mut x21, mut x32] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x6 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = Z1;
	x7 = t6;
	let t7: R<1>;
	if x5 {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 120);
		let t10 = i6b371e870e33c626(l, lid0, live, t9, x1);
		let t11 = splat(1u32);
		t7 = R([vsubq_u32(t10[0], t11[0])]);
	} else {
		t7 = splat(4294967295u32);
	}
	x8 = t7;
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x6[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	{
		res = R([vbslq_u32(t14[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t14[0])]);
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 120);
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t16);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = t23;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t17 = i4e7f85ed6c92bde8(l, lid0, live, t16, x1);
		}
		let t24 = splat(2u32);
		let t25: R<1> = R([vcneq_u32(t17[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			let t27 = ix_on(t26, t0);
			let t28 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t27, 120);
			let t29: R<1>;
			let t30 = bits(&t26);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t28);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t33 = [0u32; 8];
				let mut t34 = t30;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
					t33[j] = t35;
				}
				t29 = core::mem::transmute::<[u32; 8], R<1>>(t33);
			} else {
				t29 = i4e7f85ed6c92bde8(l, lid0, t26, t28, x1);
			}
			let t36 = ix_on(t26, t0);
			let t37 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t36, 120);
			let t38 = ix_on(t26, t0);
			let t39 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t38, 120);
			let t40 = ix_on(t26, t0);
			let t41 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t40, 120);
			let t42: R<1>;
			let t43 = bits(&t26);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t41);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32);
					t46[j] = t48;
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t46);
			} else {
				t42 = i5eb6b67aede8ef98(l, lid0, t26, t39, t41, t24);
			}
			let t49: R<1> = R([t42[0]]);
			let t50 = t37 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, t26);
			let t52: R<1>;
			let t53 = bits(&t26);
			if t53.count_ones() <= 2 {
				let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
				let t56 = core::mem::transmute::<R<1>, [u32; 8]>(t51);
				let mut t57 = [0u32; 8];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t54[j], t55[j], t56[j] as i32);
					t57[j] = t59;
				}
				t52 = core::mem::transmute::<[u32; 8], R<1>>(t57);
			} else {
				t52 = i4761ca19c80b7dfd(l, lid0, t26, x0b, x0i, x6, t29, t51);
			}
			x9 = t52;
			let t60 = ix_on(t26, t0);
			let t61 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t60, 120);
			let t62: R<1>;
			let t63 = bits(&t26);
			if t63.count_ones() <= 2 {
				let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t69 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t68, t65[j]);
					t66[j] = t69;
				}
				t62 = core::mem::transmute::<[u32; 8], R<1>>(t66);
			} else {
				t62 = i072e3a104ad87eb0(l, lid0, t26, t61, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x10 = t62;
			let t70: R<1> = R([vceqq_u32(x9[0], t12[0])]);
			let t71: R<1> = R([vandq_u32(t26[0], t70[0])]);
			if any(&t71) {
				let t72: R<1> = R([vcneq_u32(x10[0], t12[0])]);
				let mut t73 = Z1;
				let t74: R<1> = R([vandq_u32(t71[0], t72[0])]);
				let t75: R<1> = R([vbicq_u32(t71[0], t72[0])]);
				if any(&t74) {
					let t76 = i844ceb12ad931777(l, lid0, t74, x0b, x0i, x1, x10, x2, x3, x4, t6);
					t73 = R([vbslq_u32(t74[0], t76[0], t73[0])]);
				}
				{
					t73 = R([vbslq_u32(t75[0], t6[0], t73[0])]);
				}
				res = R([vbslq_u32(t71[0], t73[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
			let t77: R<1> = R([vandq_u32(t26[0], live[0])]);
			if any(&t77) {
				let t78 = ix_on(t77, t0);
				let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 120);
				let t80: R<1>;
				let t81 = bits(&t77);
				if t81.count_ones() <= 2 {
					let t82 = core::mem::transmute::<R<2>, [u32; 16]>(t79);
					let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t84 = [0u32; 8];
					let mut t85 = t81;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t82[8 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
						t84[j] = t86;
					}
					t80 = core::mem::transmute::<[u32; 8], R<1>>(t84);
				} else {
					t80 = i4e7f85ed6c92bde8(l, lid0, t77, t79, x1);
				}
				let t87 = splat(4u32);
				x11 = R([vceqq_u32(t80[0], t87[0])]);
				let t88 = ix_on(t77, t0);
				let t89 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t88, 120);
				let t90: R<1>;
				let t91 = bits(&t77);
				if t91.count_ones() <= 2 {
					let t92 = core::mem::transmute::<R<2>, [u32; 16]>(t89);
					let t93 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t94 = [0u32; 8];
					let mut t95 = t91;
					while t95 != 0 {
						let j = t95.trailing_zeros() as usize;
						t95 &= t95 - 1;
						let t96 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8, t93[j], 2u32);
						t94[j] = t96;
					}
					t90 = core::mem::transmute::<[u32; 8], R<1>>(t94);
				} else {
					t90 = i5fc9e3d704c246fd(l, lid0, t77, t89, x6, 2u32);
				}
				x12 = t90;
				let t97: R<1> = R([vceqq_u32(x12[0], t12[0])]);
				let t98: R<1> = R([vandq_u32(x11[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t77[0], t98[0])]);
				{
					res = R([vbslq_u32(t99[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
				let t100: R<1> = R([vandq_u32(t77[0], live[0])]);
				if any(&t100) {
					let mut t101 = Z1;
					let t102: R<1> = R([vandq_u32(t100[0], x11[0])]);
					let t103: R<1> = R([vbicq_u32(t100[0], x11[0])]);
					if any(&t102) {
						let t104 = ix_on(t102, t0);
						let t105 = ld_u64(x0b as *const u8, t104, 120);
						let t106: R<1>;
						let t107 = bits(&t102);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<2>, [u32; 16]>(t105);
							let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t110 = [0u32; 8];
							let mut t111 = t107;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j]);
								t110[j] = vgetq_lane_u32::<0>(t112[0]);
							}
							t106 = core::mem::transmute::<[u32; 8], R<1>>(t110);
						} else {
							t106 = ia931b8b27c609d86(l, lid0, t102, t105, x12);
						}
						t101 = R([vbslq_u32(t102[0], t106[0], t101[0])]);
					}
					{
						t101 = R([vbslq_u32(t103[0], t6[0], t101[0])]);
					}
					x13 = t101;
					let t113 = ix_on(t100, t0);
					let t114 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t113, 120);
					let t115: R<1>;
					let t116 = bits(&t100);
					if t116.count_ones() <= 2 {
						let t117 = core::mem::transmute::<R<2>, [u32; 16]>(t114);
						let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
						let mut t119 = [0u32; 8];
						let mut t120 = t116;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t122 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t121, t118[j]);
							t119[j] = t122;
						}
						t115 = core::mem::transmute::<[u32; 8], R<1>>(t119);
					} else {
						t115 = i072e3a104ad87eb0(l, lid0, t100, t114, x0b.wrapping_add(40u64 as usize), x0i, x6);
					}
					x14 = t115;
					let t123 = ix_on(t100, t0);
					let t124 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t123, 120);
					let t125: R<1>;
					let t126 = bits(&t100);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<2>, [u32; 16]>(t124);
						let t128 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t129 = [0u32; 8];
						let mut t130 = t126;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t127[8 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t128[j]);
							t129[j] = t131;
						}
						t125 = core::mem::transmute::<[u32; 8], R<1>>(t129);
					} else {
						t125 = i4e7f85ed6c92bde8(l, lid0, t100, t124, x1);
					}
					let t132 = splat(3u32);
					let t133: R<1> = R([vceqq_u32(t125[0], t132[0])]);
					let t134: R<1> = R([vandq_u32(t100[0], t133[0])]);
					let mut t135: R<1> = t133;
					if any(&t134) {
						let t136 = ix_on(t134, t0);
						let t137 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t136, 120);
						let t138 = ix_on(t134, t0);
						let t139 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t138, 120);
						let t140 = ix_on(t134, t0);
						let t141 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t140, 120);
						let t142: R<1>;
						let t143 = bits(&t134);
						if t143.count_ones() <= 2 {
							let t144 = core::mem::transmute::<R<2>, [u32; 16]>(t139);
							let t145 = core::mem::transmute::<R<1>, [u32; 8]>(t141);
							let mut t146 = [0u32; 8];
							let mut t147 = t143;
							while t147 != 0 {
								let j = t147.trailing_zeros() as usize;
								t147 &= t147 - 1;
								let t148 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], 2u32);
								t146[j] = t148;
							}
							t142 = core::mem::transmute::<[u32; 8], R<1>>(t146);
						} else {
							t142 = i5eb6b67aede8ef98(l, lid0, t134, t139, t141, t24);
						}
						let t149: R<1> = R([t142[0]]);
						let t150 = t137 + cat_w(t149, Z1);
						let t151 = lda_u32(t150, t134);
						let t152 = splat(0i32 as u32);
						let t153: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t151[0]), vreinterpretq_s32_u32(t152[0]))]);
						t135 = R([vbslq_u32(t134[0], t153[0], t135[0])]);
					}
					x15 = t135;
					let t154 = iddc85b22e4096544(l, lid0, t100, x0b, x0i, x1, x6, x9);
					let t155 = core::mem::transmute::<R<1>, [u32; 8]>(t100);
					for j in 0..8 { if t155[j] != 0 { core::ptr::copy(((t154.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i2d5fe3f334a5d8d1(l, lid0, t100, x0b, x0i, x16.as_mut_ptr() as *const u8, 0u32, x1, x6, x14);
					x17 = idbb6018b887d2e5d(l, lid0, t100, x16.as_mut_ptr() as *const u8, 0u32);
					let mut t156 = t100;
					loop {
						let t157: R<1> = R([vcneq_u32(x17[0], t12[0])]);
						t156 = R([vandq_u32(t156[0], t157[0])]);
						if !any(&t156) { break; }
						let mut t158 = Z1;
						let t159: R<1> = R([vandq_u32(t156[0], x11[0])]);
						let mut t160: R<1> = x11;
						if any(&t159) {
							let t161: R<1> = R([vcgeq_u32(x17[0], x13[0])]);
							let t162: R<1> = R([vbicq_u32(t159[0], t161[0])]);
							let mut t163: R<1> = t161;
							if any(&t162) {
								let t164 = ix_on(t162, t0);
								let t165 = ld_u64(x0b as *const u8, t164, 120);
								let t166 = i528d0ba5eb22eeb9(l, lid0, t162, t165, x12, x17);
								let t167: R<1> = R([vmvnq_u32(t166[0])]);
								t163 = R([vbslq_u32(t162[0], t167[0], t163[0])]);
							}
							t160 = R([vbslq_u32(t159[0], t163[0], t160[0])]);
						}
						let t168: R<1> = R([vandq_u32(t156[0], t160[0])]);
						if any(&t168) {
							t158 = R([vorrq_u32(t158[0], t168[0])]);
						}
						let t169: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t158[0])]);
						if any(&t169) {
							let t170 = ifbc94761d64ae89d(l, lid0, t169, x0b, x0i, x1, x6, x9, x17);
							let t171: R<1> = R([vmvnq_u32(t170[0])]);
							let t172: R<1> = R([vandq_u32(t169[0], t171[0])]);
							if any(&t172) {
								t158 = R([vorrq_u32(t158[0], t172[0])]);
							}
							let t173: R<1> = R([vbicq_u32(vandq_u32(t169[0], live[0]), t158[0])]);
							if any(&t173) {
								let t174: R<1> = R([vcneq_u32(x14[0], t12[0])]);
								let t175: R<1> = R([vandq_u32(t173[0], t174[0])]);
								let mut t176: R<1> = t174;
								if any(&t175) {
									let t177 = ix_on(t175, t0);
									let t178 = ld_u64(x0b as *const u8, t177, 120);
									let t179 = ix_on(t175, t0);
									let t180 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t179, 120);
									let t181 = id7c4fcfb98981686(l, lid0, t175, t178, t180, x0b.wrapping_add(40u64 as usize), x0i, x6, x14, x9, x17, x15);
									let t182: R<1> = R([vmvnq_u32(t181[0])]);
									t176 = R([vbslq_u32(t175[0], t182[0], t176[0])]);
								}
								let t183: R<1> = R([vandq_u32(t173[0], t176[0])]);
								if any(&t183) {
									t158 = R([vorrq_u32(t158[0], t183[0])]);
								}
								let t184: R<1> = R([vbicq_u32(vandq_u32(t173[0], live[0]), t158[0])]);
								if any(&t184) {
									let t185: R<1>;
									let t186 = bits(&t184);
									if t186.count_ones() <= 2 {
										let t187 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t188 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
										let t189 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t190 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t191 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
										let mut t192 = [0u32; 8];
										let mut t193 = t186;
										while t193 != 0 {
											let j = t193.trailing_zeros() as usize;
											t193 &= t193 - 1;
											let t194 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t187[j], t188[j], 1i32, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
											t192[j] = t194;
										}
										t185 = core::mem::transmute::<[u32; 8], R<1>>(t192);
									} else {
										let t195 = splat(1i32 as u32);
										t185 = i44f6a453d4a45f6f(l, lid0, t184, x0b, x0i, x1, x17, t195, x3, x4, x7);
									}
									x7 = R([vbslq_u32(t184[0], t185[0], x7[0])]);
									if x2 {
										res = R([vbslq_u32(t184[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], t184[0])]);
									}
								}
							}
						}
						let t196: R<1> = R([vandq_u32(t156[0], live[0])]);
						let t197 = idbb6018b887d2e5d(l, lid0, t196, x16.as_mut_ptr() as *const u8, 0u32);
						x17 = R([vbslq_u32(t196[0], t197[0], x17[0])]);
						t156 = R([vandq_u32(t156[0], live[0])]);
					}
					let t198: R<1> = R([vandq_u32(t100[0], live[0])]);
					if any(&t198) {
						let t199: R<1> = R([vcneq_u32(x14[0], t12[0])]);
						let mut t200 = Z1;
						let t201: R<1> = R([vandq_u32(t198[0], t199[0])]);
						let t202: R<1> = R([vbicq_u32(t198[0], t199[0])]);
						if any(&t201) {
							let t203 = i844ceb12ad931777(l, lid0, t201, x0b, x0i, x1, x14, x2, x3, x4, x7);
							t200 = R([vbslq_u32(t201[0], t203[0], t200[0])]);
						}
						{
							t200 = R([vbslq_u32(t202[0], x7[0], t200[0])]);
						}
						res = R([vbslq_u32(t198[0], t200[0], res[0])]);
						live = R([vbicq_u32(live[0], t198[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t204 = ix_on(live, t0);
			let t205 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t204, 120);
			let t206: R<1>;
			let t207 = bits(&live);
			if t207.count_ones() <= 2 {
				let t208 = core::mem::transmute::<R<2>, [u32; 16]>(t205);
				let t209 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t210 = [0u32; 8];
				let mut t211 = t207;
				while t211 != 0 {
					let j = t211.trailing_zeros() as usize;
					t211 &= t211 - 1;
					let t212: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t213 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t208[8 + j] as u64) << 32 | t208[j] as u64) as usize as *const u8, t212, t209[j]);
					t210[j] = t213;
				}
				t206 = core::mem::transmute::<[u32; 8], R<1>>(t210);
			} else {
				t206 = i173f440489d068de(l, lid0, live, t205, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x18 = t206;
			let t214: R<1> = R([vcneq_u32(x18[0], t12[0])]);
			let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
			if any(&t215) {
				let t216: R<1>;
				let t217 = bits(&t215);
				if t217.count_ones() <= 2 {
					let t218 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
					let mut t219 = [0u32; 8];
					let mut t220 = t217;
					while t220 != 0 {
						let j = t220.trailing_zeros() as usize;
						t220 &= t220 - 1;
						let t221: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t222 = i652e6620f433241a(l, lid0, splat(u32::MAX), t221, t218[j]);
						t219[j] = t222;
					}
					t216 = core::mem::transmute::<[u32; 8], R<1>>(t219);
				} else {
					t216 = i91ca01abcac2a8ea(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x19 = t216;
				let t223: R<1>;
				let t224 = bits(&t215);
				if t224.count_ones() <= 2 {
					let t225 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
					let mut t226 = [0u32; 8];
					let mut t227 = t224;
					while t227 != 0 {
						let j = t227.trailing_zeros() as usize;
						t227 &= t227 - 1;
						let t228: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t229 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t228, t225[j]);
						t226[j] = t229;
					}
					t223 = core::mem::transmute::<[u32; 8], R<1>>(t226);
				} else {
					t223 = iea8db5a70420b40d(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x20 = t223;
				let t230: R<1> = R([vcgeq_u32(x19[0], x20[0])]);
				let t231: R<1> = R([vandq_u32(t215[0], t230[0])]);
				{
					res = R([vbslq_u32(t231[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vandq_u32(t215[0], live[0])]);
				if any(&t232) {
					let t233 = ix_on(t232, t0);
					let t234 = ld_u64(x0b as *const u8, t233, 120);
					let t235: R<2>;
					let t236 = bits(&t232);
					if t236.count_ones() <= 2 {
						let t237 = core::mem::transmute::<R<2>, [u32; 16]>(t234);
						let t238 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
						let mut t239 = [0u32; 16];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t242 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t237[8 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t241, t238[j]);
							let t243: u64 = t242 as usize as u64;
							t239[j] = t243 as u32;
							t239[8 + j] = (t243 >> 32) as u32;
						}
						t235 = core::mem::transmute::<[u32; 16], R<2>>(t239);
					} else {
						t235 = i47e8eb63fcaf4db5(l, lid0, t232, t234, x0b.wrapping_add(40u64 as usize), x0i, x18);
					}
					x21 = t235;
					let t244 = addrs_w(x21, t232);
					x22 = x19;
					let mut t245 = t232;
					loop {
						let t246: R<1> = R([vcltq_u32(x22[0], x20[0])]);
						t245 = R([vandq_u32(t245[0], t246[0])]);
						if !any(&t245) { break; }
						let mut t247 = Z1;
						let t248 = ix_on(t245, t0);
						let t249 = ld_u64(x0b as *const u8, t248, 120);
						let t250: R<2>;
						let t251 = bits(&t245);
						if t251.count_ones() <= 2 {
							let t252 = core::mem::transmute::<R<2>, [u32; 16]>(t249);
							let mut t253 = [0u32; 16];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t252[8 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[8 + j] = (t256 >> 32) as u32;
							}
							t250 = core::mem::transmute::<[u32; 16], R<2>>(t253);
						} else {
							t250 = i69fd804c4ed87f4a(l, lid0, t245, t249);
						}
						i452c62fb3619d241(l, lid0, t245, t250, 1u32);
						let t257 = i82b30e8a5282afe1(l, lid0, t245, x0b, x0i, x1, x21, x22);
						let t258: R<1> = R([vmvnq_u32(t257[0])]);
						let t259: R<1> = R([vandq_u32(t245[0], t258[0])]);
						if any(&t259) {
							t247 = R([vorrq_u32(t247[0], t259[0])]);
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t245[0], live[0]), t247[0])]);
						if any(&t260) {
							let t261: R<1>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = core::mem::transmute::<R<2>, [u32; 16]>(x21);
								let t264 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
								let mut t265 = [0u32; 8];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t263[8 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j]);
									t265[j] = t267 as u32;
								}
								t261 = core::mem::transmute::<[u32; 8], R<1>>(t265);
							} else {
								t261 = i1c16358baa90b734(l, lid0, t260, x21, x22);
							}
							let t268: R<1>;
							let t269 = bits(&t260);
							if t269.count_ones() <= 2 {
								let t270 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t271 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
								let t272 = core::mem::transmute::<R<1>, [u32; 8]>(t261);
								let t273 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
								let t274 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t275 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
								let mut t276 = [0u32; 8];
								let mut t277 = t269;
								while t277 != 0 {
									let j = t277.trailing_zeros() as usize;
									t277 &= t277 - 1;
									let t278 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t270[j], t271[j], t272[j] as i32, ((t273[8 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8, t274[j], t275[j]);
									t276[j] = t278;
								}
								t268 = core::mem::transmute::<[u32; 8], R<1>>(t276);
							} else {
								t268 = i44f6a453d4a45f6f(l, lid0, t260, x0b, x0i, x1, x22, t261, x3, x4, x7);
							}
							x7 = R([vbslq_u32(t260[0], t268[0], x7[0])]);
							if x2 {
								res = R([vbslq_u32(t260[0], x7[0], res[0])]);
								live = R([vbicq_u32(live[0], t260[0])]);
							}
						}
						let t279: R<1> = R([vandq_u32(t245[0], live[0])]);
						let t280 = x22;
						x22 = R([vsubq_u32(x22[0], t279[0])]);
						t245 = R([vandq_u32(t245[0], live[0])]);
					}
					let t281: R<1> = R([vandq_u32(t232[0], live[0])]);
					if any(&t281) {
						res = R([vbslq_u32(t281[0], x7[0], res[0])]);
						live = R([vbicq_u32(live[0], t281[0])]);
					}
				}
			}
			if any(&live) {
				let t282: R<1>;
				let t283 = bits(&live);
				if t283.count_ones() <= 2 {
					let mut t284 = [0u32; 8];
					let mut t285 = t283;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t287 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t286);
						t284[j] = if t287 { u32::MAX } else { 0 };
					}
					t282 = core::mem::transmute::<[u32; 8], R<1>>(t284);
				} else {
					t282 = i7813a1234be5318a(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t288: R<1> = R([vmvnq_u32(t282[0])]);
				let t289: R<1> = R([vandq_u32(live[0], t288[0])]);
				{
					res = R([vbslq_u32(t289[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t289[0])]);
				}
				if any(&live) {
					let t290 = ix_on(live, t0);
					let t291 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t290, 120);
					let t292: R<1>;
					let t293 = bits(&live);
					if t293.count_ones() <= 2 {
						let t294 = core::mem::transmute::<R<2>, [u32; 16]>(t291);
						let t295 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
						let mut t296 = [0u32; 8];
						let mut t297 = t293;
						while t297 != 0 {
							let j = t297.trailing_zeros() as usize;
							t297 &= t297 - 1;
							let t298 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t294[8 + j] as u64) << 32 | t294[j] as u64) as usize as *const u8, t295[j], 2u32);
							t296[j] = t298;
						}
						t292 = core::mem::transmute::<[u32; 8], R<1>>(t296);
					} else {
						t292 = i5fc9e3d704c246fd(l, lid0, live, t291, x6, 2u32);
					}
					x23 = R([vbslq_u32(live[0], t292[0], x23[0])]);
					let t299 = ix_on(live, t0);
					let t300 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t299, 120);
					let t301: R<1>;
					let t302 = bits(&live);
					if t302.count_ones() <= 2 {
						let t303 = core::mem::transmute::<R<2>, [u32; 16]>(t300);
						let t304 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
						let mut t305 = [0u32; 8];
						let mut t306 = t302;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t303[8 + j] as u64) << 32 | t303[j] as u64) as usize as *const u8, t304[j], 3u32);
							t305[j] = t307;
						}
						t301 = core::mem::transmute::<[u32; 8], R<1>>(t305);
					} else {
						t301 = i5fc9e3d704c246fd(l, lid0, live, t300, x6, 3u32);
					}
					x24 = t301;
					let t308 = ix_on(live, t0);
					let t309 = ld_u64(x0b as *const u8, t308, 120);
					let t310: R<1>;
					let t311 = bits(&live);
					if t311.count_ones() <= 2 {
						let t312 = core::mem::transmute::<R<2>, [u32; 16]>(t309);
						let t313 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
						let mut t314 = [0u32; 8];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t312[8 + j] as u64) << 32 | t312[j] as u64) as usize as *const u8, t313[j]);
							t314[j] = vgetq_lane_u32::<0>(t316[0]);
						}
						t310 = core::mem::transmute::<[u32; 8], R<1>>(t314);
					} else {
						t310 = ia931b8b27c609d86(l, lid0, live, t309, x23);
					}
					x25 = t310;
					let t317 = ix_on(live, t0);
					let t318 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t317, 120);
					let t319: R<1>;
					let t320 = bits(&live);
					if t320.count_ones() <= 2 {
						let t321 = core::mem::transmute::<R<2>, [u32; 16]>(t318);
						let t322 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t323 = [0u32; 8];
						let mut t324 = t320;
						while t324 != 0 {
							let j = t324.trailing_zeros() as usize;
							t324 &= t324 - 1;
							let t325 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t321[8 + j] as u64) << 32 | t321[j] as u64) as usize as *const u8, t322[j]);
							t323[j] = if t325 { u32::MAX } else { 0 };
						}
						t319 = core::mem::transmute::<[u32; 8], R<1>>(t323);
					} else {
						t319 = i9b718872bf565273(l, lid0, live, t318, x1);
					}
					let mut t326 = Z1;
					let t327: R<1> = R([vandq_u32(live[0], t319[0])]);
					let t328: R<1> = R([vbicq_u32(live[0], t319[0])]);
					{
						let t329 = splat((-1i32) as u32);
						t326 = R([vbslq_u32(t327[0], t329[0], t326[0])]);
					}
					{
						let t330 = splat(1i32 as u32);
						t326 = R([vbslq_u32(t328[0], t330[0], t326[0])]);
					}
					x26 = t326;
					let t331: R<1>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let mut t333 = [0u32; 8];
						let mut t334 = t332;
						while t334 != 0 {
							let j = t334.trailing_zeros() as usize;
							t334 &= t334 - 1;
							let t335 = i52f5e057e1108c9d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t333[j] = vgetq_lane_u32::<0>(t335[0]);
						}
						t331 = core::mem::transmute::<[u32; 8], R<1>>(t333);
					} else {
						t331 = i9ff2b72a6705cdb7(l, lid0, live, x0b, x0i);
					}
					x27 = R([vbslq_u32(live[0], t331[0], x27[0])]);
					let t336: R<1>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let t338 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
						let t339 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
						let mut t340 = [0u32; 8];
						let mut t341 = t337;
						while t341 != 0 {
							let j = t341.trailing_zeros() as usize;
							t341 &= t341 - 1;
							let t342: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t343 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t342, t338[j] as i32, t339[j] != 0);
							t340[j] = if t343 { u32::MAX } else { 0 };
						}
						t336 = core::mem::transmute::<[u32; 8], R<1>>(t340);
					} else {
						t336 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x26, x27);
					}
					x28 = t336;
					let t344: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
					let t345: R<1>;
					let t346 = bits(&live);
					if t346.count_ones() <= 2 {
						let t347 = core::mem::transmute::<R<1>, [u32; 8]>(t344);
						let t348 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
						let mut t349 = [0u32; 8];
						let mut t350 = t346;
						while t350 != 0 {
							let j = t350.trailing_zeros() as usize;
							t350 &= t350 - 1;
							let t351: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t352 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t351, t347[j] as i32, t348[j] != 0);
							t349[j] = if t352 { u32::MAX } else { 0 };
						}
						t345 = core::mem::transmute::<[u32; 8], R<1>>(t349);
					} else {
						t345 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t344, x27);
					}
					x29 = t345;
					let t353: R<1> = R([vceqq_u32(x24[0], t12[0])]);
					let t354: R<1> = R([vandq_u32(live[0], t353[0])]);
					if any(&t354) {
						let t355: R<1> = R([vceqq_u32(x23[0], t12[0])]);
						let t356: R<1> = R([vmvnq_u32(x29[0])]);
						let t357: R<1> = R([vorrq_u32(t355[0], t356[0])]);
						let t358: R<1> = R([vandq_u32(t354[0], t357[0])]);
						{
							res = R([vbslq_u32(t358[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t358[0])]);
						}
						let t359: R<1> = R([vandq_u32(t354[0], live[0])]);
						if any(&t359) {
							let t360 = ix_on(t359, t0);
							let t361 = ld_u64(x0b as *const u8, t360, 120);
							let t362 = i759d10f533d75784(l, lid0, t359, t361, x23);
							let t363 = core::mem::transmute::<R<1>, [u32; 8]>(t359);
							for j in 0..8 { if t363[j] != 0 { core::ptr::copy(((t362.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x30.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x31 = idbb6018b887d2e5d(l, lid0, t359, x30.as_mut_ptr() as *const u8, 0u32);
							let mut t364 = t359;
							loop {
								let t365: R<1> = R([vcneq_u32(x31[0], t12[0])]);
								t364 = R([vandq_u32(t364[0], t365[0])]);
								if !any(&t364) { break; }
								let mut t366 = Z1;
								let t367 = i73072b2596a7e4dd(l, lid0, t364, x0b, x0i, x1, x6, x23, x31, x8);
								let t368: R<1> = R([vmvnq_u32(t367[0])]);
								let t369: R<1> = R([vbicq_u32(t364[0], t368[0])]);
								let mut t370: R<1> = t368;
								if any(&t369) {
									let t371 = i59be2b1a484bcae5(l, lid0, t369, x0b, x0i, x1, x6, x31, -1i32);
									let t372: R<1> = R([vmvnq_u32(t371[0])]);
									t370 = R([vbslq_u32(t369[0], t372[0], t370[0])]);
								}
								let t373: R<1> = R([vandq_u32(t364[0], t370[0])]);
								if any(&t373) {
									t366 = R([vorrq_u32(t366[0], t373[0])]);
								}
								let t374: R<1> = R([vbicq_u32(vandq_u32(t364[0], live[0]), t366[0])]);
								if any(&t374) {
									let t375: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
									let t376 = i532a60f8ab4a721f(l, lid0, t374, x0b, x0i, x1, x6, x5, x31, t375, x23, x3, x4, x7);
									x7 = R([vbslq_u32(t374[0], t376[0], x7[0])]);
									let t377: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
									let t378: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t377[0])]);
									let t379: R<1> = R([vandq_u32(t374[0], t378[0])]);
									{
										res = R([vbslq_u32(t379[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], t379[0])]);
									}
								}
								let t380: R<1> = R([vandq_u32(t364[0], live[0])]);
								let t381 = idbb6018b887d2e5d(l, lid0, t380, x30.as_mut_ptr() as *const u8, 0u32);
								x31 = R([vbslq_u32(t380[0], t381[0], x31[0])]);
								t364 = R([vandq_u32(t364[0], live[0])]);
							}
							let t382: R<1> = R([vandq_u32(t359[0], live[0])]);
							if any(&t382) {
								res = R([vbslq_u32(t382[0], x7[0], res[0])]);
								live = R([vbicq_u32(live[0], t382[0])]);
							}
						}
					}
					if any(&live) {
						let t383 = ix_on(live, t0);
						let t384 = ld_u64(x0b as *const u8, t383, 120);
						let t385: R<2>;
						let t386 = bits(&live);
						if t386.count_ones() <= 2 {
							let t387 = core::mem::transmute::<R<2>, [u32; 16]>(t384);
							let mut t388 = [0u32; 16];
							let mut t389 = t386;
							while t389 != 0 {
								let j = t389.trailing_zeros() as usize;
								t389 &= t389 - 1;
								let t390 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t387[8 + j] as u64) << 32 | t387[j] as u64) as usize as *const u8);
								let t391: u64 = t390 as usize as u64;
								t388[j] = t391 as u32;
								t388[8 + j] = (t391 >> 32) as u32;
							}
							t385 = core::mem::transmute::<[u32; 16], R<2>>(t388);
						} else {
							t385 = i69fd804c4ed87f4a(l, lid0, live, t384);
						}
						x32 = t385;
						let t392 = addrs_w(x32, live);
						x33 = R([vbslq_u32(live[0], x25[0], x33[0])]);
						let mut t393 = Z1;
						let t394: R<1> = R([vandq_u32(live[0], x28[0])]);
						let t395: R<1> = R([vbicq_u32(live[0], x28[0])]);
						if any(&t394) {
							let t396 = ix_on(t394, t0);
							let t397 = ld_u64(x0b as *const u8, t396, 120);
							let t398: R<1>;
							let t399 = bits(&t394);
							if t399.count_ones() <= 2 {
								let t400 = core::mem::transmute::<R<2>, [u32; 16]>(t397);
								let t401 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
								let mut t402 = [0u32; 8];
								let mut t403 = t399;
								while t403 != 0 {
									let j = t403.trailing_zeros() as usize;
									t403 &= t403 - 1;
									let t404 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t400[8 + j] as u64) << 32 | t400[j] as u64) as usize as *const u8, t401[j]);
									t402[j] = vgetq_lane_u32::<0>(t404[0]);
								}
								t398 = core::mem::transmute::<[u32; 8], R<1>>(t402);
							} else {
								t398 = ia931b8b27c609d86(l, lid0, t394, t397, x24);
							}
							t393 = R([vbslq_u32(t394[0], t398[0], t393[0])]);
						}
						{
							t393 = R([vbslq_u32(t395[0], x25[0], t393[0])]);
						}
						x34 = R([vbslq_u32(live[0], t393[0], x34[0])]);
						let mut t405 = live;
						loop {
							let t406: R<1> = R([vcltq_u32(x33[0], x34[0])]);
							t405 = R([vandq_u32(t405[0], t406[0])]);
							if !any(&t405) { break; }
							let mut t407 = Z1;
							i452c62fb3619d241(l, lid0, t405, x32, 1u32);
							let t408 = ix_on(t405, t0);
							let t409 = ld_u64(x0b as *const u8, t408, 120);
							let t410 = i528d0ba5eb22eeb9(l, lid0, t405, t409, x24, x33);
							let t411: R<1> = R([vmvnq_u32(t410[0])]);
							let t412: R<1> = R([vbicq_u32(t405[0], t411[0])]);
							let mut t413: R<1> = t411;
							if any(&t412) {
								let t414 = i73072b2596a7e4dd(l, lid0, t412, x0b, x0i, x1, x6, x24, x33, x8);
								let t415: R<1> = R([vmvnq_u32(t414[0])]);
								t413 = R([vbslq_u32(t412[0], t415[0], t413[0])]);
							}
							let t416: R<1> = R([vbicq_u32(t405[0], t413[0])]);
							let mut t417: R<1> = t413;
							if any(&t416) {
								let t418 = i59be2b1a484bcae5(l, lid0, t416, x0b, x0i, x1, x6, x33, 1i32);
								let t419: R<1> = R([vmvnq_u32(t418[0])]);
								t417 = R([vbslq_u32(t416[0], t419[0], t417[0])]);
							}
							let t420: R<1> = R([vandq_u32(t405[0], t417[0])]);
							if any(&t420) {
								t407 = R([vorrq_u32(t407[0], t420[0])]);
							}
							let t421: R<1> = R([vbicq_u32(vandq_u32(t405[0], live[0]), t407[0])]);
							if any(&t421) {
								let t422 = i532a60f8ab4a721f(l, lid0, t421, x0b, x0i, x1, x6, x5, x33, x26, x24, x3, x4, x7);
								x7 = R([vbslq_u32(t421[0], t422[0], x7[0])]);
								let t423: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
								let t424: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t423[0])]);
								let t425: R<1> = R([vandq_u32(t421[0], t424[0])]);
								{
									res = R([vbslq_u32(t425[0], x7[0], res[0])]);
									live = R([vbicq_u32(live[0], t425[0])]);
								}
							}
							let t426: R<1> = R([vandq_u32(t405[0], live[0])]);
							let t427 = x33;
							x33 = R([vsubq_u32(x33[0], t426[0])]);
							t405 = R([vandq_u32(t405[0], live[0])]);
						}
						if any(&live) {
							let t428: R<1> = R([vceqq_u32(x23[0], t12[0])]);
							let t429: R<1> = R([vmvnq_u32(x29[0])]);
							let t430: R<1> = R([vorrq_u32(t428[0], t429[0])]);
							let t431: R<1> = R([vandq_u32(live[0], t430[0])]);
							{
								res = R([vbslq_u32(t431[0], x7[0], res[0])]);
								live = R([vbicq_u32(live[0], t431[0])]);
							}
							if any(&live) {
								x35 = R([vbslq_u32(live[0], x24[0], x35[0])]);
								let mut t432 = live;
								loop {
									let t433: R<1> = R([vcneq_u32(x35[0], t12[0])]);
									let t434: R<1> = R([vcneq_u32(x35[0], x23[0])]);
									let t435: R<1> = R([vandq_u32(t433[0], t434[0])]);
									t432 = R([vandq_u32(t432[0], t435[0])]);
									if !any(&t432) { break; }
									let t436 = ix_on(t432, t0);
									let t437 = ld_u64(x0b as *const u8, t436, 120);
									let t438 = i8606449c724b172b(l, lid0, t432, t437, x35);
									let t439 = iota(0u32);
									let t440 = ix_on(t432, t439);
									let t441 = ld_u32((t438.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t440, 80);
									x35 = R([vbslq_u32(t432[0], t441[0], x35[0])]);
								}
								let t442: R<1> = R([vceqq_u32(x35[0], x23[0])]);
								let t443: R<1> = R([vandq_u32(live[0], t442[0])]);
								if any(&t443) {
									x35 = x24;
									let mut t444 = t443;
									loop {
										let t445: R<1> = R([vcneq_u32(x35[0], x23[0])]);
										t444 = R([vandq_u32(t444[0], t445[0])]);
										if !any(&t444) { break; }
										let mut t446 = Z1;
										let t447 = ix_on(t444, t0);
										let t448 = ld_u64(x0b as *const u8, t447, 120);
										let t449 = i8606449c724b172b(l, lid0, t444, t448, x35);
										x37 = 0u32;
										let t450: R<1>;
										let t451 = bits(&t444);
										if t451.count_ones() <= 2 {
											let mut t452 = [0u32; 8];
											let mut t453 = t451;
											while t453 != 0 {
												let j = t453.trailing_zeros() as usize;
												t453 &= t453 - 1;
												let t454: *const u8 = ((t449.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t455 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t454);
												t452[j] = t455;
											}
											t450 = core::mem::transmute::<[u32; 8], R<1>>(t452);
										} else {
											t450 = i54e2521cc0e44927(l, lid0, t444, t449.as_ptr() as *const u8, 0u32);
										}
										x38 = t450;
										let mut t456 = t444;
										loop {
											let t457 = splat(x37);
											let t458: R<1> = R([vcltq_u32(t457[0], x38[0])]);
											t456 = R([vandq_u32(t456[0], t458[0])]);
											if !any(&t456) { break; }
											let mut t459 = Z1;
											i452c62fb3619d241(l, lid0, t456, x32, 1u32);
											let t460 = ix_on(t456, t0);
											let t461 = ld_u64(x0b as *const u8, t460, 120);
											let t462 = splat(x37);
											x39 = i9a1fe2a11c6bd03a(l, lid0, t456, t461, t449.as_ptr() as *const u8, 0u32, t462);
											let t463: R<1> = R([vceqq_u32(x39[0], t12[0])]);
											let t464: R<1> = R([vcgeq_u32(x39[0], x25[0])]);
											let t465: R<1> = R([vorrq_u32(t463[0], t464[0])]);
											let t466: R<1> = R([vbicq_u32(t456[0], t465[0])]);
											let mut t467: R<1> = t465;
											if any(&t466) {
												let t468 = ix_on(t466, t0);
												let t469 = ld_u64(x0b as *const u8, t468, 120);
												let t470 = iota(0u32);
												let t471 = ix_on(t466, t470);
												let t472 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t471, 80);
												let t473 = i528d0ba5eb22eeb9(l, lid0, t466, t469, t472, x39);
												let t474: R<1> = R([vmvnq_u32(t473[0])]);
												t467 = R([vbslq_u32(t466[0], t474[0], t467[0])]);
											}
											let t475: R<1> = R([vbicq_u32(t456[0], t467[0])]);
											let mut t476: R<1> = t467;
											if any(&t475) {
												let t477 = i73072b2596a7e4dd(l, lid0, t475, x0b, x0i, x1, x6, x23, x39, x8);
												let t478: R<1> = R([vmvnq_u32(t477[0])]);
												t476 = R([vbslq_u32(t475[0], t478[0], t476[0])]);
											}
											let t479: R<1> = R([vbicq_u32(t456[0], t476[0])]);
											let mut t480: R<1> = t476;
											if any(&t479) {
												let t481 = i59be2b1a484bcae5(l, lid0, t479, x0b, x0i, x1, x6, x39, -1i32);
												let t482: R<1> = R([vmvnq_u32(t481[0])]);
												t480 = R([vbslq_u32(t479[0], t482[0], t480[0])]);
											}
											let t483: R<1> = R([vandq_u32(t456[0], t480[0])]);
											if any(&t483) {
												t459 = R([vorrq_u32(t459[0], t483[0])]);
											}
											let t484: R<1> = R([vbicq_u32(vandq_u32(t456[0], live[0]), t459[0])]);
											if any(&t484) {
												let t485: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
												let t486 = i532a60f8ab4a721f(l, lid0, t484, x0b, x0i, x1, x6, x5, x39, t485, x23, x3, x4, x7);
												x7 = R([vbslq_u32(t484[0], t486[0], x7[0])]);
												let t487: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
												let t488: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t487[0])]);
												let t489: R<1> = R([vandq_u32(t484[0], t488[0])]);
												{
													res = R([vbslq_u32(t489[0], x7[0], res[0])]);
													live = R([vbicq_u32(live[0], t489[0])]);
												}
											}
											let t490: R<1> = R([vandq_u32(t456[0], live[0])]);
											let t491 = x37;
											x37 = x37.wrapping_add(1u32);
											t456 = R([vandq_u32(t456[0], live[0])]);
										}
										let t492: R<1> = R([vbicq_u32(vandq_u32(t444[0], live[0]), t446[0])]);
										if any(&t492) {
											let t493 = iota(0u32);
											let t494 = ix_on(t492, t493);
											let t495 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t494, 80);
											x35 = R([vbslq_u32(t492[0], t495[0], x35[0])]);
										}
										let t496: R<1> = R([vandq_u32(t444[0], live[0])]);
										t444 = R([vandq_u32(t444[0], live[0])]);
									}
									let t497: R<1> = R([vandq_u32(t443[0], live[0])]);
									if any(&t497) {
										res = R([vbslq_u32(t497[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], t497[0])]);
									}
								}
								if any(&live) {
									x40 = 0u32;
									let mut t498 = live;
									loop {
										let t499 = splat(x40);
										let t500: R<1> = R([vcltq_u32(t499[0], x25[0])]);
										t498 = R([vandq_u32(t498[0], t500[0])]);
										if !any(&t498) { break; }
										let mut t501 = Z1;
										i452c62fb3619d241(l, lid0, t498, x32, 1u32);
										let t502 = ix_on(t498, t0);
										let t503 = ld_u64(x0b as *const u8, t502, 120);
										let t504 = splat(x40);
										let t505 = i528d0ba5eb22eeb9(l, lid0, t498, t503, x23, t504);
										let t506: R<1> = R([vmvnq_u32(t505[0])]);
										let t507: R<1> = R([vbicq_u32(t498[0], t506[0])]);
										let mut t508: R<1> = t506;
										if any(&t507) {
											let t509 = ix_on(t507, t0);
											let t510 = ld_u64(x0b as *const u8, t509, 120);
											let t511 = splat(x40);
											let t512 = i528d0ba5eb22eeb9(l, lid0, t507, t510, x24, t511);
											t508 = R([vbslq_u32(t507[0], t512[0], t508[0])]);
										}
										let t513: R<1> = R([vbicq_u32(t498[0], t508[0])]);
										let mut t514: R<1> = t508;
										if any(&t513) {
											let t515 = splat(x40);
											let t516 = i73072b2596a7e4dd(l, lid0, t513, x0b, x0i, x1, x6, x23, t515, x8);
											let t517: R<1> = R([vmvnq_u32(t516[0])]);
											t514 = R([vbslq_u32(t513[0], t517[0], t514[0])]);
										}
										let t518: R<1> = R([vbicq_u32(t498[0], t514[0])]);
										let mut t519: R<1> = t514;
										if any(&t518) {
											let t520 = splat(x40);
											let t521 = i59be2b1a484bcae5(l, lid0, t518, x0b, x0i, x1, x6, t520, -1i32);
											let t522: R<1> = R([vmvnq_u32(t521[0])]);
											t519 = R([vbslq_u32(t518[0], t522[0], t519[0])]);
										}
										let t523: R<1> = R([vandq_u32(t498[0], t519[0])]);
										if any(&t523) {
											t501 = R([vorrq_u32(t501[0], t523[0])]);
										}
										let t524: R<1> = R([vbicq_u32(vandq_u32(t498[0], live[0]), t501[0])]);
										if any(&t524) {
											let t525: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[0])))]);
											let t526 = splat(x40);
											let t527 = i532a60f8ab4a721f(l, lid0, t524, x0b, x0i, x1, x6, x5, t526, t525, x23, x3, x4, x7);
											x7 = R([vbslq_u32(t524[0], t527[0], x7[0])]);
											let t528: R<1> = R([vcgtq_u32(x7[0], t6[0])]);
											let t529: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t528[0])]);
											let t530: R<1> = R([vandq_u32(t524[0], t529[0])]);
											{
												res = R([vbslq_u32(t530[0], x7[0], res[0])]);
												live = R([vbicq_u32(live[0], t530[0])]);
											}
										}
										let t531: R<1> = R([vandq_u32(t498[0], live[0])]);
										let t532 = x40;
										x40 = x40.wrapping_add(1u32);
										t498 = R([vandq_u32(t498[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x7[0], res[0])]);
										live = R([vbicq_u32(live[0], live[0])]);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `consolidate_encwords_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1e4c4b6cd40a113(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2dedd807cbd4514d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2dedd807cbd4514d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_retract_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id21e51621d1c336e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26: [R<2>; 16] = [Z2; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z1; 10];
	let [mut x25, mut x28] = [Z2; 2];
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
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i46ebc22fc159fcb3(l, lid0, live, x11, x12, x10, x13, x14);
		let t11: R<1>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(8 * r))));
		} else {
			let mut t13 = Z1;
			if ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x12 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		x16 = t11;
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vceqq_u32(x15[0], t18[0])]);
		let t20 = splat(268435455u32);
		let t21: R<1> = R([vceqq_u32(x16[0], t20[0])]);
		let t22: R<1> = R([vorrq_u32(t19[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		{
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t24: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t25 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t24 = R(core::array::from_fn(|r| vld1q_u32((t25 as *const u32).add(8 * r))));
			} else {
				let mut t26 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t27 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t28 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t26 = ldj_u32(|j| t27.add(j * t28) as *const u8);
				} else {
					let t29: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t30 = ix_on(live, t29);
					t26 = ld_u32(x12 as *const u8, t30, 1);
				}
				t24 = t26;
			}
			x17 = t24;
			let t31: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t32 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t31 = R(core::array::from_fn(|r| vld1q_u32((t32 as *const u32).add(8 * r))));
			} else {
				let mut t33 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t34 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t35 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t33 = ldj_u32(|j| t34.add(j * t35) as *const u8);
				} else {
					let t36: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t37 = ix_on(live, t36);
					t33 = ld_u32(x12 as *const u8, t37, 1);
				}
				t31 = t33;
			}
			x18 = t31;
			let t38 = splat64(x11 as usize as u64);
			x19 = i5fc9e3d704c246fd(l, lid0, live, t38, x18, 2u32);
			let t39: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t40 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t39 = R(core::array::from_fn(|r| vld1q_u32((t40 as *const u32).add(8 * r))));
			} else {
				let mut t41 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t42 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t43 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t41 = ldj_u32(|j| t42.add(j * t43) as *const u8);
				} else {
					let t44: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t45 = ix_on(live, t44);
					t41 = ld_u32(x12 as *const u8, t45, 1);
				}
				t39 = t41;
			}
			x20 = t39;
			let t46 = splat64(x11 as usize as u64);
			x21 = i5fc9e3d704c246fd(l, lid0, live, t46, x18, 1u32);
			x22 = i1b84dd4e4cb489a6(l, lid0, live, x17);
			x23 = ib927e19b631d6c14(l, lid0, live, x17);
			let t47 = splat(7u32);
			let t48: R<1> = R([vceqq_u32(x17[0], t47[0])]);
			let mut t49 = Z1;
			let t50: R<1> = R([vandq_u32(live[0], t48[0])]);
			let t51: R<1> = R([vbicq_u32(live[0], t48[0])]);
			if any(&t50) {
				let t52: R<1>;
				if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
					let t53 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					t52 = R(core::array::from_fn(|r| vld1q_u32((t53 as *const u32).add(8 * r))));
				} else {
					let mut t54 = Z1;
					if ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
						let t55 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
						let t56 = (8u32.wrapping_mul(4u32) as usize) * 1;
						t54 = ldj_u32(|j| t55.add(j * t56) as *const u8);
					} else {
						let t57: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
						let t58 = ix_on(t50, t57);
						t54 = ld_u32(x12 as *const u8, t58, 1);
					}
					t52 = t54;
				}
				t49 = R([vbslq_u32(t50[0], t52[0], t49[0])]);
			}
			{
				t49 = R([vbslq_u32(t51[0], x16[0], t49[0])]);
			}
			x24 = t49;
			let t59: R<1> = R([vceqq_u32(x24[0], t20[0])]);
			let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
			{
				live = R([vbicq_u32(live[0], t60[0])]);
			}
			if any(&live) {
				let t61 = splat(2u32);
				let t62: R<1> = R([vaddq_u32(t61[0], x15[0])]);
				let t63 = ix_on(live, t62);
				let t64 = arg1 as *const u32;
				let mut t65 = Z1;
				let t66 = words1(t63);
				t65 = ldj_u32(|j| t64.add(t66[j] as usize) as *const u8);
				let t67 = splat64(arg0 as usize as u64);
				x25 = i46ba30499d95dd4a(l, lid0, live, t67, t65);
				let t68 = addrs_w(x25, live);
				x27 = 0u32;
				let mut t69 = live;
				loop {
					let t70 = splat(x27);
					let t71: R<1> = R([vcltq_u32(t70[0], x21[0])]);
					t69 = R([vandq_u32(t69[0], t71[0])]);
					if !any(&t69) { break; }
					let t72 = splat64(arg0 as usize as u64);
					let t73 = splat(x27);
					x28 = i726eb9c947aab882(l, lid0, t69, t72, x19, x20, t73);
					let t74 = splat(x27.wrapping_add(1u32));
					let t75: R<1> = R([vcltq_u32(t74[0], x21[0])]);
					let t76: R<1> = R([vandq_u32(t69[0], t75[0])]);
					{
						let t77 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
						x26[t77] = R(core::array::from_fn(|r| vbslq_u32(t76[0], x28[r], x26[t77][r])));
					}
					let t78: R<1> = R([vandq_u32(t69[0], x22[0])]);
					{
						let t79 = bits(&t78);
						if t79.count_ones() <= 2 {
							let t80 = core::mem::transmute::<R<2>, [u32; 16]>(x25);
							let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
							let t82 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
							let mut t83 = t79;
							while t83 != 0 {
								let j = t83.trailing_zeros() as usize;
								t83 &= t83 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, t81[j], x27, ((t82[8 + j] as u64) << 32 | t82[j] as u64) as i64);
							}
						} else {
							let t84 = splat(x27);
							ieada0311f9031904(l, lid0, t78, x25, x16, t84, x28);
						}
					}
					let t85: R<1> = R([vandq_u32(t69[0], x23[0])]);
					if any(&t85) {
						let t86 = splat(x27.wrapping_add(1u32));
						let t87: R<1> = R([vceqq_u32(t86[0], x21[0])]);
						let mut t88 = Z2;
						let t89: R<1> = R([vandq_u32(t85[0], t87[0])]);
						let t90: R<1> = R([vbicq_u32(t85[0], t87[0])]);
						if any(&t89) {
							let t91: R<1>;
							if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
								let t92 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
								t91 = R(core::array::from_fn(|r| vld1q_u32((t92 as *const u32).add(8 * r))));
							} else {
								let mut t93 = Z1;
								if ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
									let t94 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
									let t95 = (8u32.wrapping_mul(4u32) as usize) * 1;
									t93 = ldj_u32(|j| t94.add(j * t95) as *const u8);
								} else {
									let t96: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
									let t97 = ix_on(t89, t96);
									t93 = ld_u32(x12 as *const u8, t97, 1);
								}
								t91 = t93;
							}
							let t98: R<1> = R([vsubq_u32(t18[0], t91[0])]);
							let t99 = cat_w(lo(t98), Z1);
							t88 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t99[r], t88[r])));
						}
						{
							t88 = R(core::array::from_fn(|r| vbslq_u32(t90[0], x28[r], t88[r])));
						}
						let t100 = bits(&t85);
						if t100.count_ones() <= 2 {
							let t101 = core::mem::transmute::<R<2>, [u32; 16]>(x25);
							let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
							let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t88);
							let mut t104 = t100;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j], x27, ((t103[8 + j] as u64) << 32 | t103[j] as u64) as i64);
							}
						} else {
							let t105 = splat(x27);
							ieada0311f9031904(l, lid0, t85, x25, x24, t105, t88);
						}
					}
					let t106: R<1> = R([vandq_u32(t69[0], live[0])]);
					let t107 = x27;
					x27 = x27.wrapping_add(1u32);
				}
				let t108: R<1> = R([vandq_u32(live[0], x22[0])]);
				{
					let t109 = splat((-1i32) as u32);
					i1795bd3a2d78c4bf(l, lid0, t108, x25, x16, t109);
				}
				let t110: R<1> = R([vandq_u32(live[0], x23[0])]);
				{
					let t111 = splat(1i32 as u32);
					i1795bd3a2d78c4bf(l, lid0, t110, x25, x24, t111);
				}
				if ((x14) != (4u32)) {
					return;
				}
				let t112 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t113 = ie9b6294900e29a40(l, lid0, live, arg1, x12, t112, 2u32, x13, x14, 0u64 as u64 as usize as *const u8);
				let t114 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t115 = splat(1u32);
				let t116: R<1> = R([vsubq_u32(x21[0], t115[0])]);
				let t117: R<1> = R([vshlq_u32(x15[0], vdupq_n_s32((28u32 & 31) as i32))]);
				let t118: R<1> = R([vaddq_u32(x24[0], t115[0])]);
				let t119: R<1> = R([vorrq_u32(t117[0], t118[0])]);
				let t120 = splat64(t114 as usize as u64);
				let t121 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				let t122 = t113.as_ptr();
				i1a9ca8b6f1771897(l, lid0, live, arg0, x11, t122, t120, x15, &mut x26, t116, t121, t119);
				let mut t123 = Z1;
				let t124: R<1> = R([vandq_u32(live[0], x23[0])]);
				let t125: R<1> = R([vbicq_u32(live[0], x23[0])]);
				{
					let t126 = splat(4u32);
					t123 = R([vbslq_u32(t124[0], t126[0], t123[0])]);
				}
				{
					let t127 = splat(3u32);
					t123 = R([vbslq_u32(t125[0], t127[0], t123[0])]);
				}
				let t128: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t129 = words1(t128);
				stj_u32(live, t123, |j| (x12 as *mut u8).add(t129[j] as usize * 1));
				let t130: R<1> = R([vandq_u32(live[0], x23[0])]);
				{
					let t131: R<2>;
					let t132 = bits(&t130);
					if t132.count_ones() <= 2 {
						let mut t133 = [0u32; 16];
						let mut t134 = t132;
						while t134 != 0 {
							let j = t134.trailing_zeros() as usize;
							t134 &= t134 - 1;
							let t135 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t136: u64 = t135 as usize as u64;
							t133[j] = t136 as u32;
							t133[8 + j] = (t136 >> 32) as u32;
						}
						t131 = core::mem::transmute::<[u32; 16], R<2>>(t133);
					} else {
						let t137 = i23fa898e87babca6(l, lid0, t130, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t131 = splat64(t137 as usize as u64);
					}
					let t138 = splat((x12.wrapping_add(360usize) as *const u32).read_unaligned());
					i48841945a05f40a5(l, lid0, t130, t131, t138, x15, x25, x24);
				}
			}
		}
	}
}


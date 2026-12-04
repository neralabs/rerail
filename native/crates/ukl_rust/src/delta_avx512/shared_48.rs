//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7768fbeb63abe7e(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z1; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = t1 + cat_w(t5, Z1);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = t7 + cat_w(t11, Z1);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 48);
		let t15 = iota(x10);
		let t16: R<1> = R([vcltq_u32(t15[0], t14[0])]);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t19[0], t16[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vmvnq_u32(t20[0])]);
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t24 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, t20);
			t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = R([vbslq_u32(t22[0], t32[0], t21[0])]);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		let mut t35 = Z1;
		let t36: R<1> = R([vmvnq_u32(t34[0])]);
		{
			let t37 = splat(1u32);
			t35 = R([vbslq_u32(t34[0], t37[0], t35[0])]);
		}
		{
			let t38 = Z1;
			t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
		}
		let t39 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
		let mut t42 = Z1;
		let t43: R<1> = R([vmvnq_u32(t41[0])]);
		{
			let t44 = splat(1u32);
			t42 = R([vbslq_u32(t41[0], t44[0], t42[0])]);
		}
		{
			let t45 = Z1;
			t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
		}
		let t46 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		if any(&t47) {
			x14 = R([vaddq_u32(x7[0], x12_0[0])]);
			x15 = R([vaddq_u32(x8[0], x13_0[0])]);
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<1>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
				let t59 = core::mem::transmute::<R<1>, [u32; 16]>(t53);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t55);
				let mut t61 = [0u32; 16];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t58[16 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t56 = i869658fcd4733343(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t65: R<1> = R([vaddq_u32(t56[0], t64[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = t49 + cat_w(t66, Z1);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t74: R<1> = R([vaddq_u32(t71[0], t73[0])]);
			let t75: R<1> = R([t74[0]]);
			let t76 = t69 + cat_w(t75, Z1);
			sta_u32(t76, t47, x16);
			let t77: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let mut t78 = Z1;
			let t79: R<1> = R([vandq_u32(t47[0], t77[0])]);
			let t80: R<1> = R([vbicq_u32(t47[0], t77[0])]);
			{
				let t81 = splat(1u32);
				t78 = R([vbslq_u32(t79[0], t81[0], t78[0])]);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = R([vbslq_u32(t80[0], t82[0], t78[0])]);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([t88[0]]);
			let t90 = t84 + cat_w(t89, Z1);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
			let t97: R<1> = R([t96[0]]);
			let t98 = t92 + cat_w(t97, Z1);
			sta_u32(t98, t47, x15);
			let t99: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t100 = ix_on(t47, t13);
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 48);
			let t102 = t101 + splat64(12u64);
			let t103 = lda_u32(t102, t47);
			let t104 = Z1;
			let t105: R<1> = R([vcneq_u32(t103[0], t104[0])]);
			let t106: R<1> = R([vandq_u32(t99[0], t105[0])]);
			let t107: R<1> = R([vandq_u32(t47[0], t106[0])]);
			if any(&t107) {
				let t108 = ix_on(t107, t0);
				let t109 = ld_u64(x1b as *const u8, t108, 64);
				let t110 = ix_on(t107, t0);
				let t111 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t110, 64);
				let t112: R<1> = R([vmulq_u32(t72[0], x15[0])]);
				let t113: R<1> = R([vaddq_u32(t111[0], t112[0])]);
				let t114: R<1> = R([t113[0]]);
				let t115 = t109 + cat_w(t114, Z1);
				sta_u32(t115, t107, x16);
			}
			let t116: R<1> = R([vbicq_u32(t47[0], t106[0])]);
			if any(&t116) {
				let t117: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
				let t118: R<1> = R([vandq_u32(t116[0], t117[0])]);
				if any(&t118) {
					x17 = 0u32;
					let t119: R<1>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 16];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)));
							t121[j] = t123;
						}
						t119 = core::mem::transmute::<[u32; 16], R<1>>(t121);
					} else {
						t119 = i54ce8d1602b191d5(l, lid0, t118, x0b, x0i);
					}
					x18 = t119;
					let mut t124 = t118;
					loop {
						let t125 = splat(x17);
						let t126: R<1> = R([vcltq_u32(t125[0], x18[0])]);
						t124 = R([vandq_u32(t124[0], t126[0])]);
						if !any(&t124) { break; }
						let t127: R<1>;
						let t128 = bits(&t124);
						if t128.count_ones() <= 2 {
							let mut t129 = [0u32; 16];
							let mut t130 = t128;
							while t130 != 0 {
								let j = t130.trailing_zeros() as usize;
								t130 &= t130 - 1;
								let t131 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x2);
								t129[j] = t131;
							}
							t127 = core::mem::transmute::<[u32; 16], R<1>>(t129);
						} else {
							let t132 = i5d1e6755a9f85b05(l, lid0, t124, x2);
							t127 = splat(t132);
						}
						let t133 = splat(x17);
						let t134 = iaae0f4af55811534(l, lid0, t124, x0b, x0i, x16, t133);
						i86775277cdb3258d(l, lid0, t124, x2, t127, x15, x17, t134);
						let t135: R<1> = R([vandq_u32(t124[0], live[0])]);
						let t136 = x17;
						x17 = x17.wrapping_add(1u32);
					}
				}
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x8 = R([vaddq_u32(x8[0], x13_4[0])]);
		x9 = x9.wrapping_add(x5);
	}
}

/// `sha_block`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if797aa93273647d8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<1>; 64] = [Z1; 64];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z1; 15];
	let mut live = splat(u32::MAX);
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
	((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1116352408u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(1899447441u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(3049323471u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3921009573u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(961987163u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(1508970993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2453635748u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2870763221u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(3624381080u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u32).write_unaligned(310598401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u32).write_unaligned(607225278u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(44) as *mut u32).write_unaligned(1426881987u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u32).write_unaligned(1925078388u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(52) as *mut u32).write_unaligned(2162078206u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u32).write_unaligned(2614888103u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(60) as *mut u32).write_unaligned(3248222580u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u32).write_unaligned(3835390401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(68) as *mut u32).write_unaligned(4022224774u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u32).write_unaligned(264347078u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(76) as *mut u32).write_unaligned(604807628u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(80) as *mut u32).write_unaligned(770255983u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(84) as *mut u32).write_unaligned(1249150122u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(88) as *mut u32).write_unaligned(1555081692u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92) as *mut u32).write_unaligned(1996064986u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(96) as *mut u32).write_unaligned(2554220882u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(100) as *mut u32).write_unaligned(2821834349u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(104) as *mut u32).write_unaligned(2952996808u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108) as *mut u32).write_unaligned(3210313671u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(112) as *mut u32).write_unaligned(3336571891u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(116) as *mut u32).write_unaligned(3584528711u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120) as *mut u32).write_unaligned(113926993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(124) as *mut u32).write_unaligned(338241895u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u32).write_unaligned(666307205u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u32).write_unaligned(773529912u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136) as *mut u32).write_unaligned(1294757372u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(140) as *mut u32).write_unaligned(1396182291u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u32).write_unaligned(1695183700u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u32).write_unaligned(1986661051u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(152) as *mut u32).write_unaligned(2177026350u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(156) as *mut u32).write_unaligned(2456956037u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(160) as *mut u32).write_unaligned(2730485921u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(164) as *mut u32).write_unaligned(2820302411u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(168) as *mut u32).write_unaligned(3259730800u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(172) as *mut u32).write_unaligned(3345764771u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(176) as *mut u32).write_unaligned(3516065817u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(180) as *mut u32).write_unaligned(3600352804u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(184) as *mut u32).write_unaligned(4094571909u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(188) as *mut u32).write_unaligned(275423344u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(192) as *mut u32).write_unaligned(430227734u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(196) as *mut u32).write_unaligned(506948616u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(200) as *mut u32).write_unaligned(659060556u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(204) as *mut u32).write_unaligned(883997877u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(208) as *mut u32).write_unaligned(958139571u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(212) as *mut u32).write_unaligned(1322822218u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(216) as *mut u32).write_unaligned(1537002063u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(220) as *mut u32).write_unaligned(1747873779u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(224) as *mut u32).write_unaligned(1955562222u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(228) as *mut u32).write_unaligned(2024104815u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(232) as *mut u32).write_unaligned(2227730452u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(236) as *mut u32).write_unaligned(2361852424u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(240) as *mut u32).write_unaligned(2428436474u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(244) as *mut u32).write_unaligned(2756734187u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(248) as *mut u32).write_unaligned(3204031479u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(252) as *mut u32).write_unaligned(3329325298u32);
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		x8 = 0u32;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			if ((x10) < (x3)) {
				x11 = (x1.wrapping_add((x2.wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32;
			} else {
				if ((x10) == (x3)) {
					x11 = 128u32;
				} else {
					x11 = 0u32;
				}
			}
			x8 = x8.wrapping_shl(8u32 as u32) | x11;
			let t0 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t1 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(x8);
		x6[t1] = t2;
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x12 = x3.wrapping_add(9u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	if (((x4).wrapping_add(1u32)) == (x12)) {
		let t4 = 14u64.wrapping_mul(4u64) as usize / 4;
		let t5 = splat(x3.wrapping_shr(29u32 as u32));
		x6[t4] = t5;
		let t6 = 15u64.wrapping_mul(4u64) as usize / 4;
		let t7 = splat(x3.wrapping_shl(3u32 as u32));
		x6[t6] = t7;
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t8 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t8], 7u32);
		let t10 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t11 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t10], 18u32);
		let t12: R<1> = R([veorq_u32(t9[0], t11[0])]);
		let t13 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t14: R<1> = R([vshlq_u32(x6[t13][0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
		x14 = R([veorq_u32(t12[0], t14[0])]);
		let t15 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t15], 17u32);
		let t17 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t18 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t17], 19u32);
		let t19: R<1> = R([veorq_u32(t16[0], t18[0])]);
		let t20 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t21: R<1> = R([vshlq_u32(x6[t20][0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
		x15 = R([veorq_u32(t19[0], t21[0])]);
		let t22 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t23: R<1> = R([vaddq_u32(x6[t22][0], x14[0])]);
		let t24 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t25: R<1> = R([vaddq_u32(t23[0], x6[t24][0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], x15[0])]);
		let t27 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t27] = t26;
		let t28 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	x16 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x21 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x22 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x23 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t29 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 6u32);
		let t30 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 11u32);
		let t31: R<1> = R([veorq_u32(t29[0], t30[0])]);
		let t32 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 25u32);
		x25 = R([veorq_u32(t31[0], t32[0])]);
		let t33: R<1> = R([vandq_u32(x20[0], x21[0])]);
		let t34: R<1> = R([vmvnq_u32(x20[0])]);
		let t35: R<1> = R([vandq_u32(t34[0], x22[0])]);
		x26 = R([veorq_u32(t33[0], t35[0])]);
		let t36: R<1> = R([vaddq_u32(x23[0], x25[0])]);
		let t37: R<1> = R([vaddq_u32(t36[0], x26[0])]);
		let t38 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t39: R<1> = R([vaddq_u32(t37[0], t38[0])]);
		let t40 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = R([vaddq_u32(t39[0], x6[t40][0])]);
		let t41 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 2u32);
		let t42 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 13u32);
		let t43: R<1> = R([veorq_u32(t41[0], t42[0])]);
		let t44 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 22u32);
		x28 = R([veorq_u32(t43[0], t44[0])]);
		let t45: R<1> = R([vandq_u32(x16[0], x17[0])]);
		let t46: R<1> = R([vandq_u32(x16[0], x18[0])]);
		let t47: R<1> = R([veorq_u32(t45[0], t46[0])]);
		let t48: R<1> = R([vandq_u32(x17[0], x18[0])]);
		x29 = R([veorq_u32(t47[0], t48[0])]);
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = R([vaddq_u32(x19[0], x27[0])]);
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t49: R<1> = R([vaddq_u32(x27[0], x28[0])]);
		x16 = R([vaddq_u32(t49[0], x29[0])]);
		let t50 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t51 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t52: R<1> = R([vaddq_u32(t51[0], x16[0])]);
	(x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t52[0]));
	let t53 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t54: R<1> = R([vaddq_u32(t53[0], x17[0])]);
	(x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t54[0]));
	let t55 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t56: R<1> = R([vaddq_u32(t55[0], x18[0])]);
	(x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t56[0]));
	let t57 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t58: R<1> = R([vaddq_u32(t57[0], x19[0])]);
	(x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t58[0]));
	let t59 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t60: R<1> = R([vaddq_u32(t59[0], x20[0])]);
	(x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t60[0]));
	let t61 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t62: R<1> = R([vaddq_u32(t61[0], x21[0])]);
	(x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t62[0]));
	let t63 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t64: R<1> = R([vaddq_u32(t63[0], x22[0])]);
	(x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t64[0]));
	let t65 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t66: R<1> = R([vaddq_u32(t65[0], x23[0])]);
	(x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t66[0]));
}

/// `wave_head_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7c87d6f09d6e60c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ia4360e3f4d00b0d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia4360e3f4d00b0d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `killed_above`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if804f3aef80d692f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = i8311b69d8a8d79a0(l, lid0, live, x0, x1, x3);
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
			let t7 = i290fa16bad31cb97(l, lid0, t4, x0.wrapping_add((x4 as u64).wrapping_mul(80u64) as usize), x0, x1, x2, x3);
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

/// `bi_kept`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if813f80f60be7217(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i86a88a7025391838(l, lid0, live, t0, t1, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = i86a88a7025391838(l, lid0, t3, t5, t6, x2);
		t4 = R([vbslq_u32(t3[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `rr_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if81dc6c6a4f55747(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i85fc557365553277(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x2);
	let t0 = i85fc557365553277(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1: R<1> = R([vcltq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], x3[0], t2[0])]);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `wv_key_lowest`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if834dae49058b61d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut x15 = [[0u8; 200]; 16];
	let mut x11: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x12, mut x13, mut x16, mut x17, mut x18, mut x20, mut x21] = [Z1; 10];
	let [mut x9, mut x10, mut x14] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x5[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = Z1;
		x6 = t3;
		x7 = t3;
		x8 = t3;
		let t4 = splat64(0i64 as u64);
		x9 = t4;
		x10 = t4;
		x11 = 0u32;
		let mut t5 = live;
		loop {
			let t6 = iota(x0i);
			let t7 = ix_on(t5, t6);
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 112);
			let t9: R<1>;
			let t10 = bits(&t5);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
				let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t13 = [0u32; 16];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
					t13[j] = t15;
				}
				t9 = core::mem::transmute::<[u32; 16], R<1>>(t13);
			} else {
				t9 = i6b371e870e33c626(l, lid0, t5, t8, x1);
			}
			let t16 = splat(x11);
			let t17: R<1> = R([vcltq_u32(t16[0], t9[0])]);
			let t18 = splat(2u32);
			let t19: R<1> = R([vcltq_u32(x6[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
			t5 = R([vandq_u32(t5[0], t20[0])]);
			if !any(&t5) { break; }
			let mut t21 = Z1;
			let t22 = ix_on(t5, t6);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 112);
			let t24: R<1>;
			let t25 = bits(&t5);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ie84852a50376faf2(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j], x11);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				let t31 = splat(x11);
				t24 = i7c5854f00846a4b7(l, lid0, t5, t23, x2, t31);
			}
			x12 = t24;
			let t32 = ix_on(t5, t6);
			let t33 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t32, 112);
			let t34: R<1>;
			let t35 = bits(&t5);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t37 = [0u32; 16];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], x11);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat(x11);
				t34 = i76407ef7fb0397e1(l, lid0, t5, x1, t40);
			}
			let t41: R<1> = R([t34[0]]);
			let t42 = t33 + cat_w(t41, Z1);
			x13 = lda_u32(t42, t5);
			let t43: R<1> = R([vceqq_u32(x12[0], t0[0])]);
			let t44 = splat(1u32);
			let t45: R<1> = R([vcneq_u32(x13[0], t44[0])]);
			let t46 = splat(4u32);
			let t47: R<1> = R([vcneq_u32(x13[0], t46[0])]);
			let t48: R<1> = R([vandq_u32(t45[0], t47[0])]);
			let t49 = splat(5u32);
			let t50: R<1> = R([vcneq_u32(x13[0], t49[0])]);
			let t51: R<1> = R([vandq_u32(t48[0], t50[0])]);
			let t52: R<1> = R([vorrq_u32(t43[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t5[0], t52[0])]);
			if any(&t53) {
				t21 = R([vorrq_u32(t21[0], t53[0])]);
			}
			let t54: R<1> = R([vbicq_u32(vandq_u32(t5[0], live[0]), t21[0])]);
			if any(&t54) {
				let t55: R<1> = R([vceqq_u32(x13[0], t44[0])]);
				let mut t56 = Z2;
				let t57: R<1> = R([vandq_u32(t54[0], t55[0])]);
				let t58: R<1> = R([vbicq_u32(t54[0], t55[0])]);
				if any(&t57) {
					let t59 = ix_on(t57, t6);
					let t60 = ld_u64(x0b as *const u8, t59, 112);
					let t61 = ix_on(t57, t6);
					let t62 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t61, 112);
					let t63 = splat(x11);
					let t64 = i4d161fe0eda8cb85(l, lid0, t57, t60, t62, x2, x3, x4, t63);
					t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t64[r], t56[r])));
				}
				if any(&t58) {
					let t65 = ix_on(t58, t6);
					let t66 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t65, 112);
					let t67: R<1>;
					let t68 = bits(&t58);
					if t68.count_ones() <= 2 {
						let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t70 = [0u32; 16];
						let mut t71 = t68;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t69[j], x11);
							t70[j] = t72;
						}
						t67 = core::mem::transmute::<[u32; 16], R<1>>(t70);
					} else {
						let t73 = splat(x11);
						t67 = i76407ef7fb0397e1(l, lid0, t58, x1, t73);
					}
					let t74: R<2>;
					let t75 = bits(&t58);
					if t75.count_ones() <= 2 {
						let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
						let t77 = core::mem::transmute::<R<1>, [u32; 16]>(t67);
						let mut t78 = [0u32; 32];
						let mut t79 = t75;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
							let t81: u64 = t80 as u64;
							t78[j] = t81 as u32;
							t78[16 + j] = (t81 >> 32) as u32;
						}
						t74 = core::mem::transmute::<[u32; 32], R<2>>(t78);
					} else {
						t74 = i6b87902b078cd66c(l, lid0, t58, t66, t67);
					}
					t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t74[r], t56[r])));
				}
				x14 = t56;
				let t82: R<1> = R([vceqq_u32(x6[0], t3[0])]);
				let t83: R<1> = R([vandq_u32(t54[0], t82[0])]);
				{
					x7 = R([vbslq_u32(t83[0], x12[0], x7[0])]);
					x9 = R(core::array::from_fn(|r| vbslq_u32(t83[0], x14[r], x9[r])));
				}
				let t84: R<1> = R([vbicq_u32(t54[0], t82[0])]);
				{
					x8 = R([vbslq_u32(t84[0], x12[0], x8[0])]);
					x10 = R(core::array::from_fn(|r| vbslq_u32(t84[0], x14[r], x10[r])));
				}
				let t85 = x6;
				x6 = R([vsubq_u32(x6[0], t54[0])]);
			}
			let t86: R<1> = R([vandq_u32(t5[0], live[0])]);
			let t87 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t88 = iota(x0i);
		let t89 = ix_on(live, t88);
		let t90 = ld_u64(x0b as *const u8, t89, 112);
		let t91 = i0533ed96cd310afb(l, lid0, live, t90, x5);
		let t92 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t92[j] != 0 { core::ptr::copy(((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		let t93 = iota(0u32);
		let t94 = words1(t93);
		stj_u32(live, x6, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t94[j] as usize * 200));
		let t95: R<1> = R([x8[0]]);
		let t96 = shl64(cat_w(t95, Z1), 4u64 as u32);
		let t97: R<1> = R([x7[0]]);
		let t98 = cat_w(t97, Z1) | t96;
		let t99 = words1(t93);
		stj_u64(live, t98, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t99[j] as usize * 200));
		let t100 = words1(t93);
		stj_u64(live, x9, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t100[j] as usize * 200));
		let t101 = words1(t93);
		stj_u64(live, x10, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t101[j] as usize * 200));
		x16 = t0;
		x17 = i7ecf56055cb2881c(l, lid0, live, x15.as_mut_ptr() as *const u8, 0u32);
		let mut t102 = live;
		loop {
			let t103: R<1> = R([vcneq_u32(x17[0], t0[0])]);
			t102 = R([vandq_u32(t102[0], t103[0])]);
			if !any(&t102) { break; }
			let mut t104 = Z1;
			let t105: R<1> = R([vcgeq_u32(x17[0], x16[0])]);
			let t106: R<1> = R([vandq_u32(t102[0], t105[0])]);
			if any(&t106) {
				t104 = R([vorrq_u32(t104[0], t106[0])]);
			}
			let t107: R<1> = R([vbicq_u32(vandq_u32(t102[0], live[0]), t104[0])]);
			if any(&t107) {
				x18 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x19 = 0u32;
				let mut t108 = t107;
				loop {
					let t109 = ix_on(t108, t88);
					let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 112);
					let t111: R<1>;
					let t112 = bits(&t108);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<2>, [u32; 32]>(t110);
						let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t115 = [0u32; 16];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t113[16 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 16], R<1>>(t115);
					} else {
						t111 = i6b371e870e33c626(l, lid0, t108, t110, x1);
					}
					let t118 = splat(x19);
					let t119: R<1> = R([vcltq_u32(t118[0], t111[0])]);
					let t120: R<1> = R([vandq_u32(t119[0], x18[0])]);
					t108 = R([vandq_u32(t108[0], t120[0])]);
					if !any(&t108) { break; }
					let t121: R<1>;
					let t122 = bits(&t108);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t124 = [0u32; 16];
						let mut t125 = t122;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t123[j], x19);
							t124[j] = t126;
						}
						t121 = core::mem::transmute::<[u32; 16], R<1>>(t124);
					} else {
						let t127 = splat(x19);
						t121 = i76407ef7fb0397e1(l, lid0, t108, x1, t127);
					}
					x20 = t121;
					let t128 = ix_on(t108, t88);
					let t129 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t128, 112);
					let t130: R<1> = R([x20[0]]);
					let t131 = t129 + cat_w(t130, Z1);
					x21 = lda_u32(t131, t108);
					let t132 = splat(3u32);
					let t133: R<1> = R([vceqq_u32(x21[0], t132[0])]);
					let t134: R<1> = R([vandq_u32(t108[0], t133[0])]);
					if any(&t134) {
						let t135 = ix_on(t134, t88);
						let t136 = ld_u64(x0b as *const u8, t135, 112);
						let t137 = ix_on(t134, t88);
						let t138 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t137, 112);
						let t139 = splat(x19);
						let t140 = i4d161fe0eda8cb85(l, lid0, t134, t136, t138, x2, x5, x17, t139);
						let t141 = ix_on(t134, t88);
						let t142 = ld_u64(x0b as *const u8, t141, 112);
						let t143 = ix_on(t134, t88);
						let t144 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t143, 112);
						let t145 = ix_on(t134, t88);
						let t146 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t145, 112);
						let t147 = splat(4u32);
						let t148: R<1> = R([vaddq_u32(x20[0], t147[0])]);
						let t149: R<1> = R([t148[0]]);
						let t150 = t146 + cat_w(t149, Z1);
						let t151 = lda_u32(t150, t134);
						let t152: R<1> = R([vshlq_u32(t151[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
						let t153 = splat(255u32);
						let t154: R<1> = R([vandq_u32(t152[0], t153[0])]);
						let t155 = i4d161fe0eda8cb85(l, lid0, t134, t142, t144, x2, x5, x17, t154);
						let t156 = eq64(t140, t155);
						x18 = R([vbslq_u32(t134[0], t156[0], x18[0])]);
					}
					let t157: R<1> = R([vbicq_u32(t108[0], t133[0])]);
					if any(&t157) {
						let t158 = splat(4u32);
						let t159: R<1> = R([vceqq_u32(x21[0], t158[0])]);
						let t160 = splat(5u32);
						let t161: R<1> = R([vceqq_u32(x21[0], t160[0])]);
						let t162: R<1> = R([vorrq_u32(t159[0], t161[0])]);
						let t163: R<1> = R([vandq_u32(t157[0], t162[0])]);
						if any(&t163) {
							let t164 = ix_on(t163, t88);
							let t165 = ld_u64(x0b as *const u8, t164, 112);
							let t166 = ix_on(t163, t88);
							let t167 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t166, 112);
							let t168 = splat(x19);
							let t169 = i4d161fe0eda8cb85(l, lid0, t163, t165, t167, x2, x5, x17, t168);
							let t170 = ix_on(t163, t88);
							let t171 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t170, 112);
							let t172: R<2>;
							let t173 = bits(&t163);
							if t173.count_ones() <= 2 {
								let t174 = core::mem::transmute::<R<2>, [u32; 32]>(t171);
								let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t176 = [0u32; 32];
								let mut t177 = t173;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t174[16 + j] as u64) << 32 | t174[j] as u64) as usize as *const u8, t175[j]);
									let t179: u64 = t178 as u64;
									t176[j] = t179 as u32;
									t176[16 + j] = (t179 >> 32) as u32;
								}
								t172 = core::mem::transmute::<[u32; 32], R<2>>(t176);
							} else {
								t172 = i6b87902b078cd66c(l, lid0, t163, t171, x20);
							}
							let t180 = eq64(t169, t172);
							x18 = R([vbslq_u32(t163[0], t180[0], x18[0])]);
						}
						let t181: R<1> = R([vbicq_u32(t157[0], t162[0])]);
						if any(&t181) {
							let t182 = splat(1u32);
							let t183: R<1> = R([vceqq_u32(x21[0], t182[0])]);
							let t184: R<1> = R([vandq_u32(t181[0], t183[0])]);
							if any(&t184) {
								let t185 = ix_on(t184, t88);
								let t186 = ld_u64(x0b as *const u8, t185, 112);
								let t187 = ix_on(t184, t88);
								let t188 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t187, 112);
								let t189 = splat(x19);
								let t190 = i4d161fe0eda8cb85(l, lid0, t184, t186, t188, x2, x5, x17, t189);
								let t191 = ix_on(t184, t88);
								let t192 = ld_u64(x0b as *const u8, t191, 112);
								let t193 = ix_on(t184, t88);
								let t194 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t193, 112);
								let t195 = splat(x19);
								let t196 = i4d161fe0eda8cb85(l, lid0, t184, t192, t194, x2, x3, x4, t195);
								let t197 = eq64(t190, t196);
								x18 = R([vbslq_u32(t184[0], t197[0], x18[0])]);
							}
						}
					}
					let t198: R<1> = R([vandq_u32(t108[0], live[0])]);
					let t199 = x19;
					x19 = x19.wrapping_add(1u32);
				}
				let t200: R<1> = R([vandq_u32(t107[0], x18[0])]);
				{
					x16 = R([vbslq_u32(t200[0], x17[0], x16[0])]);
				}
			}
			let t201: R<1> = R([vandq_u32(t102[0], live[0])]);
			let t202 = i7ecf56055cb2881c(l, lid0, t201, x15.as_mut_ptr() as *const u8, 0u32);
			x17 = R([vbslq_u32(t201[0], t202[0], x17[0])]);
		}
		res = R([vbslq_u32(live[0], x16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_label_slot`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83b8e17a12650f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i39a4a961c3a90a2e(l, lid0, live, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

/// `enc_for_reads`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8aece492cbed11c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: u32 = 0;
	let mut x4_20: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i99ba57168d0dc66d(l, lid0, live, x0, 32u32);
	x3 = i0ad452a6699a07a1(l, lid0, live, t0.as_ptr());
	let mut t1: bool = x3 >= 2u64;
	if t1 {
		t1 = (x1 as u64) <= x3;
	}
	if t1 {
		let t2 = if0995d2b912835fc(l, lid0, live, t0.as_ptr(), x1);
		x4_0 = (t2.as_ptr() as *const u32).read_unaligned();
		x4_4 = (t2.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
		x4_8 = (t2.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x4_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
		x4_16 = (t2.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x4_20 = (t2.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
		x4_24 = (t2.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
		x4_28 = (t2.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
		x4_32 = (t2.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t2.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		x4_44 = (t2.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t2.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t2.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		x4_56 = (t2.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
		x4_60 = (t2.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		if ((x4_0) == (5u32)) {
			let mut t3 = [0u8; 64];
			(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x4_16);
			(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20);
			(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
			return res;
		}
	}
	let t4 = i6a3b36628f030456(l, lid0, live, t0.as_ptr());
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `k0_pass_docs_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8d2ab14d28898ca(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x22, mut x24] = [Z1; 2];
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	let t15 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
	let t16 = i13d2d51d43a9d28e(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z1;
	let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[0])]);
	if any(&t20) {
		let t21: R<2>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 32];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[16 + j] = (t26 >> 32) as u32;
		}
		t21 = core::mem::transmute::<[u32; 32], R<2>>(t23);
		let t27 = i53284a6378676c6b(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t28: R<1>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 16];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			let t33 = splat(3u32);
			let t34: R<1> = R([vsubq_u32(t28[0], t33[0])]);
			let t35 = splat(x20);
			let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
			let t37 = ie607bbebe758a2a0(l, lid0, t20, x17, t36);
			let t38: R<2>;
			let t39 = bits(&t20);
			let mut t40 = [0u32; 32];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t43 = i1378fcde29c86fc6(l, lid0, splat(u32::MAX), t42);
				t40[j] = vgetq_lane_u32::<0>(t43[0]);
				t40[16 + j] = vgetq_lane_u32::<0>(t43[1]);
			}
			t38 = core::mem::transmute::<[u32; 32], R<2>>(t40);
			let t44: R<1>;
			let t45 = bits(&t20);
			let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t38);
			let mut t47 = [0u32; 16];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t50: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = ia9179030867096ce(l, lid0, splat(u32::MAX), t49, t50, (t46[16 + j] as u64) << 32 | t46[j] as u64);
				t47[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
			x22 = t44;
			let t52 = splat(4294967295u32);
			let t53: R<1> = R([vceqq_u32(x22[0], t52[0])]);
			let mut t54 = Z1;
			let t55: R<1> = R([vandq_u32(t20[0], t53[0])]);
			let t56: R<1> = R([vbicq_u32(t20[0], t53[0])]);
			{
				t54 = R([vbslq_u32(t55[0], t18[0], t54[0])]);
			}
			{
				t54 = R([vbslq_u32(t56[0], x22[0], t54[0])]);
			}
			let t57 = bits(&t20);
			if t57 != 0 {
			    let j = 31 - t57.leading_zeros() as usize;
			    (x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t54)[j]);
			}
			let t58 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t59 = i0f3d26cd9a417fea(l, lid0, arg0, x16, x17, x13);
	x24 = t18;
	x25 = i8c2e34f872a36041(l, lid0, arg0, x16, x13);
	x26 = x9;
	loop {
		let t60 = iota(x26);
		let t61 = splat(x25);
		let t62: R<1> = R([vcltq_u32(t60[0], t61[0])]);
		if !all(&t62) { break; }
		let t63 = ibd20a9c91bc8d3b1(l, lid0, splat(u32::MAX), t59.as_ptr(), x26);
		let mut t64 = Z1;
		let t65: R<1> = R([vmvnq_u32(t63[0])]);
		{
			let t66 = splat(1u32);
			t64 = R([vbslq_u32(t63[0], t66[0], t64[0])]);
		}
		{
			t64 = R([vbslq_u32(t65[0], t18[0], t64[0])]);
		}
		x24 = R([vaddq_u32(x24[0], t64[0])]);
		x26 = x26.wrapping_add(x10);
	}
	let mut t67 = live;
	loop {
		let t68 = iota(x26);
		let t69 = splat(x25);
		let t70: R<1> = R([vcltq_u32(t68[0], t69[0])]);
		t67 = R([vandq_u32(t67[0], t70[0])]);
		if !any(&t67) { break; }
		let t71: R<1>;
		let t72 = bits(&t67);
		if t72.count_ones() <= 2 {
			let mut t73 = [0u32; 16];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = icd4bbc9bd30db161(l, lid0, t59.as_ptr(), x26.wrapping_add(j as u32));
				t73[j] = vgetq_lane_u32::<0>(t75[0]);
			}
			t71 = core::mem::transmute::<[u32; 16], R<1>>(t73);
		} else {
			t71 = ibd20a9c91bc8d3b1(l, lid0, t67, t59.as_ptr(), x26);
		}
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t67[0], t71[0])]);
		let t78: R<1> = R([vbicq_u32(t67[0], t71[0])]);
		{
			let t79 = splat(1u32);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], t18[0], t76[0])]);
		}
		let t80: R<1> = R([vaddq_u32(x24[0], t76[0])]);
		x24 = R([vbslq_u32(t67[0], t80[0], x24[0])]);
		let t81: R<1> = R([vandq_u32(t67[0], live[0])]);
		x26 = x26.wrapping_add(x10);
	}
	let t82 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t82);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t83: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
		{
			let t85 = bits(&t84);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x24)[j]);
			}
		}
	}
}

/// `clif_rows_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8d8ed746820873a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x7 = lda_u32(t4, live);
	x8 = i4d811ae6bb673851(l, lid0, live, x0, x4, x6);
	let t5: R<2>;
	let t6 = bits(&live);
	let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
	let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
	let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
	let mut t11 = [0u32; 32];
	let mut t12 = t6;
	while t12 != 0 {
		let j = t12.trailing_zeros() as usize;
		t12 &= t12 - 1;
		let t13 = i6e2977ae89456c5b(l, lid0, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], t9[j], t10[j]);
		t11[j] = vgetq_lane_u32::<0>(t13[0]);
		t11[16 + j] = vgetq_lane_u32::<0>(t13[1]);
	}
	t5 = core::mem::transmute::<[u32; 32], R<2>>(t11);
	x9 = t5;
	res = x9;
	return res;
}

/// `fx_hi`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8f43676eb316925(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3e0b48153e3edc2e(l, lid0, live, x0, x1);
	let t1 = i7f5df7cfa7757c6e(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		t2 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t2 = 0u32;
	}
	res = t0.wrapping_sub(t2);
	return res;
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if908ddf35c0bbf53(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 112);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 112);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i019732591ee018c1(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i79be5bd5b616780b(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t37 = [0u32; 16];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 112);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t69 = [0u32; 16];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[16 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 16], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = i1257caa29e4ee5ec(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t86);
						let mut t91 = [0u32; 16];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[16 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t102 = [0u32; 16];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[16 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 16], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t110 = [0u32; 16];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 16], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t118 = [0u32; 16];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 16], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `po_qmul`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if91d4f97435c2076(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ge64(splat64(4294967295u64), x0);
	let t1 = ge64(splat64(4294967295u64), x1);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = x0 * x1;
		let t5 = shr64(t4, 16u64 as u32);
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t6 = ge64(x0, x1);
		let mut t7 = Z2;
		let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
		let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
		{
			t7 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x0[r], t7[r])));
		}
		{
			t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], x1[r], t7[r])));
		}
		x2 = t7;
		let t10 = ge64(x0, x1);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], x1[r], t11[r])));
		}
		{
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], x0[r], t11[r])));
		}
		x3 = t11;
		let t14 = shr64(x2, 16u64 as u32);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i8ec19df3097561e0(l, lid0, splat(u32::MAX), (t17[16 + j] as u64) << 32 | t17[j] as u64, (t18[16 + j] as u64) << 32 | t18[j] as u64);
				let t22: u64 = t21;
				t19[j] = t22 as u32;
				t19[16 + j] = (t22 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			t15 = ie6fdfa013775a7e5(l, lid0, live, t14, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_field_bits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if92f26b78b5905cb(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = (x3 as u64).wrapping_mul(64u64);
	let mut t0: bool = x0 >= x4.wrapping_add(64u64);
	if !t0 {
		t0 = x0.wrapping_add(x1 as u64) <= x4;
	}
	if t0 {
		res = 0u64;
		return res;
	}
	let t1: u64;
	if ((x0) >= (x4)) {
		t1 = x2.wrapping_shl(((x0.wrapping_sub(x4) as u32) as u64) as u32);
	} else {
		t1 = x2.wrapping_shr(((x4.wrapping_sub(x0) as u32) as u64) as u32);
	}
	res = t1;
	return res;
}

/// `wave_head_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if97b19c99a907041(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if984483fd4c3f8d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9959241832f8d67(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	res = i83c2795d7adc6a05(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	return res;
}

/// `refused`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cb0dc09e4ef856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `enc_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cd2c00bcb1c604(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: bool) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3;
	if t0 {
		t0 = a0 == 0u32;
	}
	let t1: i64;
	if t0 {
		t1 = ia5b25321855c4f39(l, lid0, live, x0, a1.wrapping_add(x2), 0u32);
	} else {
		t1 = 0i64;
	}
	res = t1;
	return res;
}

/// `wv_map_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9e2f0922915ff5b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = (a0.wrapping_add(360usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = Z1;
		return res;
	}
	x7 = x6.wrapping_sub(1u32);
	let t0 = i1834a27b3dbcfa12(l, lid0, live, x3, x4b, x4i, x5);
	let t1 = splat(x7);
	x8 = R([vandq_u32(t0[0], t1[0])]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x9 <= x7 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x8[0])]);
		let t6 = splat(328u32);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x10 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x10[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			res = R([vbslq_u32(t11[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t12: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t12) {
			let t13: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t14 = splat(7u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vceqq_u32(t15[0], x3[0])]);
			let t17: R<1> = R([vandq_u32(t12[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = i766c49618536c759(l, lid0, t17, x0, x1, x2, x3, x10, x4b, x4i, x5);
				t18 = R([vbslq_u32(t17[0], t19[0], t18[0])]);
			}
			let t20: R<1> = R([vandq_u32(t12[0], t18[0])]);
			{
				res = R([vbslq_u32(t20[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			let t21: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t21) {
				let t22 = splat(1u32);
				let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
				let t24 = splat(x7);
				x8 = R([vandq_u32(t23[0], t24[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t26 = x9;
		x9 = x9.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t27 = Z1;
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `change_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa758b5c08dc570e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `px_hash_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa8853ba4c459586(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = 2654435769u32 ^ (x2 | x3.wrapping_shl(8u32 as u32));
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		if (((((x3).wrapping_shr((x5) as u32)) & (1u32))) != (0u32)) {
			let t0 = i4f183bad7316eb74(l, lid0, live, x0, x1, x5);
			x4 = i2051413a3e6cf3cc(l, lid0, live, x4, t0);
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4 ^ x4.wrapping_shr(15u32 as u32);
	return res;
}

/// `po_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa9317c0c0c21648(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: u32, x4: &mut R<2>) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t1, 56);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 56);
	x5 = i1f6f9faa6080ea1b(l, lid0, live, x0, t2, t4, x2);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t5, 56);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t7, 56);
	let t9 = i7d19448374910ed6(l, lid0, live, x0, x5);
	let t10 = i4482cd6f36c0d1a2(l, lid0, live, x0, x5);
	let t11 = splat(x3);
	x6 = i1ac46c522e7e2786(l, lid0, live, x0, t6, t8, t9, t10, t11);
	let t12 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
	let t13 = splat(4294967295u32);
	let t14: R<1> = R([vceqq_u32(x6[0], t13[0])]);
	let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
	{
		let t16 = Z1;
		res = R([vbslq_u32(t15[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t15[0])]);
	}
	if any(&live) {
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t17, 56);
		let t19 = cat_w(lo(x6), Z1);
		let t20 = i8fd512b52c413f74(l, lid0, live, x0, t18, t19, &mut (*x4));
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `i128_line`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifab0b3874f00805b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> [[u8; 16]; 16] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let t0: R<1> = R([x0[0]]);
	x2 = cat_w(t0, Z1) * x1;
	let t1 = cat_w(lo(x0), Z1);
	let t2 = i3944897c5860e7e7(l, lid0, live, t1, x1);
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = cat_w(lo(x0), Z1);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	{
		let t8 = splat64(0u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t4[r])));
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 16];
	let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
	let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x4_8);
	for j in 0..16 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[16 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[16 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifabaa51b158064ca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = ibe52f8ac600b8d44(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t13 = splat(255u32);
				let t14: R<1> = R([vandq_u32(t12[0], t13[0])]);
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = R([vcneq_u32(t15[0], t14[0])]);
			}
			let t16: R<1> = R([vandq_u32(t11[0], t8[0])]);
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t18: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x8[0], t21[0])]);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		return res;
	}
	res
}

/// `k0_places`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaeaa7447b81b56f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 400u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `sk_sat_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb0ed58d024ed8fa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + x1;
	let t1 = lt64(t0, x0);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(18446744073709551615u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6 = x0 + x1;
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `wave_head_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb15dd867687972e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x16 = Z1;
	let mut x18 = Z2;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x16 = id715e510f5acaaa3(l, lid0, live, x13, x14, x11, t0, (arg2 as *const u32).read_unaligned(), x15);
		let t11 = ic1ed42fd1b467e8a(l, lid0, live, x16);
		let mut t12 = Z1;
		let t13: R<1> = R([vandq_u32(live[0], t11[0])]);
		let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
		{
			let t15 = splat(1610612737u32);
			t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
		}
		{
			let t16 = Z1;
			t12 = R([vbslq_u32(t14[0], t16[0], t12[0])]);
		}
		let t17 = splat64(x11 as usize as u64);
		let t18 = splat(3u32);
		let t19 = i5eb6b67aede8ef98(l, lid0, live, t17, t0, t18);
		let t20 = words1(t19);
		stj_u32(live, t12, |j| (x11 as *mut u8).add(t20[j] as usize * 1));
		let t21 = splat(4294967294u32);
		let t22: R<1> = R([vceqq_u32(x16[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24: R<2>;
			let t25 = bits(&t23);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 32];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t29: u64 = t28 as usize as u64;
					t26[j] = t29 as u32;
					t26[16 + j] = (t29 >> 32) as u32;
				}
				t24 = core::mem::transmute::<[u32; 32], R<2>>(t26);
			} else {
				let t30 = i23fa898e87babca6(l, lid0, t23, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t24 = splat64(t30 as usize as u64);
			}
			let t31 = id372fcee3b6545ed(l, lid0, t23, arg1, x12, t24, 5u32, x15, 2u32);
			let t32: R<1>;
			let t33 = bits(&t23);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 16];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x11, x10.wrapping_add(j as u32), 1u32);
					t34[j] = t36;
				}
				t32 = core::mem::transmute::<[u32; 16], R<1>>(t34);
			} else {
				let t37 = splat64(x11 as usize as u64);
				let t38 = splat(1u32);
				t32 = i5eb6b67aede8ef98(l, lid0, t23, t37, t0, t38);
			}
			let t39 = ix_on(t23, t32);
			let t40 = ld_u32(x11 as *const u8, t39, 1);
			let t41 = splat(8u32);
			let t42: R<1> = R([vmulq_u32(t41[0], t40[0])]);
			let t43 = splat(2u32);
			let t44: R<1> = R([vaddq_u32(t42[0], t43[0])]);
			let t45 = splat(4u32);
			let t46: R<1> = R([vmulq_u32(t45[0], t44[0])]);
			let t47: R<1> = R([t46[0]]);
			let t48 = splat64(x12.wrapping_add(480usize) as usize as u64) + cat_w(t47, Z1);
			x18 = cat_w(lo(t48), hi(t48));
			let t49 = addrs_w(x18, t23);
			let t50 = i7479724d908ab962(l, lid0, t23, arg0, x13, x14, t31.as_ptr() as *const u8, 0u32, x11, x10);
			let t51: R<1> = R([t50[0]]);
			let t52 = splat(4294967295u32);
			let t53: R<1> = R([vsubq_u32(t52[0], t51[0])]);
			let t54 = if5155aa0a9a14fc5(l, lid0, t23, x18, t53);
		}
		let t55: R<1> = R([vbicq_u32(live[0], t22[0])]);
		{
			let t56 = splat(4294967293u32);
			let t57: R<1> = R([vceqq_u32(x16[0], t56[0])]);
			let t58: R<1> = R([vandq_u32(t55[0], t57[0])]);
			{
				i8dc886d8eb193ee0(l, lid0, t58, x12, arg5, 1u32);
			}
			let t59: R<1> = R([vbicq_u32(t55[0], t57[0])]);
			{
				let t60 = splat(4294967292u32);
				let t61: R<1> = R([vceqq_u32(x16[0], t60[0])]);
				let t62: R<1> = R([vandq_u32(t59[0], t61[0])]);
				{
					i8dc886d8eb193ee0(l, lid0, t62, x12, arg5, 4u32);
				}
			}
		}
	}
}

/// `merge_encsum_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb468cdfce03973a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = id47e4bae4f3c2c62(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i5990b05322540f53(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb4ece01d054d77f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i7f51195f2d5f0254(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7f51195f2d5f0254(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `wv_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb6c60ab3e8634f3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8b008846a4031683(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = R([vaddq_u32(x3[0], t4[0])]);
	x6 = 0u32;
	loop {
		let t5 = splat(x6);
		let t6: R<1> = R([vcltq_u32(t5[0], x2[0])]);
		let t7 = splat(x6);
		let t8: R<1> = R([vcltq_u32(t7[0], x4[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
		if !any(&t10) { break; }
		let t11 = splat(8u32);
		let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t13: R<1> = R([t12[0]]);
		let t14 = x0 + cat_w(t13, Z1);
		let t15 = lda_u32(t14, live);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t11[0], t17[0])]);
		let t19: R<1> = R([vmulq_u32(t16[0], t18[0])]);
		x5 = R([vaddq_u32(x5[0], t19[0])]);
		let t20 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `wave_source_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb9cf1b8c65d7351(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z1; 8];
	let mut x18 = Z2;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(1u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = if080c8f993050596(l, lid0, live, x11, t19, x12, x10, x14, 1u32);
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vceqq_u32(x15[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i556270d6317fc0ac(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				x17 = i87a738be9cda9282(l, lid0, live, x11, x12, x10, x14);
				let mut t26 = Z2;
				let t27: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t28: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t27) {
					let t29: R<2>;
					let t30 = bits(&t27);
					if t30.count_ones() <= 2 {
						let mut t31 = [0u32; 32];
						let mut t32 = t30;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t34: u64 = t33 as usize as u64;
							t31[j] = t34 as u32;
							t31[16 + j] = (t34 >> 32) as u32;
						}
						t29 = core::mem::transmute::<[u32; 32], R<2>>(t31);
					} else {
						let t35 = i23fa898e87babca6(l, lid0, t27, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t29 = splat64(t35 as usize as u64);
					}
					t26 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t29[r], t26[r])));
				}
				if any(&t28) {
					let t36: R<2>;
					let t37 = bits(&t28);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 32];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t41: u64 = t40 as usize as u64;
							t38[j] = t41 as u32;
							t38[16 + j] = (t41 >> 32) as u32;
						}
						t36 = core::mem::transmute::<[u32; 32], R<2>>(t38);
					} else {
						let t42 = i23fa898e87babca6(l, lid0, t28, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t36 = splat64(t42 as usize as u64);
					}
					t26 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t36[r], t26[r])));
				}
				x18 = t26;
				let t43 = addrs_w(x18, live);
				let t44 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t44[0])]);
				let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = icf4af8fece52137e(l, lid0, live, arg0, x11, t45, t46, t47, t48, t25.as_ptr(), x12, x10, x15, 1u32);
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i1453a07a46db0887(l, lid0, live, arg0, x11, t49, t50, t51, t52, t25.as_ptr(), x12, x10, x15, 1u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t53 = live;
				loop {
					let t54: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t55: R<1> = R([vcltq_u32(x22[0], t54[0])]);
					t53 = R([vandq_u32(t53[0], t55[0])]);
					if !any(&t53) { break; }
					let t56 = bits(&t53);
					if t56.count_ones() <= 2 {
						let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
						let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
						let mut t59 = t56;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t57[16 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t53, x18, x22);
					}
					let t60: R<1> = R([vandq_u32(t53[0], live[0])]);
					let t61: R<1> = R([vaddq_u32(x22[0], t16[0])]);
					let t62 = x22;
					x22 = t61;
				}
				let mut t63: bool = 1u32 == 1u32;
				if !t63 {
					t63 = 1u32 == 2u32;
				}
				let t64: R<1> = R([vmvnq_u32(x17[0])]);
				let t65: R<1> = R([vandq_u32(vdupq_n_u32(if t63 { u32::MAX } else { 0 }), t64[0])]);
				let t66 = Z1;
				let t67: R<1> = R([vcneq_u32(x21[0], t66[0])]);
				let t68: R<1> = R([vandq_u32(t65[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(live[0], t68[0])]);
				{
					let t70: R<2>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 32];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t75: u64 = t74 as usize as u64;
							t72[j] = t75 as u32;
							t72[16 + j] = (t75 >> 32) as u32;
						}
						t70 = core::mem::transmute::<[u32; 32], R<2>>(t72);
					} else {
						let t76 = i23fa898e87babca6(l, lid0, t69, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t70 = splat64(t76 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t69, t70, 328u32, x21);
				}
				let t77: R<1> = R([vmvnq_u32(x17[0])]);
				let t78: R<1> = R([vandq_u32(vdupq_n_u32(if 1u32 == 2u32 { u32::MAX } else { 0 }), t77[0])]);
				let mut t79 = Z1;
				let t80: R<1> = R([vandq_u32(live[0], t78[0])]);
				let t81: R<1> = R([vbicq_u32(live[0], t78[0])]);
				if any(&t80) {
					let t82: R<2>;
					let t83 = bits(&t80);
					if t83.count_ones() <= 2 {
						let mut t84 = [0u32; 32];
						let mut t85 = t83;
						while t85 != 0 {
							let j = t85.trailing_zeros() as usize;
							t85 &= t85 - 1;
							let t86 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t87: u64 = t86 as usize as u64;
							t84[j] = t87 as u32;
							t84[16 + j] = (t87 >> 32) as u32;
						}
						t82 = core::mem::transmute::<[u32; 32], R<2>>(t84);
					} else {
						let t88 = i23fa898e87babca6(l, lid0, t80, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t82 = splat64(t88 as usize as u64);
					}
					let t89 = ib6aba245dd03ac84(l, lid0, t80, arg0, x11, t82, t25.as_ptr(), x12, x10, x15);
					t79 = R([vbslq_u32(t80[0], t89[0], t79[0])]);
				}
				{
					t79 = R([vbslq_u32(t81[0], t66[0], t79[0])]);
				}
				x23 = t79;
				let t90: R<1> = R([vcneq_u32(x23[0], t66[0])]);
				let t91: R<1> = R([vandq_u32(live[0], t90[0])]);
				{
					let t92: R<2>;
					let t93 = bits(&t91);
					if t93.count_ones() <= 2 {
						let mut t94 = [0u32; 32];
						let mut t95 = t93;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t97: u64 = t96 as usize as u64;
							t94[j] = t97 as u32;
							t94[16 + j] = (t97 >> 32) as u32;
						}
						t92 = core::mem::transmute::<[u32; 32], R<2>>(t94);
					} else {
						let t98 = i23fa898e87babca6(l, lid0, t91, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t92 = splat64(t98 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t91, t92, 336u32, x23);
				}
			}
		}
	}
}

/// `rr_view`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbc44c644352c743(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(36u64);
	x3 = lda_u8(t0, live);
	let t1 = x0 + splat64(37u64);
	x4 = lda_u8(t1, live);
	let t2 = x0 + splat64(38u64);
	x5 = lda_u8(t2, live);
	let t3: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((4u32 & 31) as i32))]);
	let t4: R<1> = R([vorrq_u32(x3[0], t3[0])]);
	let t5: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t6: R<1> = R([vorrq_u32(t4[0], t5[0])]);
	let t7 = x0 + splat64(10u64);
	let t8 = lda_u8(t7, live);
	let t9: R<1> = R([vshlq_u32(t8[0], vdupq_n_s32((12u32 & 31) as i32))]);
	x6 = R([vorrq_u32(t6[0], t9[0])]);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t10 = x0 + splat64(32u32.wrapping_add(x7) as u64);
		let t11 = lda_u8(t10, live);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((16u32.wrapping_add(4u32.wrapping_mul(x7)) & 31) as i32))]);
		x6 = R([vorrq_u32(x6[0], t12[0])]);
		let t13 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0802e85d949ee57f(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		let t14 = x2 + splat64((x9 as u64).wrapping_mul(4u64));
		let t15 = Z1;
		sta_u32(t14, live, t15);
		let t16 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t17 = i0802e85d949ee57f(l, lid0, live, x0, 24u64);
	let t18 = x2 + splat64(1u64.wrapping_mul(4u64));
	sta_u32(t18, live, t17);
	let t19 = x2 + splat64(3u64.wrapping_mul(4u64));
	let t20 = splat(16u32);
	sta_u32(t19, live, t20);
	let t21 = x2 + splat64(4u64.wrapping_mul(4u64));
	sta_u32(t21, live, x6);
	let t22 = i0802e85d949ee57f(l, lid0, live, x0, 44u64);
	let t23 = x2 + splat64(5u64.wrapping_mul(4u64));
	sta_u32(t23, live, t22);
	let t24 = x2 + splat64(6u64.wrapping_mul(4u64));
	let t25 = splat(1u32);
	sta_u32(t24, live, t25);
	let t26: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t27 = x2 + splat64(7u64.wrapping_mul(4u64));
	sta_u32(t27, live, t26);
	let t28: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t29: R<1> = R([vaddq_u32(t28[0], x4[0])]);
	let t30 = x2 + splat64(8u64.wrapping_mul(4u64));
	sta_u32(t30, live, t29);
	let t31: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t32: R<1> = R([vaddq_u32(t31[0], x4[0])]);
	let t33: R<1> = R([vaddq_u32(t32[0], x5[0])]);
	let t34 = x2 + splat64(9u64.wrapping_mul(4u64));
	sta_u32(t34, live, t33);
	let t35 = i0802e85d949ee57f(l, lid0, live, x0, 40u64);
	let t36 = x2 + splat64(10u64.wrapping_mul(4u64));
	sta_u32(t36, live, t35);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t37 = i0802e85d949ee57f(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		let t38 = x2 + splat64((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64));
		sta_u32(t38, live, t37);
		let t39 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t40 = x2 + splat64(19u64.wrapping_mul(4u64));
	let t41 = splat(255u32);
	sta_u32(t40, live, t41);
	let t42 = x2 + splat64(20u64.wrapping_mul(4u64));
	let t43 = splat(14641u32);
	sta_u32(t42, live, t43);
	let t44 = i0802e85d949ee57f(l, lid0, live, x0, 16u64);
	let t45 = x2 + splat64(23u64.wrapping_mul(4u64));
	sta_u32(t45, live, t44);
	let t46 = i0802e85d949ee57f(l, lid0, live, x0, 80u64);
	let t47 = x2 + splat64(24u64.wrapping_mul(4u64));
	sta_u32(t47, live, t46);
	let t48 = i0802e85d949ee57f(l, lid0, live, x0, 12u64);
	let t49: R<1> = R([vaddq_u32(t48[0], t25[0])]);
	let t50 = x2 + splat64(25u64.wrapping_mul(4u64));
	sta_u32(t50, live, t49);
	let t51: R<1> = R([x8[0]]);
	let t52 = lt64(cat_w(t51, Z1), x1);
	let mut t53 = Z1;
	let t54: R<1> = R([vandq_u32(live[0], t52[0])]);
	let t55: R<1> = R([vbicq_u32(live[0], t52[0])]);
	{
		let t56 = splat(7u32);
		let t57: R<1> = R([vaddq_u32(x8[0], t56[0])]);
		let t58: R<1> = R([vshlq_u32(t57[0], vdupq_n_s32(-3))]);
		let t59 = splat(8u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		t53 = R([vbslq_u32(t54[0], t60[0], t53[0])]);
	}
	{
		let t61 = Z1;
		t53 = R([vbslq_u32(t55[0], t61[0], t53[0])]);
	}
	let t62 = x2 + splat64(30u64.wrapping_mul(4u64));
	sta_u32(t62, live, t53);
}


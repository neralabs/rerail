//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_encplan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4a12b61c157a27e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, arg5: *const u8) {
	let mut x18 = [0u8; 64];
	let mut x19 = [0u8; 64];
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let [mut x9, mut x29] = [Z1; 2];
	let [mut x25, mut x26, mut x24_0, mut x24_8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(32usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
	((x0.wrapping_add(72usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(72usize).wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(0u32);
	((x0.wrapping_add(72usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(72usize).wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < (x0.wrapping_add(72usize).wrapping_add(76usize) as *const u32).read_unaligned()) { break; }
		x5 = 0u32;
		loop {
			if !(x5 < 2u32) { break; }
			let t0 = i5bbb94840f076e1b(l, lid0, live, x0.wrapping_add(72usize), x4, x5);
			let t1 = i99c9e386671eeeeb(l, lid0, live, x0.wrapping_add(72usize), x4, x5);
			i0ba134aab910412c(l, lid0, live, x0, t0.as_ptr(), t1);
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = (x1.wrapping_add(392usize) as *const u64).read_unaligned() as u32;
	if (((x0.wrapping_add(72usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		x7 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(8u32), 4u32);
		x8 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(if x8 < (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
					t8[j] = t10;
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				let t11 = idbd574e8f70b9cd0(l, lid0, t4, x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
				t6 = splat(t11);
			}
			x9 = t6;
			x10 = 0u32;
			let mut t12 = t4;
			loop {
				let t13 = splat(if x10 < (x0.wrapping_add(72usize).wrapping_add(96usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t12 = R([vandq_u32(t12[0], t13[0])]);
				if !any(&t12) { break; }
				let t14 = splat(x10.wrapping_mul(64u32));
				let t15: R<1> = R([vaddq_u32(x9[0], t14[0])]);
				let t16: R<1>;
				let t17 = bits(&t12);
				if t17.count_ones() <= 2 {
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x8, x10, 0u32);
						t18[j] = t20;
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
				} else {
					let t21 = ie943971df8d11813(l, lid0, t12, x0.wrapping_add(72usize), x8, x10, 0u32);
					t16 = splat(t21);
				}
				let t22 = i612216985ae4b04f(l, lid0, t12, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t16);
				let t23 = Z1;
				let t24 = if8019d6e66fbc845(l, lid0, t12, x1, x0.wrapping_add(72usize), t15, t22.as_ptr(), t23, x8, t23, x10, arg5);
				let t25: R<1> = R([vmvnq_u32(t24[0])]);
				let t26: R<1> = R([vandq_u32(t12[0], t25[0])]);
				{
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				let t27: R<1> = R([vandq_u32(t12[0], live[0])]);
				let t28 = x10;
				x10 = x10.wrapping_add(1u32);
				t12 = R([vandq_u32(t12[0], live[0])]);
			}
			let t29: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t30 = x8;
			x8 = x8.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			return;
		}
	}
	if any(&live) {
		x11 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(32u32), 8u32);
		x12 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(40u32), 8u32);
		x13 = 0u32;
		let mut t31 = live;
		loop {
			let t32 = splat(if x13 < (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t31 = R([vandq_u32(t31[0], t32[0])]);
			if !any(&t31) { break; }
			let mut t33 = Z1;
			x14 = x11.wrapping_add(x13.wrapping_mul(136u32));
			if (((x0.wrapping_add(72usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (3u32)) {
				x15 = (x0.wrapping_add(72usize).wrapping_add(76usize) as *const u32).read_unaligned().wrapping_add(x13);
				let t34: R<1>;
				let t35 = bits(&t31);
				if t35.count_ones() <= 2 {
					let mut t36 = [0u32; 8];
					let mut t37 = t35;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
						t36[j] = t38;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
				} else {
					let t39 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(72usize), x13, 0u32, 0u32);
					t34 = splat(t39);
				}
				let t40 = i6ce02311172e468e(l, lid0, t31, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t34);
				let t41: R<1>;
				let t42 = bits(&t31);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 8];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
						let t46 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), t45, 0u32, 0u32);
						t43[j] = t46;
					}
					t41 = core::mem::transmute::<[u32; 8], R<1>>(t43);
				} else {
					let t47: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
					let t48 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(72usize), t47, 0u32, 0u32);
					t41 = splat(t48);
				}
				let t49 = splat(56u32);
				let t50: R<1> = R([vaddq_u32(t41[0], t49[0])]);
				let t51 = ix_on(t31, t50);
				let t52 = ld_u32((x0.wrapping_add(72usize) as *const *const u8).read_unaligned() as *const u8, t51, 1);
				let t53 = i5adaee2aacec7037(l, lid0, t31, t40.as_ptr(), t52);
				let t54 = iota(0u32);
				let t55 = ix_on(t31, t54);
				let t56 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t55, 64);
				let t57 = splat(5u32);
				let t58: R<1> = R([vceqq_u32(t56[0], t57[0])]);
				let mut t59 = Z1;
				let t60: R<1> = R([vandq_u32(t31[0], t58[0])]);
				let t61: R<1> = R([vbicq_u32(t31[0], t58[0])]);
				{
					let t62 = splat(2u32);
					t59 = R([vbslq_u32(t60[0], t62[0], t59[0])]);
				}
				{
					let t63 = Z1;
					t59 = R([vbslq_u32(t61[0], t63[0], t59[0])]);
				}
				let t64 = ix_on(t31, t54);
				let t65 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t64, 64);
				let t66: R<1> = R([vceqq_u32(t65[0], t57[0])]);
				let mut t67 = Z1;
				let t68: R<1> = R([vandq_u32(t31[0], t66[0])]);
				let t69: R<1> = R([vbicq_u32(t31[0], t66[0])]);
				{
					let t70 = splat(x15);
					t67 = R([vbslq_u32(t68[0], t70[0], t67[0])]);
				}
				{
					let t71 = Z1;
					t67 = R([vbslq_u32(t69[0], t71[0], t67[0])]);
				}
				let t72 = splat(x14.wrapping_add(8u32));
				let t73 = ieaedb899d4ed0fe0(l, lid0, t31, x1, x0.wrapping_add(72usize), t72, t53.as_ptr() as *const u8, 0u32, t59, x13, t67, 0u32, arg5);
				let t74: R<1> = R([vmvnq_u32(t73[0])]);
				let t75: R<1> = R([vandq_u32(t31[0], t74[0])]);
				{
					live = R([vbicq_u32(live[0], t75[0])]);
				}
				let t76: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t33[0])]);
				if any(&t76) {
					t33 = R([vorrq_u32(t33[0], t76[0])]);
				}
			}
			let t77: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t33[0])]);
			if any(&t77) {
				let t78: R<1>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 8], R<1>>(t80);
				} else {
					let t83 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 0u32);
					t78 = splat(t83);
				}
				let t84 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t78);
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
				x20 = 0u32;
				x21 = 0u32;
				x22 = 0u32;
				x23 = 0u32;
				let t85: R<1>;
				let t86 = bits(&t77);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
						t87[j] = t89;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t87);
				} else {
					let t90 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 0u32);
					t85 = splat(t90);
				}
				let t91 = i6ce02311172e468e(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t85);
				let t92 = splat64((t91.as_ptr() as *const i64).read_unaligned() as u64);
				x24_0 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t92[r], x24_0[r])));
				let t93 = splat64((t91.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
				x24_8 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t93[r], x24_8[r])));
				x25 = x24_8 - x24_0;
				let mut t94 = splat(if (x0.wrapping_add(72usize).wrapping_add(64usize) as *const u32).read_unaligned() >= 2u32 { u32::MAX } else { 0 });
				if ((((x0.wrapping_add(72usize).wrapping_add(64usize) as *const u32).read_unaligned()) >= (2u32))) {
					let t95 = lt64s(x24_8, x24_0);
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t77[0], t95[0])]);
					let t98: R<1> = R([vbicq_u32(t77[0], t95[0])]);
					{
						let t99 = splat(0i32 as u32);
						t96 = R([vbslq_u32(t97[0], t99[0], t96[0])]);
					}
					{
						let t100 = ge64(x25, splat64(1u64.wrapping_shl(18u64 as u32)));
						let t101: R<1> = R([vshrq_n_u32::<31>(t100[0])]);
						t96 = R([vbslq_u32(t98[0], t101[0], t96[0])]);
					}
					t94 = R([vtstq_u32(t96[0], t96[0])]);
				}
				let t102: R<1> = R([vandq_u32(t94[0], t77[0])]);
				if any(&t102) {
					let t103: R<2>;
					let t104 = bits(&t77);
					if t104.count_ones() <= 2 {
						let mut t105 = [0u32; 16];
						let mut t106 = t104;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
							let t108: u64 = t107;
							t105[j] = t108 as u32;
							t105[8 + j] = (t108 >> 32) as u32;
						}
						t103 = core::mem::transmute::<[u32; 16], R<2>>(t105);
					} else {
						let t109 = ie9c6e8adeb442da2(l, lid0, t77, t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
						t103 = splat64(t109);
					}
					x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t103[r], x26[r])));
					let t110: R<1>;
					let t111 = bits(&t77);
					if t111.count_ones() <= 2 {
						let mut t112 = [0u32; 8];
						let mut t113 = t111;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 1u32);
							t112[j] = t114;
						}
						t110 = core::mem::transmute::<[u32; 8], R<1>>(t112);
					} else {
						let t115 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 1u32);
						t110 = splat(t115);
					}
					let t116 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t110);
					let t117: R<1>;
					let t118 = bits(&t77);
					if t118.count_ones() <= 2 {
						let mut t119 = [0u32; 8];
						let mut t120 = t118;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 2u32);
							t119[j] = t121;
						}
						t117 = core::mem::transmute::<[u32; 8], R<1>>(t119);
					} else {
						let t122 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 2u32);
						t117 = splat(t122);
					}
					let t123 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t117);
					let t124: R<2>;
					let t125 = bits(&t77);
					if t125.count_ones() <= 2 {
						let mut t126 = [0u32; 16];
						let mut t127 = t125;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							let t129: u64 = t128;
							t126[j] = t129 as u32;
							t126[8 + j] = (t129 >> 32) as u32;
						}
						t124 = core::mem::transmute::<[u32; 16], R<2>>(t126);
					} else {
						let t130 = ie9c6e8adeb442da2(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
						t124 = splat64(t130);
					}
					let t131 = lt64(t124, x26);
					let t132: R<1> = R([vandq_u32(t131[0], t77[0])]);
					if any(&t132) {
						let t133: R<2>;
						let t134 = bits(&t77);
						if t134.count_ones() <= 2 {
							let mut t135 = [0u32; 16];
							let mut t136 = t134;
							while t136 != 0 {
								let j = t136.trailing_zeros() as usize;
								t136 &= t136 - 1;
								let t137 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
								let t138: u64 = t137;
								t135[j] = t138 as u32;
								t135[8 + j] = (t138 >> 32) as u32;
							}
							t133 = core::mem::transmute::<[u32; 16], R<2>>(t135);
						} else {
							let t139 = ie9c6e8adeb442da2(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							t133 = splat64(t139);
						}
						x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t133[r], x26[r])));
						if any(&t77) { core::ptr::copy(t116.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
						if any(&t77) { core::ptr::copy(t123.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
						x20 = 18u32;
						x22 = 1u32;
						x23 = 2u32;
					}
					let t140: R<1>;
					let t141 = bits(&t77);
					if t141.count_ones() <= 2 {
						let mut t142 = [0u32; 8];
						let mut t143 = t141;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144 = i59c15114f03ac938(l, lid0, splat(u32::MAX), x3, (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
							t142[j] = t144;
						}
						t140 = core::mem::transmute::<[u32; 8], R<1>>(t142);
					} else {
						let t145 = i59c15114f03ac938(l, lid0, t77, x3, (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
						t140 = splat(t145);
					}
					x29 = t140;
					let t146 = Z1;
					let t147: R<1> = R([vcneq_u32(x29[0], t146[0])]);
					let t148: R<1> = R([vandq_u32(t147[0], t77[0])]);
					if any(&t148) {
						let t149 = splat(2u32);
						let t150: R<1> = R([vceqq_u32(x29[0], t149[0])]);
						let t151: R<1> = R([vbicq_u32(t77[0], t150[0])]);
						let mut t152: R<1> = t150;
						if any(&t151) {
							let t153: R<1>;
							let t154 = bits(&t151);
							if t154.count_ones() <= 2 {
								let mut t155 = [0u32; 8];
								let mut t156 = t154;
								while t156 != 0 {
									let j = t156.trailing_zeros() as usize;
									t156 &= t156 - 1;
									let t157 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
									t155[j] = t157;
								}
								t153 = core::mem::transmute::<[u32; 8], R<1>>(t155);
							} else {
								let t158 = ie943971df8d11813(l, lid0, t151, x0.wrapping_add(72usize), x13, 0u32, 0u32);
								t153 = splat(t158);
							}
							let t159 = splat(88u32);
							let t160: R<1> = R([vaddq_u32(t153[0], t159[0])]);
							let t161 = ix_on(t151, t160);
							let t162 = ld_u32((x0.wrapping_add(72usize) as *const *const u8).read_unaligned() as *const u8, t161, 1);
							let t163: R<1> = R([vceqq_u32(t162[0], t146[0])]);
							t152 = R([vbslq_u32(t151[0], t163[0], t152[0])]);
						}
						let t164: R<1> = R([vandq_u32(t152[0], t77[0])]);
						if any(&t164) {
							let t165: R<1>;
							let t166 = bits(&t77);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 3u32);
									t167[j] = t169;
								}
								t165 = core::mem::transmute::<[u32; 8], R<1>>(t167);
							} else {
								let t170 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 3u32);
								t165 = splat(t170);
							}
							let t171 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t165);
							let t172: R<2>;
							let t173 = bits(&t77);
							if t173.count_ones() <= 2 {
								let mut t174 = [0u32; 16];
								let mut t175 = t173;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									let t177: u64 = t176;
									t174[j] = t177 as u32;
									t174[8 + j] = (t177 >> 32) as u32;
								}
								t172 = core::mem::transmute::<[u32; 16], R<2>>(t174);
							} else {
								let t178 = ie9c6e8adeb442da2(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
								t172 = splat64(t178);
							}
							let t179 = lt64(t172, x26);
							let t180: R<1> = R([vandq_u32(t179[0], t77[0])]);
							if any(&t180) {
								let t181: R<2>;
								let t182 = bits(&t77);
								if t182.count_ones() <= 2 {
									let mut t183 = [0u32; 16];
									let mut t184 = t182;
									while t184 != 0 {
										let j = t184.trailing_zeros() as usize;
										t184 &= t184 - 1;
										let t185 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
										let t186: u64 = t185;
										t183[j] = t186 as u32;
										t183[8 + j] = (t186 >> 32) as u32;
									}
									t181 = core::mem::transmute::<[u32; 16], R<2>>(t183);
								} else {
									let t187 = ie9c6e8adeb442da2(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									t181 = splat64(t187);
								}
								x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t181[r], x26[r])));
								if any(&t77) { core::ptr::copy(t171.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
								x20 = 0u32;
								x21 = 1u32;
								x22 = 3u32;
							}
						}
						let t188: R<1>;
						let t189 = bits(&t77);
						if t189.count_ones() <= 2 {
							let mut t190 = [0u32; 8];
							let mut t191 = t189;
							while t191 != 0 {
								let j = t191.trailing_zeros() as usize;
								t191 &= t191 - 1;
								let t192 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 4u32);
								t190[j] = t192;
							}
							t188 = core::mem::transmute::<[u32; 8], R<1>>(t190);
						} else {
							let t193 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 4u32);
							t188 = splat(t193);
						}
						let t194 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t188);
						let t195: R<1>;
						let t196 = bits(&t77);
						if t196.count_ones() <= 2 {
							let mut t197 = [0u32; 8];
							let mut t198 = t196;
							while t198 != 0 {
								let j = t198.trailing_zeros() as usize;
								t198 &= t198 - 1;
								let t199 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 5u32);
								t197[j] = t199;
							}
							t195 = core::mem::transmute::<[u32; 8], R<1>>(t197);
						} else {
							let t200 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 5u32);
							t195 = splat(t200);
						}
						let t201 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t195);
						let t202: R<2>;
						let t203 = bits(&t77);
						if t203.count_ones() <= 2 {
							let mut t204 = [0u32; 16];
							let mut t205 = t203;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
								let t207: u64 = t206;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t202 = core::mem::transmute::<[u32; 16], R<2>>(t204);
						} else {
							let t208 = ie9c6e8adeb442da2(l, lid0, t77, t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
							t202 = splat64(t208);
						}
						let t209 = lt64(t202, x26);
						let t210: R<1> = R([vandq_u32(t209[0], t77[0])]);
						if any(&t210) {
							if any(&t77) { core::ptr::copy(t194.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
							if any(&t77) { core::ptr::copy(t201.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
							x20 = 18u32;
							x21 = 1u32;
							x22 = 4u32;
							x23 = 5u32;
						}
					}
				}
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(x20); }
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x21); }
				let t211 = icb7c57d74bbd43cb(l, lid0, t77, x1, x0.wrapping_add(72usize), x14.wrapping_add(8u32), x18.as_mut_ptr() as *const u8, 0u32, x13, x22, 0u32, arg5);
				let t212: R<1> = R([vmvnq_u32(t211[0])]);
				let t213: R<1> = R([vandq_u32(t77[0], t212[0])]);
				{
					live = R([vbicq_u32(live[0], t213[0])]);
				}
				let t214: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t33[0])]);
				if any(&t214) {
					let mut t215 = splat(if x20 != 0u32 { u32::MAX } else { 0 });
					if (((x20) != (0u32))) {
						let t216 = icb7c57d74bbd43cb(l, lid0, t214, x1, x0.wrapping_add(72usize), x14.wrapping_add(72u32), x19.as_mut_ptr() as *const u8, 0u32, x13, x23, 0u32, arg5);
						t215 = R([vmvnq_u32(t216[0])]);
					}
					let t217: R<1> = R([vandq_u32(t214[0], t215[0])]);
					{
						live = R([vbicq_u32(live[0], t217[0])]);
					}
				}
			}
			let t218: R<1> = R([vandq_u32(t31[0], live[0])]);
			let t219 = x13;
			x13 = x13.wrapping_add(1u32);
			t31 = R([vandq_u32(t31[0], live[0])]);
		}
		if any(&live) {
			x33 = 0u32;
			let mut t220 = live;
			loop {
				let t221 = splat(if x33 < (x0.wrapping_add(72usize).wrapping_add(76usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t220 = R([vandq_u32(t220[0], t221[0])]);
				if !any(&t220) { break; }
				x34 = x12.wrapping_add(x33.wrapping_mul(200u32));
				let t222: R<1>;
				let t223 = bits(&t220);
				if t223.count_ones() <= 2 {
					let mut t224 = [0u32; 8];
					let mut t225 = t223;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x33, 0u32);
						t224[j] = t226;
					}
					t222 = core::mem::transmute::<[u32; 8], R<1>>(t224);
				} else {
					let t227 = i99c9e386671eeeeb(l, lid0, t220, x0.wrapping_add(72usize), x33, 0u32);
					t222 = splat(t227);
				}
				let t228 = i612216985ae4b04f(l, lid0, t220, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t222);
				let t229 = icb7c57d74bbd43cb(l, lid0, t220, x1, x0.wrapping_add(72usize), x34.wrapping_add(8u32), t228.as_ptr(), 1u32, x33, 0u32, 0u32, arg5);
				let t230: R<1> = R([vmvnq_u32(t229[0])]);
				let t231: R<1> = R([vandq_u32(t220[0], t230[0])]);
				{
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vandq_u32(t220[0], live[0])]);
				if any(&t232) {
					let t233: R<1>;
					let t234 = bits(&t232);
					if t234.count_ones() <= 2 {
						let mut t235 = [0u32; 8];
						let mut t236 = t234;
						while t236 != 0 {
							let j = t236.trailing_zeros() as usize;
							t236 &= t236 - 1;
							let t237 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x33, 1u32);
							t235[j] = t237;
						}
						t233 = core::mem::transmute::<[u32; 8], R<1>>(t235);
					} else {
						let t238 = i99c9e386671eeeeb(l, lid0, t232, x0.wrapping_add(72usize), x33, 1u32);
						t233 = splat(t238);
					}
					let t239 = i612216985ae4b04f(l, lid0, t232, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t233);
					let t240 = icb7c57d74bbd43cb(l, lid0, t232, x1, x0.wrapping_add(72usize), x34.wrapping_add(72u32), t239.as_ptr(), 1u32, x33, 1u32, 0u32, arg5);
					let t241: R<1> = R([vmvnq_u32(t240[0])]);
					let t242: R<1> = R([vandq_u32(t232[0], t241[0])]);
					{
						live = R([vbicq_u32(live[0], t242[0])]);
					}
					let t243: R<1> = R([vandq_u32(t232[0], live[0])]);
					if any(&t243) {
						let t244: R<1>;
						let t245 = bits(&t243);
						if t245.count_ones() <= 2 {
							let mut t246 = [0u32; 8];
							let mut t247 = t245;
							while t247 != 0 {
								let j = t247.trailing_zeros() as usize;
								t247 &= t247 - 1;
								let t248: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(72usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
								let t249 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), t248, 0u32, 0u32);
								t246[j] = t249;
							}
							t244 = core::mem::transmute::<[u32; 8], R<1>>(t246);
						} else {
							let t250: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(72usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
							let t251 = ie943971df8d11813(l, lid0, t243, x0.wrapping_add(72usize), t250, 0u32, 0u32);
							t244 = splat(t251);
						}
						let t252 = i612216985ae4b04f(l, lid0, t243, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t244);
						let t253: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(72usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
						let t254 = icb7c57d74bbd43cb(l, lid0, t243, x1, x0.wrapping_add(72usize), x34.wrapping_add(136u32), t252.as_ptr(), 0u32, t253, 0u32, 0u32, arg5);
						let t255: R<1> = R([vmvnq_u32(t254[0])]);
						let t256: R<1> = R([vandq_u32(t243[0], t255[0])]);
						{
							live = R([vbicq_u32(live[0], t256[0])]);
						}
					}
				}
				let t257: R<1> = R([vandq_u32(t220[0], live[0])]);
				let t258 = x33;
				x33 = x33.wrapping_add(1u32);
				t220 = R([vandq_u32(t220[0], live[0])]);
			}
		}
	}
}

/// `semi_flipped`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4c69001b6937fb4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<1>, x5: &mut R<2>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: u32;
	if x3 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x6 = t0;
	let t1: u32;
	if x3 {
		t1 = a1;
	} else {
		t1 = a0;
	}
	x7 = t1;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x6);
	let t4 = iaa6bad32afffe77b(l, lid0, live, t2, t3, x4);
	let t5: R<1> = R([vmvnq_u32(t4[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t5[0])]);
	let mut t7: R<1> = t5;
	if any(&t6) {
		let t8 = splat64(arg0 as usize as u64);
		let t9 = splat(x7);
		let t10 = iaa6bad32afffe77b(l, lid0, t6, t8, t9, x4);
		t7 = R([vbslq_u32(t6[0], t10[0], t7[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = iec7d8b25d6ee4b51(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t16[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
		let t17 = iceb120bc683e1d15(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
		let t18: R<1> = R([vmvnq_u32(t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21 = i6898bcf667818d2f(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
			let t22: R<1> = R([vceqq_u32(t21[0], x4[0])]);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie513e820767d760f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = i16b54f199ba73658(l, lid0, live, a0, a1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t7, 80);
		x6 = R([vsubq_u32(t6[0], t8[0])]);
		let t9: R<1>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t14 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t13);
				t11[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t9 = i509417f24d424a76(l, lid0, t2, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t9;
		let t15: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t16: R<1> = R([vcltq_u32(x1[0], t15[0])]);
		let t17 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t2[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t19[0], t20[0], (*x3)[0])]);
			let mut t21 = Z1;
			let t22: R<1> = R([vandq_u32(t19[0], (*x3)[0])]);
			let t23: R<1> = R([vbicq_u32(t19[0], (*x3)[0])]);
			if any(&t22) {
				let t24 = ix_on(t22, t4);
				let t25 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t24, 80);
				let t26 = ix_on(t22, t4);
				let t27 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 80);
				let t28: R<1>;
				let t29 = bits(&t22);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
				} else {
					t28 = i802454d4e888592b(l, lid0, t22, t27);
				}
				let t34: R<1> = R([vaddq_u32(t28[0], x1[0])]);
				let t35: R<1> = R([vsubq_u32(t34[0], x6[0])]);
				let t36: R<2>;
				let t37 = bits(&t22);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
					let t39 = core::mem::transmute::<R<1>, [u32; 8]>(t35);
					let mut t40 = [0u32; 16];
					let mut t41 = t37;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j], 1u32);
						t40[j] = vgetq_lane_u32::<0>(t42[0]);
						t40[8 + j] = vgetq_lane_u32::<0>(t42[1]);
					}
					t36 = core::mem::transmute::<[u32; 16], R<2>>(t40);
				} else {
					let t43 = splat(1u32);
					t36 = i8662c43f4e55a1aa(l, lid0, t22, t25, t35, t43);
				}
				let t44: R<1> = R([t36[0]]);
				t21 = R([vbslq_u32(t22[0], t44[0], t21[0])]);
			}
			if any(&t23) {
				let t45 = ix_on(t23, t4);
				let t46 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t45, 80);
				let t47: R<1> = R([vaddq_u32(t46[0], x1[0])]);
				t21 = R([vbslq_u32(t23[0], t47[0], t21[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], t21[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			for j in 0..8 { if t48[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t49: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t49) {
			let t50: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t50[0])]);
			let t51 = ix_on(t49, t4);
			let t52 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t51, 80);
			let t53 = splat64(a0 as usize as u64);
			let t54 = i8606449c724b172b(l, lid0, t49, t53, t52);
			let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t49);
			for j in 0..8 { if t55[j] != 0 { core::ptr::copy(((t54.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t56: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t57 = x5;
		x5 = x5.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `sk_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie58a16a09f51e41b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x4, mut x5, mut x11, mut x12] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64;
	if ((x2) < ((x0 as *const u64).read_unaligned())) {
		t0 = x2;
	} else {
		t0 = (x0 as *const u64).read_unaligned();
	}
	x2 = t0;
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x4 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	x5 = i29557fe04999b2a7(l, lid0, live, x3);
	i399d9dc57ea65b75(l, lid0, live, x0, x3, (x2 as i64).wrapping_neg());
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_sub(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		i1d3b6fefd414058f(l, lid0, live, x0, x1, x2);
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			ibc27f6f1b4d57d64(l, lid0, live, x0, x1, x2);
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t1 = if4ff76c662f2ffb5(l, lid0, live, x0, x1, x2 as i64);
				let t2 = ne64(t1, splat64(0i64 as u64));
				let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
				{
					live = R([vbicq_u32(live[0], t3[0])]);
				}
				if any(&live) {
					x6 = 0u32;
					loop {
						if !(x6 < 256u32) { break; }
						(x0.wrapping_add(80usize).wrapping_add((x6 as u64) as usize) as *mut u8).write_unaligned(0u8);
						let t4 = x6;
						x6 = x6.wrapping_add(1u32);
					}
					x7 = 0u32;
					't5: loop {
						if !((x7 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
						't6: {
							if (((x0.wrapping_add(1360usize).wrapping_add((((x7) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
								break 't6;
							}
							let t7: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
							x8 = i39a4a961c3a90a2e(l, lid0, live, t7);
							x9 = i3baf8410a39a5cfd(l, lid0, live, x8);
							x10 = i1b82f67f19904546(l, lid0, live, x8);
							if ((x10) > ((((x0.wrapping_add(80usize).wrapping_add(((x9) as u64) as usize) as *const u8).read_unaligned()) as u32))) {
								(x0.wrapping_add(80usize).wrapping_add((x9 as u64) as usize) as *mut u8).write_unaligned(x10 as u8);
							}
						}
						let t8 = x7;
						x7 = x7.wrapping_add(1u32);
					}
				}
			} else {
				x11 = if322c36acae7367f(l, lid0, live, x4, x5);
				let t9 = ix_on(live, x11);
				let t10 = x0.wrapping_add(51536usize) as *const u32;
				let mut t11 = Z1;
				let t12 = words1(t9);
				t11 = ldj_u32(|j| t10.add(t12[j] as usize) as *const u8);
				let t13 = splat(x2 as u32);
				let t14: R<1> = R([vcgtq_u32(t11[0], t13[0])]);
				let mut t15 = Z1;
				let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
				let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
				if any(&t16) {
					let t18 = ix_on(t16, x11);
					let t19 = x0.wrapping_add(51536usize) as *const u32;
					let mut t20 = Z1;
					let t21 = words1(t18);
					t20 = ldj_u32(|j| t19.add(t21[j] as usize) as *const u8);
					let t22 = splat(x2 as u32);
					let t23: R<1> = R([vsubq_u32(t20[0], t22[0])]);
					t15 = R([vbslq_u32(t16[0], t23[0], t15[0])]);
				}
				{
					let t24 = Z1;
					t15 = R([vbslq_u32(t17[0], t24[0], t15[0])]);
				}
				let t25 = words1(x11);
				stj_u32(live, t15, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t25[j] as usize) as *mut u8);
				let t26 = splat(32u32);
				let t27: R<1> = R([vcltq_u32(x5[0], t26[0])]);
				let mut t28 = Z1;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				{
					t28 = R([vbslq_u32(t29[0], x5[0], t28[0])]);
				}
				{
					t28 = R([vbslq_u32(t30[0], t26[0], t28[0])]);
				}
				x12 = t28;
				let t31 = ix_on(live, x11);
				let t32 = x0.wrapping_add(51536usize) as *const u32;
				let mut t33 = Z1;
				let t34 = words1(t31);
				t33 = ldj_u32(|j| t32.add(t34[j] as usize) as *const u8);
				let t35 = Z1;
				let t36: R<1> = R([vceqq_u32(t33[0], t35[0])]);
				let t37 = ix_on(live, x4);
				let t38 = ld_u8(x0.wrapping_add(80usize) as *const u8, t37, 1);
				let t39: R<1> = R([vcgeq_u32(x12[0], t38[0])]);
				let t40: R<1> = R([vandq_u32(t36[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					let t42 = i4fcc8480e509d425(l, lid0, t41, x0, x4);
					let t43 = words1(x4);
					stj_u8(t41, t42, |j| (x0.wrapping_add(80usize) as *mut u8).add(t43[j] as usize * 1));
				}
			}
		}
	}
}

/// `consolidate_sketch_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie64bffe766a9d40b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0929f896243f7817(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0929f896243f7817(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_it`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie66b65b1283b46b7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 40] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut x1_16: u32 = 0;
	let mut x1_20: u32 = 0;
	let mut x1_24: u32 = 0;
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x1_0 = (x0 as *const u32).read_unaligned();
	x1_4 = (x0.wrapping_add(4) as *const u32).read_unaligned();
	x1_8 = (x0.wrapping_add(8) as *const u32).read_unaligned();
	x1_12 = (x0.wrapping_add(12) as *const u32).read_unaligned();
	x1_16 = (x0.wrapping_add(16) as *const u32).read_unaligned();
	x1_20 = (x0.wrapping_add(20) as *const u32).read_unaligned();
	x1_24 = a0;
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t0 = [0u8; 40];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x1_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36);
	res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie66e47c31f67939d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i97dca44da4d3ad58(l, lid0, live, x0, x1, x2);
	let t1 = i8606449c724b172b(l, lid0, live, x0, t0);
	res = ie6dfbb56dc12d7be(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6dfbb56dc12d7be(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	i7027bd2a5f43b330(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t6, t8, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<2>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[1]);
				}
				t27 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t27 = i8662c43f4e55a1aa(l, lid0, t24, t26, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t27[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
				let t46: R<1> = R([vsubq_u32(x1[0], t45[0])]);
				let t47: R<2>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 16], R<2>>(t52);
				} else {
					t47 = i22e1dc45614ecf98(l, lid0, t40, t43, t46, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t39[r])));
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
				let t60: R<1> = R([vsubq_u32(x1[0], t59[0])]);
				let t61: R<2>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t60);
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 16], R<2>>(t66);
				} else {
					t61 = i87ee83fcd475e0d9(l, lid0, t41, t57, t60, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t61[r], t39[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie713fe6cb41d6eb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7b0a19cc4546f6b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibec2856a1e328437(l, lid0, live, x0, x1, 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `replace_rows_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7b99e3bc61cc1c5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ife56772a4ee966b6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ife56772a4ee966b6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `cache_order`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7fef533ff36bfe2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
    let a0: u32 = (x2.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = i5616f881f1d09f69(l, lid0, live, x0, x1, a0, x2.wrapping_add(80usize));
	return res;
}

/// `text_hex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie82998d9b2da8f8a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x1 < x2;
	if t0 {
		t0 = ((x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as i32) == 43i32;
	}
	if t0 {
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	if ((x1) == (x2)) {
		res = 4294967295u32;
		return res;
	}
	x3 = 0u64;
	't2: loop {
		if !(x1 < x2) { break; }
		x4 = (x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t3: u32;
		if (((x4).wrapping_sub(48u32)) < (10u32)) {
			t3 = x4.wrapping_sub(48u32);
		} else {
			let t4: u32;
			if (((((x4) | (32u32))).wrapping_sub(97u32)) < (6u32)) {
				t4 = (x4 | 32u32).wrapping_sub(97u32).wrapping_add(10u32);
			} else {
				t4 = 16u32;
			}
			t3 = t4;
		}
		x5 = t3;
		if ((x5) == (16u32)) {
			res = 4294967295u32;
			return res;
		}
		x3 = x3.wrapping_mul(16u64).wrapping_add(x5 as u64);
		if ((x3) > (4294967295u64)) {
			res = 4294967295u32;
			return res;
		}
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	res = x3 as u32;
	return res;
}

/// `consolidate_pscan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie862e0bcbcb851d7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8a881b8ff706423(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i44f9aaa37e5201d4(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `phase_ixoffs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8b46ff15853b96b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(228usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0.wrapping_add(1u32)).unwrap_or(0);
	x6 = x4.checked_rem(a0.wrapping_add(1u32)).unwrap_or(0);
	x7 = ia5efe7b374f5c47b(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = i3af3ceb5f3563f73(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = 0u32;
	x9 = a1;
	loop {
		if !(x8 < x9) { break; }
		x10 = x8.wrapping_add(x9).checked_div(2u32).unwrap_or(0);
		x11 = (a2.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a1).wrapping_add(x10))) as u64) as usize) as *const u32).read_unaligned();
		if (((((((a2.wrapping_add((((a3).wrapping_add((8u32).wrapping_mul(x11))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & ((a0).wrapping_sub(1u32)))) < (x6)) {
			x8 = x10.wrapping_add(1u32);
		} else {
			x9 = x10;
		}
	}
	let t1 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(x8);
}

/// `cache_open_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8b9bdb68e9147d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `runs_set`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8cfb02f572f0a47(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) {
	let mut x4: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		(x0.wrapping_add(x4.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *mut i64).write_unaligned(x3);
	} else {
		(x0.wrapping_add(x4.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x3 as i32);
	}
}

/// `consolidate_seal_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8e9c04db039ddb3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_index_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8f8128b357cb2d3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) {
	let mut x4 = [0u8; 16];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = i20fdf11b68c7cc01(l, lid0, live, t1, 0u32, x4.as_mut_ptr() as *const u8);
	let t3 = splat(x2.wrapping_sub(1u32));
	x5 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(4u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x5[0])]);
		let t8: R<1> = R([t7[0]]);
		let t9 = splat64(x0.wrapping_add((x3 as u64) as usize) as usize as u64) + cat_w(t8, Z1);
		let t10 = cat_w(lo(t9), hi(t9));
		let t11 = Z1;
		let t12 = ifa235788f3a6c942(l, lid0, t4, t10, t11, x1);
		let t13: R<1> = R([vceqq_u32(t12[0], t11[0])]);
		let t14: R<1> = R([vandq_u32(t4[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t16 = splat(1u32);
		let t17: R<1> = R([vaddq_u32(x5[0], t16[0])]);
		let t18 = splat(x2.wrapping_sub(1u32));
		x5 = R([vandq_u32(t17[0], t18[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
}

/// `tot_a`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie943971df8d11813(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(128u32));
	return res;
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie94bf0d23aeb4259(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(328u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	res = cat_w(lo(t3), Z1);
	return res;
}

/// `scan_marked`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie95a475b318d255a(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, mut x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if ((x3) < ((x2).wrapping_add(2u32))) {
		res = 1i32 != 0;
		return res;
	}
	x3 = x3.wrapping_sub(x2.wrapping_add(2u32));
	let t0 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, x3.checked_div(2u32).unwrap_or(0));
	x4 = (x1.wrapping_add(((t0 as u32).wrapping_add(4u32.wrapping_mul(x3.checked_rem(2u32).unwrap_or(0))) as u64) as usize) as *const u32).read_unaligned();
	let t1: i32;
	if (((x3).checked_rem(2u32).unwrap_or(0)) == (1u32)) {
		t1 = (x4 == 4294967295u32) as i32;
	} else {
		let mut t2: bool = x4 == 4294967295u32;
		if !t2 {
			t2 = x4 == 4294967294u32;
		}
		t1 = t2 as i32;
	}
	res = t1 != 0;
	return res;
}

/// `enc_form`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie95de5869cc4d87b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z2;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = x1;
		return res;
	}
	let t3 = splat(1u32);
	let t4: R<1> = R([vceqq_u32(x0[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		res = sar64(x1, 18i64 as u32);
		return res;
	}
	let t6 = splat(2u32);
	let t7: R<1> = R([vceqq_u32(x0[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], live[0])]);
	if any(&t8) {
		res = x1 & splat64(x3 as u64);
		return res;
	}
	let t9 = splat(3u32);
	let t10: R<1> = R([vceqq_u32(x0[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(t10[0], live[0])]);
	if any(&t11) {
		res = x1 - x2;
		return res;
	}
	let t12 = splat(4u32);
	let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(t13[0], live[0])]);
	if any(&t14) {
		let t15 = sar64(x1, 18i64 as u32);
		let t16 = sar64(x2, 18i64 as u32);
		res = t15 - t16;
		return res;
	}
	let t17 = x1 & splat64(x3 as u64);
	let t18 = x2 & splat64(x3 as u64);
	res = t17 - t18;
	return res;
}

/// `merge_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9928ca44ef7f4c5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id01084f3d128c4e7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id01084f3d128c4e7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_cost`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9c6e8adeb442da2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: bool) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0 = i49a101448e8aa1ce(l, lid0, live, x0);
	let t1: u64;
	if x2 {
		let t2 = i49a101448e8aa1ce(l, lid0, live, x1);
		t1 = t2.wrapping_add(128u64);
	} else {
		t1 = 0u64;
	}
	res = t0.wrapping_add(128u64).wrapping_add(t1);
	return res;
}

/// `i128_sub`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea16b1e97f0ac810(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let [mut x2_0, mut x2_8] = [Z2; 2];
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
	let mut t16 = Z1;
	let t17: R<1> = R([vandq_u32(live[0], t15[0])]);
	let t18: R<1> = R([vbicq_u32(live[0], t15[0])]);
	{
		let t19 = splat(1u32);
		t16 = R([vbslq_u32(t17[0], t19[0], t16[0])]);
	}
	{
		let t20 = Z1;
		t16 = R([vbslq_u32(t18[0], t20[0], t16[0])]);
	}
	let t21: R<1> = R([t16[0]]);
	x2_8 = t10 - cat_w(t21, Z1);
	let mut t22 = [[0u8; 16]; 8];
	let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t24 = core::mem::transmute::<R<2>, [u32; 16]>(x2_8);
	for j in 0..8 { (t22[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t23[8 + j] as u64) << 32 | t23[j] as u64); (t22[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `sk_clear`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `sk_vput`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1ff49f07fdfdc2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, mut x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<1> = R([t2[0]]);
		let t4: R<1> = R([vandq_u32(t3[0], vdupq_n_u32(255))]);
		let t5 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t6 = words1(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = shr64(x2, 7u64 as u32);
		x2 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t8[r], x2[r])));
	}
	let t9: R<1> = R([x2[0]]);
	let t10: R<1> = R([vandq_u32(t9[0], vdupq_n_u32(255))]);
	let t11 = splat(1u32);
	let t12: R<1> = R([vaddq_u32(x1[0], t11[0])]);
	let t13 = x1;
	x1 = t12;
	let t14 = words1(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `n_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea67eccbc5506dda(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

/// `sha_block`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieac529df256aa0ed(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<1>; 64] = [Z1; 64];
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z1; 18];
	let mut live = k;
	if !any(&live) { return; }
	if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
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
		let t0 = Z1;
		x8 = t0;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			let t1 = splat(x10);
			let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			{
				let t4 = splat(x10);
				let t5: R<1> = R([vaddq_u32(x2[0], t4[0])]);
				let t6: R<1> = R([t5[0]]);
				let t7 = x1 + cat_w(t6, Z1);
				let t8 = lda_u8(t7, t3);
				x11 = R([vbslq_u32(t3[0], t8[0], x11[0])]);
			}
			let t9: R<1> = R([vbicq_u32(live[0], t2[0])]);
			{
				let t10 = splat(x10);
				let t11: R<1> = R([vceqq_u32(t10[0], x3[0])]);
				let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
				{
					let t13 = splat(128u32);
					x11 = R([vbslq_u32(t12[0], t13[0], x11[0])]);
				}
				let t14: R<1> = R([vbicq_u32(t9[0], t11[0])]);
				{
					x11 = R([vbslq_u32(t14[0], t0[0], x11[0])]);
				}
			}
			let t15: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32((8u32 & 31) as i32))]);
			x8 = R([vorrq_u32(t15[0], x11[0])]);
			let t16 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t17 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t17] = R([vbslq_u32(live[0], x8[0], x6[t17][0])]);
		let t18 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t19 = splat(9u32);
	let t20: R<1> = R([vaddq_u32(x3[0], t19[0])]);
	let t21 = splat(63u32);
	let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
	x12 = R([vshlq_u32(t22[0], vdupq_n_s32(-6))]);
	let t23 = splat(x4.wrapping_add(1u32));
	let t24: R<1> = R([vceqq_u32(t23[0], x12[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	{
		let t26: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((29u32 & 31) as i32)))]);
		let t27 = 14u64.wrapping_mul(4u64) as usize / 4;
		x6[t27] = R([vbslq_u32(t25[0], t26[0], x6[t27][0])]);
		let t28: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((3u32 & 31) as i32))]);
		let t29 = 15u64.wrapping_mul(4u64) as usize / 4;
		x6[t29] = R([vbslq_u32(t25[0], t28[0], x6[t29][0])]);
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t30 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t31 = i3e781e8730a8d263(l, lid0, live, x6[t30], 7u32);
		let t32 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t33 = i3e781e8730a8d263(l, lid0, live, x6[t32], 18u32);
		let t34: R<1> = R([veorq_u32(t31[0], t33[0])]);
		let t35 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t36: R<1> = R([vshlq_u32(x6[t35][0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
		x14 = R([veorq_u32(t34[0], t36[0])]);
		let t37 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t38 = i3e781e8730a8d263(l, lid0, live, x6[t37], 17u32);
		let t39 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t40 = i3e781e8730a8d263(l, lid0, live, x6[t39], 19u32);
		let t41: R<1> = R([veorq_u32(t38[0], t40[0])]);
		let t42 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t43: R<1> = R([vshlq_u32(x6[t42][0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
		x15 = R([veorq_u32(t41[0], t43[0])]);
		let t44 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t45: R<1> = R([vaddq_u32(x6[t44][0], x14[0])]);
		let t46 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t47: R<1> = R([vaddq_u32(t45[0], x6[t46][0])]);
		let t48: R<1> = R([vaddq_u32(t47[0], x15[0])]);
		let t49 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t49] = R([vbslq_u32(live[0], t48[0], x6[t49][0])]);
		let t50 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	let t51 = iota(x0i);
	let t52 = ix_on(live, t51);
	x16 = ld_u32(x0b.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t52, 32);
	let t53 = ix_on(live, t51);
	x17 = ld_u32(x0b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t53, 32);
	let t54 = ix_on(live, t51);
	x18 = ld_u32(x0b.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t54, 32);
	let t55 = ix_on(live, t51);
	x19 = ld_u32(x0b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u8, t55, 32);
	let t56 = ix_on(live, t51);
	x20 = ld_u32(x0b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u8, t56, 32);
	let t57 = ix_on(live, t51);
	x21 = ld_u32(x0b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u8, t57, 32);
	let t58 = ix_on(live, t51);
	x22 = ld_u32(x0b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u8, t58, 32);
	let t59 = ix_on(live, t51);
	x23 = ld_u32(x0b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u8, t59, 32);
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t60 = i3e781e8730a8d263(l, lid0, live, x20, 6u32);
		let t61 = i3e781e8730a8d263(l, lid0, live, x20, 11u32);
		let t62: R<1> = R([veorq_u32(t60[0], t61[0])]);
		let t63 = i3e781e8730a8d263(l, lid0, live, x20, 25u32);
		x25 = R([veorq_u32(t62[0], t63[0])]);
		let t64: R<1> = R([vandq_u32(x20[0], x21[0])]);
		let t65: R<1> = R([vmvnq_u32(x20[0])]);
		let t66: R<1> = R([vandq_u32(t65[0], x22[0])]);
		x26 = R([veorq_u32(t64[0], t66[0])]);
		let t67: R<1> = R([vaddq_u32(x23[0], x25[0])]);
		let t68: R<1> = R([vaddq_u32(t67[0], x26[0])]);
		let t69 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t70: R<1> = R([vaddq_u32(t68[0], t69[0])]);
		let t71 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = R([vaddq_u32(t70[0], x6[t71][0])]);
		let t72 = i3e781e8730a8d263(l, lid0, live, x16, 2u32);
		let t73 = i3e781e8730a8d263(l, lid0, live, x16, 13u32);
		let t74: R<1> = R([veorq_u32(t72[0], t73[0])]);
		let t75 = i3e781e8730a8d263(l, lid0, live, x16, 22u32);
		x28 = R([veorq_u32(t74[0], t75[0])]);
		let t76: R<1> = R([vandq_u32(x16[0], x17[0])]);
		let t77: R<1> = R([vandq_u32(x16[0], x18[0])]);
		let t78: R<1> = R([veorq_u32(t76[0], t77[0])]);
		let t79: R<1> = R([vandq_u32(x17[0], x18[0])]);
		x29 = R([veorq_u32(t78[0], t79[0])]);
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = R([vaddq_u32(x19[0], x27[0])]);
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t80: R<1> = R([vaddq_u32(x27[0], x28[0])]);
		x16 = R([vaddq_u32(t80[0], x29[0])]);
		let t81 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t82 = ix_on(live, t51);
	let t83 = ld_u32(x0b.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t82, 32);
	let t84: R<1> = R([vaddq_u32(t83[0], x16[0])]);
	let t85 = words1(t51);
	stj_u32(live, t84, |j| (x0b.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t85[j] as usize * 32));
	let t86 = ix_on(live, t51);
	let t87 = ld_u32(x0b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t86, 32);
	let t88: R<1> = R([vaddq_u32(t87[0], x17[0])]);
	let t89 = words1(t51);
	stj_u32(live, t88, |j| (x0b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t89[j] as usize * 32));
	let t90 = ix_on(live, t51);
	let t91 = ld_u32(x0b.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t90, 32);
	let t92: R<1> = R([vaddq_u32(t91[0], x18[0])]);
	let t93 = words1(t51);
	stj_u32(live, t92, |j| (x0b.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t93[j] as usize * 32));
	let t94 = ix_on(live, t51);
	let t95 = ld_u32(x0b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u8, t94, 32);
	let t96: R<1> = R([vaddq_u32(t95[0], x19[0])]);
	let t97 = words1(t51);
	stj_u32(live, t96, |j| (x0b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 32));
	let t98 = ix_on(live, t51);
	let t99 = ld_u32(x0b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u8, t98, 32);
	let t100: R<1> = R([vaddq_u32(t99[0], x20[0])]);
	let t101 = words1(t51);
	stj_u32(live, t100, |j| (x0b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u8).add(t101[j] as usize * 32));
	let t102 = ix_on(live, t51);
	let t103 = ld_u32(x0b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u8, t102, 32);
	let t104: R<1> = R([vaddq_u32(t103[0], x21[0])]);
	let t105 = words1(t51);
	stj_u32(live, t104, |j| (x0b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u8).add(t105[j] as usize * 32));
	let t106 = ix_on(live, t51);
	let t107 = ld_u32(x0b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u8, t106, 32);
	let t108: R<1> = R([vaddq_u32(t107[0], x22[0])]);
	let t109 = words1(t51);
	stj_u32(live, t108, |j| (x0b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u8).add(t109[j] as usize * 32));
	let t110 = ix_on(live, t51);
	let t111 = ld_u32(x0b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u8, t110, 32);
	let t112: R<1> = R([vaddq_u32(t111[0], x23[0])]);
	let t113 = words1(t51);
	stj_u32(live, t112, |j| (x0b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u8).add(t113[j] as usize * 32));
}

/// `enc_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaedb899d4ed0fe0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>, x5: u32, x6: R<1>, x7: u32, arg5: *const u8) -> R<1> {
	let [mut x9, mut x10, mut x11] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x3i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x3b as *const u8, t1, 64);
	let t3 = Z1;
	let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
	let t5 = words1(t4);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x3b.wrapping_add(4u64 as usize) as *const u8, t6, 64);
	let t8 = splat(4u32);
	let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
	let t10 = words1(t9);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x3b.wrapping_add(16u64 as usize) as *const u8, t11, 64);
	let t13 = splat(8u32);
	let t14: R<1> = R([vaddq_u32(x2[0], t13[0])]);
	let t15 = words1(t14);
	stj_u32(live, t12, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x3b.wrapping_add(8u64 as usize) as *const u8, t16, 64);
	let t18 = splat(12u32);
	let t19: R<1> = R([vaddq_u32(x2[0], t18[0])]);
	let t20 = words1(t19);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	let t21 = ix_on(live, t0);
	let t22 = ld_u32(x3b.wrapping_add(12u64 as usize) as *const u8, t21, 64);
	let t23 = splat(16u32);
	let t24: R<1> = R([vaddq_u32(x2[0], t23[0])]);
	let t25 = words1(t24);
	stj_u32(live, t22, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
	let t26: R<1> = R([vaddq_u32(x2[0], t23[0])]);
	let t27: R<1> = R([vaddq_u32(t26[0], t8[0])]);
	let t28 = words1(t27);
	stj_u32(live, t3, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = ix_on(live, t0);
	let t30 = ld_u64(x3b.wrapping_add(24u64 as usize) as *const u8, t29, 64);
	let t31 = splat(24u32);
	let t32: R<1> = R([vaddq_u32(x2[0], t31[0])]);
	let t33 = words1(t32);
	stj_u64(live, t30, |j| (x0 as *mut u8).add(t33[j] as usize * 1));
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x3b.wrapping_add(32u64 as usize) as *const u8, t34, 64);
	let t36 = splat(32u32);
	let t37: R<1> = R([vaddq_u32(x2[0], t36[0])]);
	let t38 = words1(t37);
	stj_u64(live, t35, |j| (x0 as *mut u8).add(t38[j] as usize * 1));
	let t39 = ix_on(live, t0);
	let t40 = ld_u64(x3b.wrapping_add(40u64 as usize) as *const u8, t39, 64);
	let t41 = splat(40u32);
	let t42: R<1> = R([vaddq_u32(x2[0], t41[0])]);
	let t43 = words1(t42);
	stj_u64(live, t40, |j| (x0 as *mut u8).add(t43[j] as usize * 1));
	let t44 = splat(48u32);
	let t45: R<1> = R([vaddq_u32(x2[0], t44[0])]);
	i2fda202160dbcb07(l, lid0, live, x0, t45, t3, t3, 8u32);
	let t46 = splat(56u32);
	let t47: R<1> = R([vaddq_u32(x2[0], t46[0])]);
	i2fda202160dbcb07(l, lid0, live, x0, t47, t3, t3, 8u32);
	let t48 = ix_on(live, t0);
	let t49 = ld_u32(x3b as *const u8, t48, 64);
	let t50: R<1> = R([vceqq_u32(t49[0], t3[0])]);
	let t51: R<1> = R([vandq_u32(t50[0], live[0])]);
	if any(&t51) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t52 = ix_on(live, t0);
	let t53 = ld_u64(x3b.wrapping_add(48u64 as usize) as *const u8, t52, 64);
	x9 = R([t53[0]]);
	let t54 = ix_on(live, t0);
	let t55 = ld_u64(x3b.wrapping_add(56u64 as usize) as *const u8, t54, 64);
	x10 = R([t55[0]]);
	let t56: R<1> = R([vaddq_u32(x9[0], x10[0])]);
	let t57: R<1> = R([vmulq_u32(t13[0], t56[0])]);
	x11 = i54fb8c1b97ac96db(l, lid0, live, arg5, 1u32, t57, t13);
	let t58 = splat(4294967295u32);
	let t59: R<1> = R([vceqq_u32(x11[0], t58[0])]);
	let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
	{
		let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t60[0], t61[0], res[0])]);
		live = R([vbicq_u32(live[0], t60[0])]);
	}
	if any(&live) {
		let t62: R<1> = R([vaddq_u32(x2[0], t44[0])]);
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t62);
			let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
			let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let mut t67 = t63;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t64[j], t65[j], t66[j], 8u32);
			}
		} else {
			i2fda202160dbcb07(l, lid0, live, x0, t62, x11, x9, 8u32);
		}
		let t68 = bits(&live);
		if t68.count_ones() <= 2 {
			let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t70 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let t71 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t72 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t73 = t68;
			while t73 != 0 {
				let j = t73.trailing_zeros() as usize;
				t73 &= t73 - 1;
				icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t69[j], t70[j], 0u32, t71[j], x5, t72[j], x7);
			}
		} else {
			i91c9cea29e1987fd(l, lid0, live, x1, x2, x9, 0u32, x4, x5, x6, x7);
		}
		let t74: R<1> = R([vceqq_u32(x10[0], t3[0])]);
		let t75: R<1> = R([vandq_u32(t74[0], live[0])]);
		if any(&t75) {
			let t76 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t76[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t77: R<1> = R([vaddq_u32(x2[0], t46[0])]);
			let t78: R<1> = R([vmulq_u32(t13[0], x9[0])]);
			let t79: R<1> = R([vaddq_u32(x11[0], t78[0])]);
			let t80 = bits(&live);
			if t80.count_ones() <= 2 {
				let t81 = core::mem::transmute::<R<1>, [u32; 8]>(t77);
				let t82 = core::mem::transmute::<R<1>, [u32; 8]>(t79);
				let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
				let mut t84 = t80;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t81[j], t82[j], t83[j], 8u32);
				}
			} else {
				i2fda202160dbcb07(l, lid0, live, x0, t77, t79, x10, 8u32);
			}
			let t85 = bits(&live);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
				let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t90 = t85;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t86[j], t87[j], 1u32, t88[j], x5, t89[j], x7);
				}
			} else {
				i91c9cea29e1987fd(l, lid0, live, x1, x2, x10, 1u32, x4, x5, x6, x7);
			}
			let t91 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t91[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ic_data`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebac7ddb61a85bb8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(48u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	res = x0 + cat_w(t2, Z1);
	return res;
}

/// `k0_pass_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec3a0f24bdb004a2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib9ef19a143871f0d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib9ef19a143871f0d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ix_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec3ba04f45d115fc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x7[0])]);
	let t2: R<1> = R([vaddq_u32(x8[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x3 + cat_w(t3, Z1);
	let t5 = lda_u32(t4, live);
	let t6 = x1 + splat64(x2 as u64);
	let t7 = lda_u32(t6, live);
	let t8 = i96f153bdd90fb273(l, lid0, live, x0b, x0i, x3, x8, x6, t7, x7);
	let t9: R<1> = R([vmulq_u32(t0[0], t8[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t5);
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec7d8b25d6ee4b51(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iff259f092900a0ad(l, lid0, live, x0, x1, x2);
	let t1 = i8606449c724b172b(l, lid0, live, x0, t0);
	res = ie6dfbb56dc12d7be(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `phase_encruns`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iece9fc655fd34998(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12] = [Z1; 9];
	let [mut x11, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 184);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcgtq_u32(t2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t8, 184);
		t5 = R([vbslq_u32(t6[0], t9[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x2 = t5;
	let t10 = iota(x1);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(8 * r), t10[r]); vst1q_u32(t11y.as_mut_ptr().add(8 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t11x.as_ptr().add(0))]);
	let mut t12x = [0u32; 8];
	let mut t12y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t12x.as_mut_ptr().add(8 * r), t10[r]); vst1q_u32(t12y.as_mut_ptr().add(8 * r), x2[r]); }
	for j in 0..8 { t12x[j] = (t12x[j] as u32).checked_rem(t12y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t12x.as_ptr().add(0))]);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(68u64 as usize) as *const u8, t13, 184);
	let t15: R<1> = R([vaddq_u32(t14[0], x3[0])]);
	let t16 = Z1;
	let t17 = i8edce1dafe3b507a(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t15, t16, t16);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(52u64 as usize) as *const u8, t18, 184);
	let t20 = splat(4u32);
	let t21: R<1> = R([vmulq_u32(t20[0], x3[0])]);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t22, 184);
	let t24: R<1> = R([vaddq_u32(t23[0], t3[0])]);
	let t25: R<1> = R([vmulq_u32(t21[0], t24[0])]);
	x6 = R([vaddq_u32(t19[0], t25[0])]);
	let t26 = ix_on(live, t0);
	let t27 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(56u64 as usize) as *const u8, t26, 184);
	let t28 = splat(8u32);
	let t29: R<1> = R([vmulq_u32(t28[0], x3[0])]);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t30, 184);
	let t32: R<1> = R([vmulq_u32(t29[0], t31[0])]);
	x7 = R([vaddq_u32(t27[0], t32[0])]);
	let t33: R<1> = R([vceqq_u32(x4[0], t16[0])]);
	let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
	if any(&t34) {
		let t35 = ix_on(t34, t0);
		let t36 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t35, 184);
		let t37 = ix_on(t34, t0);
		let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 184);
		let t39 = ix_on(t34, t0);
		let t40 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t39, 184);
		let t41 = ix_on(t34, t0);
		let t42 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(68u64 as usize) as *const u8, t41, 184);
		let t43: R<1> = R([vaddq_u32(t42[0], x3[0])]);
		let t44: R<1>;
		let t45 = bits(&t34);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = (x0b.wrapping_add(72u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184));
				let t50 = ie943971df8d11813(l, lid0, splat(u32::MAX), t49, t46[j], 0u32, 0u32);
				t47[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
		} else {
			t44 = i4b515f2edafd1adb(l, lid0, t34, x0b.wrapping_add(72u64 as usize), x0i, t43, t16, t16);
		}
		let t51 = splat(56u32);
		let t52: R<1> = R([vaddq_u32(t44[0], t51[0])]);
		let t53: R<1> = R([t52[0]]);
		let t54 = t40 + cat_w(t53, Z1);
		let t55 = lda_u32(t54, t34);
		let t56: R<1> = R([vmulq_u32(t20[0], t55[0])]);
		let t57: R<1> = R([vaddq_u32(x6[0], t56[0])]);
		let t58: R<1> = R([t57[0]]);
		let t59 = t38 + cat_w(t58, Z1);
		sta_u32(t59, t34, t36);
	}
	let t60 = splat(128u32);
	x8 = R([vmulq_u32(x4[0], t60[0])]);
	let t61 = ix_on(live, t0);
	let t62 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t61, 184);
	let t63: R<1> = R([vaddq_u32(x8[0], t60[0])]);
	x9 = i64966da535ac2d9c(l, lid0, live, t62, t63);
	let t64: R<1> = R([vcgeq_u32(x8[0], x9[0])]);
	let t65: R<1> = R([vandq_u32(live[0], t64[0])]);
	{
		live = R([vbicq_u32(live[0], t65[0])]);
	}
	if any(&live) {
		let t66 = ix_on(live, t0);
		let t67 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t66, 184);
		let t68 = ix_on(live, t0);
		let t69 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(68u64 as usize) as *const u8, t68, 184);
		let t70: R<1> = R([vaddq_u32(t69[0], x3[0])]);
		let t71 = i677e160a51be405f(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t70, x4, t16);
		let t72 = splat(60u32);
		let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
		let t74: R<1> = R([t73[0]]);
		let t75 = t67 + cat_w(t74, Z1);
		x10 = lda_u32(t75, live);
		let t76: R<1> = R([vcgtq_u32(x8[0], t16[0])]);
		let mut t77 = Z2;
		let t78: R<1> = R([vandq_u32(live[0], t76[0])]);
		let t79: R<1> = R([vbicq_u32(live[0], t76[0])]);
		if any(&t78) {
			let t80: R<1> = R([vsubq_u32(x8[0], t3[0])]);
			let t81 = i31aff905734df689(l, lid0, t78, x0b, x0i, t17.as_ptr() as *const u8, 0u32, t80);
			t77 = R(core::array::from_fn(|r| vbslq_u32(t78[0], t81[r], t77[r])));
		}
		{
			let t82 = splat64(0i64 as u64);
			t77 = R(core::array::from_fn(|r| vbslq_u32(t79[0], t82[r], t77[r])));
		}
		x11 = t77;
		x12 = x8;
		let mut t83 = live;
		loop {
			let t84: R<1> = R([vcltq_u32(x12[0], x9[0])]);
			t83 = R([vandq_u32(t83[0], t84[0])]);
			if !any(&t83) { break; }
			x13 = i31aff905734df689(l, lid0, t83, x0b, x0i, t17.as_ptr() as *const u8, 0u32, x12);
			let t85: R<1> = R([vceqq_u32(x12[0], t16[0])]);
			let t86 = ne64(x13, x11);
			let t87: R<1> = R([vorrq_u32(t85[0], t86[0])]);
			let t88: R<1> = R([vandq_u32(t83[0], t87[0])]);
			if any(&t88) {
				let t89 = ix_on(t88, t0);
				let t90 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t89, 184);
				let t91: R<1> = R([vmulq_u32(t20[0], x10[0])]);
				let t92: R<1> = R([vaddq_u32(x6[0], t91[0])]);
				let t93: R<1> = R([t92[0]]);
				let t94 = t90 + cat_w(t93, Z1);
				sta_u32(t94, t88, x12);
				let t95 = ix_on(t88, t0);
				let t96 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t95, 184);
				let t97: R<1> = R([vmulq_u32(t28[0], x10[0])]);
				let t98: R<1> = R([vaddq_u32(x7[0], t97[0])]);
				let t99: R<1> = R([t98[0]]);
				let t100 = t96 + cat_w(t99, Z1);
				sta_u64(t100, t88, x13);
				let t101 = x10;
				x10 = R([vsubq_u32(x10[0], t88[0])]);
			}
			x11 = x13;
			let t102: R<1> = R([vandq_u32(t83[0], live[0])]);
			let t103: R<1> = R([vaddq_u32(x12[0], t3[0])]);
			let t104 = x12;
			x12 = t103;
		}
	}
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied1403fe4c287308(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z2;
	x4 = i1949ce74b563d1ed(l, lid0, live, x0, x1, x2);
	x5 = i232915115eac4db6(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = i23d466352d98c3fc(l, lid0, live, x4);
	let t0 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<2>;
	if ((x7) == (x6)) {
		let t2: R<2>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 16];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = ibda2be0d5585d43e(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[8 + j] = (t7 >> 32) as u32;
		}
		t2 = core::mem::transmute::<[u32; 16], R<2>>(t4);
		t1 = t2;
	} else {
		t1 = splat64(x7);
	}
	res = t1;
	return res;
}

/// `delta_sort_from`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied48224a11c59d7f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x3;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `ord_passes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedb8ce0982f937db(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `docs_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb8262966b3b5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb92724043aa38(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `merge_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedf8a56e6a84bc79(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_t_hop`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee3a3e14b9716773(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vaddq_u32(x2[0], x3[0])]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	let t3 = i1ffe33dbef75b232(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = idac1e0f63776b4cc(l, lid0, live, t3, t5);
	let t7: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	res = i1ffe33dbef75b232(l, lid0, live, t6, t7);
	return res;
}

/// `k0_pass_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee4141e619e8a1aa(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, x2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0: u32;
	if (((x6.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		t0 = 0u32;
	} else {
		t0 = i6874341529fc457a(l, lid0, live, x6, x9);
	}
	res = t0;
	return res;
}


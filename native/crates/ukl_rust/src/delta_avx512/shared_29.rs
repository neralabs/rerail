//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_encplan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8874efe53d5061c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, arg5: *const u8) {
	let mut x18 = [0u8; 64];
	let mut x19 = [0u8; 64];
	let mut x28 = [0u8; 12];
	let mut x29 = [0u8; 12];
	let mut x36 = [0u8; 64];
	let mut x37 = [0u8; 64];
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
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let [mut x9, mut x26, mut x31, mut x35] = [Z1; 4];
	let [mut x30, mut x33, mut x24_0, mut x24_8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(32usize).wrapping_add(184usize) as *const *const u8).read_unaligned();
	((x0.wrapping_add(240usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(240usize).wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(0u32);
	((x0.wrapping_add(240usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(240usize).wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < (x0.wrapping_add(240usize).wrapping_add(76usize) as *const u32).read_unaligned()) { break; }
		x5 = 0u32;
		loop {
			if !(x5 < 2u32) { break; }
			let t0 = i5bbb94840f076e1b(l, lid0, live, x0.wrapping_add(240usize), x4, x5);
			let t1 = i99c9e386671eeeeb(l, lid0, live, x0.wrapping_add(240usize), x4, x5);
			i48b3af9a4538dede(l, lid0, live, x0, t0.as_ptr(), t1);
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = (x1.wrapping_add(392usize) as *const u64).read_unaligned() as u32;
	if (((x0.wrapping_add(240usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		x7 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(8u32), 4u32);
		x8 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(if x8 < (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
					t8[j] = t10;
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				let t11 = idbd574e8f70b9cd0(l, lid0, t4, x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
				t6 = splat(t11);
			}
			x9 = t6;
			x10 = 0u32;
			let mut t12 = t4;
			loop {
				let t13 = splat(if x10 < (x0.wrapping_add(240usize).wrapping_add(96usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t12 = R([vandq_u32(t12[0], t13[0])]);
				if !any(&t12) { break; }
				let t14 = splat(x10.wrapping_mul(64u32));
				let t15: R<1> = R([vaddq_u32(x9[0], t14[0])]);
				let t16: R<1>;
				let t17 = bits(&t12);
				if t17.count_ones() <= 2 {
					let mut t18 = [0u32; 16];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x8, x10, 0u32);
						t18[j] = t20;
					}
					t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
				} else {
					let t21 = ie943971df8d11813(l, lid0, t12, x0.wrapping_add(240usize), x8, x10, 0u32);
					t16 = splat(t21);
				}
				let t22 = ia90367d3ff682fa3(l, lid0, t12, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t16);
				let t23 = Z1;
				let t24 = i481585557fd22d36(l, lid0, t12, x1, x0.wrapping_add(240usize), t15, t22.as_ptr(), t23, x8, t23, x10, arg5);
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
			let t32 = splat(if x13 < (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t31 = R([vandq_u32(t31[0], t32[0])]);
			if !any(&t31) { break; }
			let mut t33 = Z1;
			x14 = x11.wrapping_add(x13.wrapping_mul(136u32));
			if (((x0.wrapping_add(240usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (3u32)) {
				x15 = (x0.wrapping_add(240usize).wrapping_add(76usize) as *const u32).read_unaligned().wrapping_add(x13);
				let t34: R<1>;
				let t35 = bits(&t31);
				if t35.count_ones() <= 2 {
					let mut t36 = [0u32; 16];
					let mut t37 = t35;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t36[j] = t38;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
				} else {
					let t39 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(240usize), x13, 0u32, 0u32);
					t34 = splat(t39);
				}
				let t40 = ib58a6508ce371302(l, lid0, t31, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t34);
				let t41: R<1>;
				let t42 = bits(&t31);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 16];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
						let t46 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), t45, 0u32, 0u32);
						t43[j] = t46;
					}
					t41 = core::mem::transmute::<[u32; 16], R<1>>(t43);
				} else {
					let t47: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
					let t48 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(240usize), t47, 0u32, 0u32);
					t41 = splat(t48);
				}
				let t49 = splat(56u32);
				let t50: R<1> = R([vaddq_u32(t41[0], t49[0])]);
				let t51 = ix_on(t31, t50);
				let t52 = ld_u32((x0.wrapping_add(240usize) as *const *const u8).read_unaligned() as *const u8, t51, 1);
				let t53 = i8be4a6c8af5a3be8(l, lid0, t31, t40.as_ptr(), t52);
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
				let t73 = i675a4efba338736e(l, lid0, t31, x1, x0.wrapping_add(240usize), t72, t53.as_ptr() as *const u8, 0u32, t59, x13, t67, 0u32, arg5);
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
					let mut t80 = [0u32; 16];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					let t83 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
					t78 = splat(t83);
				}
				let t84 = ia90367d3ff682fa3(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t78);
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
				x20 = 0u32;
				x21 = 0u32;
				x22 = 0u32;
				x23 = 0u32;
				let t85: R<1>;
				let t86 = bits(&t77);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 16];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t87[j] = t89;
					}
					t85 = core::mem::transmute::<[u32; 16], R<1>>(t87);
				} else {
					let t90 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
					t85 = splat(t90);
				}
				let t91 = ib58a6508ce371302(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t85);
				let t92 = splat64((t91.as_ptr() as *const i64).read_unaligned() as u64);
				x24_0 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t92[r], x24_0[r])));
				let t93 = splat64((t91.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
				x24_8 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t93[r], x24_8[r])));
				x25 = (x0.wrapping_add(240usize).wrapping_add(64usize) as *const u32).read_unaligned();
				let t94: R<1>;
				let t95 = bits(&t77);
				if t95.count_ones() <= 2 {
					let mut t96 = [0u32; 16];
					let mut t97 = t95;
					while t97 != 0 {
						let j = t97.trailing_zeros() as usize;
						t97 &= t97 - 1;
						let t98 = i59c15114f03ac938(l, lid0, splat(u32::MAX), x3, (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
						t96[j] = t98;
					}
					t94 = core::mem::transmute::<[u32; 16], R<1>>(t96);
				} else {
					let t99 = i59c15114f03ac938(l, lid0, t77, x3, (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
					t94 = splat(t99);
				}
				x26 = t94;
				let mut t100 = splat(if x25 > 16u32 { u32::MAX } else { 0 });
				if (((x25) > (16u32))) {
					t100 = ge64s(x24_8, x24_0);
				}
				let t101 = x24_8 - x24_0;
				let t102 = ge64(t101, splat64(1u64.wrapping_shl(18u64 as u32)));
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let t104: R<1> = R([vandq_u32(t103[0], t77[0])]);
				if any(&t104) {
					x27 = 3u32;
					if any(&t77) { core::ptr::write_bytes((x28.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
					if any(&t77) { ((x28.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1u32); }
					if any(&t77) { ((x28.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(3u32); }
					if any(&t77) { ((x28.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32); }
					if any(&t77) { core::ptr::write_bytes((x29.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
					if any(&t77) { ((x29.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32); }
					if any(&t77) { ((x29.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32); }
					if any(&t77) { ((x29.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32); }
					let t105: R<1>;
					let t106 = bits(&t77);
					if t106.count_ones() <= 2 {
						let mut t107 = [0u32; 16];
						let mut t108 = t106;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
							t107[j] = t109;
						}
						t105 = core::mem::transmute::<[u32; 16], R<1>>(t107);
					} else {
						let t110 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t105 = splat(t110);
					}
					let t111 = i25c9c020d676ca3c(l, lid0, t77, x0, x13, 0u32, x25, t105);
					let t112 = i5bcde9d91a39d916(l, lid0, t77, t111.as_ptr(), 4294967295u32);
					let t113 = i6a3b36628f030456(l, lid0, t77, t112.as_ptr());
					let t114: R<2>;
					let t115 = bits(&t77);
					if t115.count_ones() <= 2 {
						let mut t116 = [0u32; 32];
						let mut t117 = t115;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118 = i49a101448e8aa1ce(l, lid0, splat(u32::MAX), t113.as_ptr());
							let t119: u64 = t118;
							t116[j] = t119 as u32;
							t116[16 + j] = (t119 >> 32) as u32;
						}
						t114 = core::mem::transmute::<[u32; 32], R<2>>(t116);
					} else {
						let t120 = i49a101448e8aa1ce(l, lid0, t77, t113.as_ptr());
						t114 = splat64(t120);
					}
					let t121 = t114 + splat64(128u64);
					x30 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t121[r], x30[r])));
					let t122 = Z1;
					let t123: R<1> = R([vcneq_u32(x26[0], t122[0])]);
					let t124: R<1> = R([vandq_u32(t77[0], t123[0])]);
					let mut t125: R<1> = t123;
					if any(&t124) {
						let t126: R<1>;
						let t127 = bits(&t124);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 16];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = ide7045beae85fe5d(l, lid0, splat(u32::MAX), x0, x13, x25);
								t128[j] = vgetq_lane_u32::<0>(t130[0]);
							}
							t126 = core::mem::transmute::<[u32; 16], R<1>>(t128);
						} else {
							t126 = ide7045beae85fe5d(l, lid0, t124, x0, x13, x25);
						}
						t125 = R([vbslq_u32(t124[0], t126[0], t125[0])]);
					}
					x31 = t125;
					x32 = 0u32;
					't131: loop {
						if !(x32 < 3u32) { break; }
						't132: {
							let t133: R<1> = R([vceqq_u32(x26[0], t122[0])]);
							let t134: R<1> = R([vandq_u32(vdupq_n_u32(if x32 > 0u32 { u32::MAX } else { 0 }), t133[0])]);
							let t135 = splat(2u32);
							let t136: R<1> = R([vcneq_u32(x26[0], t135[0])]);
							let t137: R<1> = R([vandq_u32(vdupq_n_u32(if x32 == 1u32 { u32::MAX } else { 0 }), t136[0])]);
							let t138: R<1> = R([vandq_u32(t137[0], x31[0])]);
							let t139: R<1> = R([vorrq_u32(t134[0], t138[0])]);
							let t140: R<1> = R([vandq_u32(t139[0], t77[0])]);
							if any(&t140) {
								break 't132;
							}
							let t141 = splat64(0u64);
							x33 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t141[r], x33[r])));
							x34 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x32 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							loop {
								if !(x34 < ((x29.as_mut_ptr() as *const u8).wrapping_add((x32 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
								let t142: R<1>;
								let t143 = bits(&t77);
								if t143.count_ones() <= 2 {
									let mut t144 = [0u32; 16];
									let mut t145 = t143;
									while t145 != 0 {
										let j = t145.trailing_zeros() as usize;
										t145 &= t145 - 1;
										let t146 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, x34);
										t144[j] = t146;
									}
									t142 = core::mem::transmute::<[u32; 16], R<1>>(t144);
								} else {
									let t147 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, x34);
									t142 = splat(t147);
								}
								let t148 = i25c9c020d676ca3c(l, lid0, t77, x0, x13, x34, x25, t142);
								let t149 = i5bcde9d91a39d916(l, lid0, t77, t148.as_ptr(), 4294967295u32);
								let t150 = i6a3b36628f030456(l, lid0, t77, t149.as_ptr());
								let t151: R<2>;
								let t152 = bits(&t77);
								if t152.count_ones() <= 2 {
									let mut t153 = [0u32; 32];
									let mut t154 = t152;
									while t154 != 0 {
										let j = t154.trailing_zeros() as usize;
										t154 &= t154 - 1;
										let t155 = i49a101448e8aa1ce(l, lid0, splat(u32::MAX), t150.as_ptr());
										let t156: u64 = t155;
										t153[j] = t156 as u32;
										t153[16 + j] = (t156 >> 32) as u32;
									}
									t151 = core::mem::transmute::<[u32; 32], R<2>>(t153);
								} else {
									let t157 = i49a101448e8aa1ce(l, lid0, t77, t150.as_ptr());
									t151 = splat64(t157);
								}
								let t158 = t151 + splat64(128u64);
								let t159 = x33 + t158;
								x33 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t159[r], x33[r])));
								let t160 = x34;
								x34 = x34.wrapping_add(1u32);
							}
							let t161 = lt64(x33, x30);
							let t162: R<1> = R([vandq_u32(t161[0], t77[0])]);
							if any(&t162) {
								x30 = R(core::array::from_fn(|r| vbslq_u32(t77[0], x33[r], x30[r])));
								x27 = x32;
							}
						}
						let t163 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					let t164: R<1>;
					let t165 = bits(&t77);
					if t165.count_ones() <= 2 {
						let mut t166 = [0u32; 16];
						let mut t167 = t165;
						while t167 != 0 {
							let j = t167.trailing_zeros() as usize;
							t167 &= t167 - 1;
							let t168 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
							t166[j] = t168;
						}
						t164 = core::mem::transmute::<[u32; 16], R<1>>(t166);
					} else {
						let t169 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t164 = splat(t169);
					}
					let t170 = splat(88u32);
					let t171: R<1> = R([vaddq_u32(t164[0], t170[0])]);
					let t172 = ix_on(t77, t171);
					let t173 = ld_u32((x0.wrapping_add(240usize) as *const *const u8).read_unaligned() as *const u8, t172, 1);
					x35 = R([vcneq_u32(t173[0], t122[0])]);
					let t174 = splat(2u32);
					let t175: R<1> = R([vcneq_u32(x26[0], t174[0])]);
					let t176: R<1> = R([vandq_u32(vdupq_n_u32(if x27 == 1u32 { u32::MAX } else { 0 }), t175[0])]);
					let t177: R<1> = R([vandq_u32(t176[0], x35[0])]);
					let t178: R<1> = R([vmvnq_u32(t177[0])]);
					let t179: R<1> = R([vandq_u32(vdupq_n_u32(if x27 < 3u32 { u32::MAX } else { 0 }), t178[0])]);
					let t180: R<1> = R([vandq_u32(t179[0], t77[0])]);
					if any(&t180) {
						let t181: R<1>;
						let t182 = bits(&t77);
						if t182.count_ones() <= 2 {
							let mut t183 = [0u32; 16];
							let mut t184 = t182;
							while t184 != 0 {
								let j = t184.trailing_zeros() as usize;
								t184 &= t184 - 1;
								let t185: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t186 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, t185);
								t183[j] = t186;
							}
							t181 = core::mem::transmute::<[u32; 16], R<1>>(t183);
						} else {
							let t187: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t188 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, t187);
							t181 = splat(t188);
						}
						let t189 = ia90367d3ff682fa3(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t181);
						if any(&t77) { core::ptr::copy(t189.as_ptr(), (x36.as_mut_ptr() as *const u8) as *mut u8, 64); }
						let t190: *const u8;
						if ((x27) == (1u32)) {
							t190 = x36.as_mut_ptr() as *const u8;
						} else {
							let t191: R<1>;
							let t192 = bits(&t77);
							if t192.count_ones() <= 2 {
								let mut t193 = [0u32; 16];
								let mut t194 = t192;
								while t194 != 0 {
									let j = t194.trailing_zeros() as usize;
									t194 &= t194 - 1;
									let t195: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
									let t196 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, t195);
									t193[j] = t196;
								}
								t191 = core::mem::transmute::<[u32; 16], R<1>>(t193);
							} else {
								let t197: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
								let t198 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, t197);
								t191 = splat(t198);
							}
							let t199 = ia90367d3ff682fa3(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t191);
							t190 = t199.as_ptr();
						}
						let t200: *const u8;
						if ((x27) == (1u32)) {
							t200 = x36.as_mut_ptr() as *const u8;
						} else {
							let t201: R<1>;
							let t202 = bits(&t77);
							if t202.count_ones() <= 2 {
								let mut t203 = [0u32; 16];
								let mut t204 = t202;
								while t204 != 0 {
									let j = t204.trailing_zeros() as usize;
									t204 &= t204 - 1;
									let t205: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
									let t206 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, t205);
									t203[j] = t206;
								}
								t201 = core::mem::transmute::<[u32; 16], R<1>>(t203);
							} else {
								let t207: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
								let t208 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, t207);
								t201 = splat(t208);
							}
							let t209 = ia90367d3ff682fa3(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t201);
							t200 = t209.as_ptr();
						}
						if any(&t77) { core::ptr::copy(t200, (x37.as_mut_ptr() as *const u8) as *mut u8, 64); }
						let t210: R<2>;
						let t211 = bits(&t77);
						if t211.count_ones() <= 2 {
							let mut t212 = [0u32; 32];
							let mut t213 = t211;
							while t213 != 0 {
								let j = t213.trailing_zeros() as usize;
								t213 &= t213 - 1;
								let t214 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), x36.as_mut_ptr() as *const u8, x37.as_mut_ptr() as *const u8, x27 != 1u32);
								let t215: u64 = t214;
								t212[j] = t215 as u32;
								t212[16 + j] = (t215 >> 32) as u32;
							}
							t210 = core::mem::transmute::<[u32; 32], R<2>>(t212);
						} else {
							let t216 = ie9c6e8adeb442da2(l, lid0, t77, x36.as_mut_ptr() as *const u8, x37.as_mut_ptr() as *const u8, x27 != 1u32);
							t210 = splat64(t216);
						}
						let t217: R<2>;
						let t218 = bits(&t77);
						if t218.count_ones() <= 2 {
							let mut t219 = [0u32; 32];
							let mut t220 = t218;
							while t220 != 0 {
								let j = t220.trailing_zeros() as usize;
								t220 &= t220 - 1;
								let t221 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
								let t222: u64 = t221;
								t219[j] = t222 as u32;
								t219[16 + j] = (t222 >> 32) as u32;
							}
							t217 = core::mem::transmute::<[u32; 32], R<2>>(t219);
						} else {
							let t223 = ie9c6e8adeb442da2(l, lid0, t77, t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
							t217 = splat64(t223);
						}
						let t224 = lt64(t210, t217);
						let t225: R<1> = R([vandq_u32(t224[0], t77[0])]);
						if any(&t225) {
							if any(&t77) { core::ptr::copy(x36.as_mut_ptr() as *const u8, (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
							if any(&t77) { core::ptr::copy(x37.as_mut_ptr() as *const u8, (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
							let t226: u32;
							if ((x27) == (1u32)) {
								t226 = 0u32;
							} else {
								t226 = 18u32;
							}
							x20 = t226;
							let t227: u32;
							if ((x27) == (0u32)) {
								t227 = 0u32;
							} else {
								t227 = 1u32;
							}
							x21 = t227;
							x22 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t228: u32;
							if ((x27) == (1u32)) {
								t228 = 0u32;
							} else {
								t228 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
							}
							x23 = t228;
						}
					}
				}
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(x20); }
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x21); }
				let t229 = i5f131b60de2222c0(l, lid0, t77, x1, x0.wrapping_add(240usize), x14.wrapping_add(8u32), x18.as_mut_ptr() as *const u8, 0u32, x13, x22, 0u32, arg5);
				let t230: R<1> = R([vmvnq_u32(t229[0])]);
				let t231: R<1> = R([vandq_u32(t77[0], t230[0])]);
				{
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t33[0])]);
				if any(&t232) {
					let mut t233 = splat(if x20 != 0u32 { u32::MAX } else { 0 });
					if (((x20) != (0u32))) {
						let t234 = i5f131b60de2222c0(l, lid0, t232, x1, x0.wrapping_add(240usize), x14.wrapping_add(72u32), x19.as_mut_ptr() as *const u8, 0u32, x13, x23, 0u32, arg5);
						t233 = R([vmvnq_u32(t234[0])]);
					}
					let t235: R<1> = R([vandq_u32(t232[0], t233[0])]);
					{
						live = R([vbicq_u32(live[0], t235[0])]);
					}
				}
			}
			let t236: R<1> = R([vandq_u32(t31[0], live[0])]);
			let t237 = x13;
			x13 = x13.wrapping_add(1u32);
			t31 = R([vandq_u32(t31[0], live[0])]);
		}
		if any(&live) {
			x38 = 0u32;
			let mut t238 = live;
			loop {
				let t239 = splat(if x38 < (x0.wrapping_add(240usize).wrapping_add(76usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t238 = R([vandq_u32(t238[0], t239[0])]);
				if !any(&t238) { break; }
				x39 = x12.wrapping_add(x38.wrapping_mul(200u32));
				let t240: R<1>;
				let t241 = bits(&t238);
				if t241.count_ones() <= 2 {
					let mut t242 = [0u32; 16];
					let mut t243 = t241;
					while t243 != 0 {
						let j = t243.trailing_zeros() as usize;
						t243 &= t243 - 1;
						let t244 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x38, 0u32);
						t242[j] = t244;
					}
					t240 = core::mem::transmute::<[u32; 16], R<1>>(t242);
				} else {
					let t245 = i99c9e386671eeeeb(l, lid0, t238, x0.wrapping_add(240usize), x38, 0u32);
					t240 = splat(t245);
				}
				let t246 = ia90367d3ff682fa3(l, lid0, t238, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t240);
				let t247 = i5f131b60de2222c0(l, lid0, t238, x1, x0.wrapping_add(240usize), x39.wrapping_add(8u32), t246.as_ptr(), 1u32, x38, 0u32, 0u32, arg5);
				let t248: R<1> = R([vmvnq_u32(t247[0])]);
				let t249: R<1> = R([vandq_u32(t238[0], t248[0])]);
				{
					live = R([vbicq_u32(live[0], t249[0])]);
				}
				let t250: R<1> = R([vandq_u32(t238[0], live[0])]);
				if any(&t250) {
					let t251: R<1>;
					let t252 = bits(&t250);
					if t252.count_ones() <= 2 {
						let mut t253 = [0u32; 16];
						let mut t254 = t252;
						while t254 != 0 {
							let j = t254.trailing_zeros() as usize;
							t254 &= t254 - 1;
							let t255 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x38, 1u32);
							t253[j] = t255;
						}
						t251 = core::mem::transmute::<[u32; 16], R<1>>(t253);
					} else {
						let t256 = i99c9e386671eeeeb(l, lid0, t250, x0.wrapping_add(240usize), x38, 1u32);
						t251 = splat(t256);
					}
					let t257 = ia90367d3ff682fa3(l, lid0, t250, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t251);
					let t258 = i5f131b60de2222c0(l, lid0, t250, x1, x0.wrapping_add(240usize), x39.wrapping_add(72u32), t257.as_ptr(), 1u32, x38, 1u32, 0u32, arg5);
					let t259: R<1> = R([vmvnq_u32(t258[0])]);
					let t260: R<1> = R([vandq_u32(t250[0], t259[0])]);
					{
						live = R([vbicq_u32(live[0], t260[0])]);
					}
					let t261: R<1> = R([vandq_u32(t250[0], live[0])]);
					if any(&t261) {
						let t262: R<1>;
						let t263 = bits(&t261);
						if t263.count_ones() <= 2 {
							let mut t264 = [0u32; 16];
							let mut t265 = t263;
							while t265 != 0 {
								let j = t265.trailing_zeros() as usize;
								t265 &= t265 - 1;
								let t266: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(240usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x38);
								let t267 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), t266, 0u32, 0u32);
								t264[j] = t267;
							}
							t262 = core::mem::transmute::<[u32; 16], R<1>>(t264);
						} else {
							let t268: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(240usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x38);
							let t269 = ie943971df8d11813(l, lid0, t261, x0.wrapping_add(240usize), t268, 0u32, 0u32);
							t262 = splat(t269);
						}
						let t270 = ia90367d3ff682fa3(l, lid0, t261, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t262);
						let t271: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(240usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x38);
						let t272 = i5f131b60de2222c0(l, lid0, t261, x1, x0.wrapping_add(240usize), x39.wrapping_add(136u32), t270.as_ptr(), 0u32, t271, 0u32, 0u32, arg5);
						let t273: R<1> = R([vmvnq_u32(t272[0])]);
						let t274: R<1> = R([vandq_u32(t261[0], t273[0])]);
						{
							live = R([vbicq_u32(live[0], t274[0])]);
						}
					}
				}
				let t275: R<1> = R([vandq_u32(t238[0], live[0])]);
				let t276 = x38;
				x38 = x38.wrapping_add(1u32);
				t238 = R([vandq_u32(t238[0], live[0])]);
			}
		}
	}
}

/// `ic_mask`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i889334a4d0167dda(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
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

/// `wv_known`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8923314ba697ade8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	x2 = lda_u32(t1, live);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vorrq_u32(t3[0], t5[0])]);
	let t7 = splat(5u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	res = R([vorrq_u32(t6[0], t8[0])]);
	return res;
}

/// `merge_count_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89be07aa996786ff(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i04413c2151f27d1a(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `wv_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a103a7365b5d980(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x5[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], x2[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = splat(6u32);
		let t4: R<1> = R([vceqq_u32(x3[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t6 = x1 + splat64(16u64);
			let t7 = lda_u64(t6, t5);
			let t8 = splat(1u32);
			let t9: R<1> = R([vceqq_u32(x5[0], t8[0])]);
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t5[0], t9[0])]);
			let t12: R<1> = R([vbicq_u32(t5[0], t9[0])]);
			{
				let t13 = splat(320u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				let t14 = splat(324u32);
				t10 = R([vbslq_u32(t12[0], t14[0], t10[0])]);
			}
			let t15: R<1> = R([t10[0]]);
			let t16 = t7 + cat_w(t15, Z1);
			let t17 = lda_u32(t16, t5);
			let t18 = cat_w(lo(t17), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t19 = splat(1u32);
			let t20: R<1> = R([vcleq_u32(x3[0], t19[0])]);
			let t21 = splat(2u32);
			let t22: R<1> = R([vceqq_u32(x5[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
			if any(&t24) {
				let t25: R<1>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t29 = [0u32; 16];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = if20f9304bf78b2ad(l, lid0, splat(u32::MAX), ((t27[16 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = vgetq_lane_u32::<0>(t31[0]);
					}
					t25 = core::mem::transmute::<[u32; 16], R<1>>(t29);
				} else {
					t25 = i925df3a2d2868c91(l, lid0, t24, x1, x4);
				}
				let t32 = splat(4u32);
				let t33: R<1> = R([vmulq_u32(t32[0], t25[0])]);
				let t34 = splat(576u32);
				let t35: R<1> = R([vaddq_u32(t34[0], t33[0])]);
				let t36 = ix_on(t24, t35);
				let t37 = ld_u32(x0 as *const u8, t36, 1);
				let t38 = cat_w(lo(t37), Z1);
				res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t38[r], res[r])));
				live = R([vbicq_u32(live[0], t24[0])]);
			}
			if any(&live) {
				let t39: R<1> = R([vceqq_u32(x3[0], t0[0])]);
				let t40 = splat(3u32);
				let t41: R<1> = R([vceqq_u32(x5[0], t40[0])]);
				let t42: R<1> = R([vandq_u32(t39[0], t41[0])]);
				let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
				if any(&t43) {
					let t44 = x1 + splat64(8u64);
					let t45 = lda_u64(t44, t43);
					let t46 = x1 + splat64(32u64);
					let t47 = x1 + splat64(8u64);
					let t48 = lda_u64(t47, t43);
					let t49: R<1>;
					let t50 = bits(&t43);
					if t50.count_ones() <= 2 {
						let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t45);
						let t52 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
						let t53 = core::mem::transmute::<R<2>, [u32; 32]>(t48);
						let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t55 = [0u32; 16];
						let mut t56 = t50;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = ida31d86104a56292(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, ((t52[16 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, ((t53[16 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
							t55[j] = vgetq_lane_u32::<0>(t57[0]);
						}
						t49 = core::mem::transmute::<[u32; 16], R<1>>(t55);
					} else {
						t49 = i6a8c349ef0b6718c(l, lid0, t43, t45, t46, t48, x4);
					}
					let t58 = cat_w(lo(t49), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(t43[0], t58[r], res[r])));
					live = R([vbicq_u32(live[0], t43[0])]);
				}
				if any(&live) {
					let t59: R<1> = R([vceqq_u32(x3[0], t0[0])]);
					let t60 = splat(4u32);
					let t61: R<1> = R([vceqq_u32(x5[0], t60[0])]);
					let t62: R<1> = R([vandq_u32(t59[0], t61[0])]);
					let t63: R<1> = R([vandq_u32(live[0], t62[0])]);
					if any(&t63) {
						let t64 = x1 + splat64(8u64);
						let t65 = lda_u64(t64, t63);
						let t66 = x1 + splat64(32u64);
						let t67 = x1 + splat64(8u64);
						let t68 = lda_u64(t67, t63);
						let t69: R<1>;
						let t70 = bits(&t63);
						if t70.count_ones() <= 2 {
							let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t65);
							let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
							let t73 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
							let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let mut t75 = [0u32; 16];
							let mut t76 = t70;
							while t76 != 0 {
								let j = t76.trailing_zeros() as usize;
								t76 &= t76 - 1;
								let t77 = if43811799c28c85f(l, lid0, splat(u32::MAX), ((t71[16 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, ((t72[16 + j] as u64) << 32 | t72[j] as u64) as u64 as usize as *const u8, ((t73[16 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j]);
								t75[j] = vgetq_lane_u32::<0>(t77[0]);
							}
							t69 = core::mem::transmute::<[u32; 16], R<1>>(t75);
						} else {
							t69 = if16bb96a2ec02c5d(l, lid0, t63, t65, t66, t68, x4);
						}
						let t78 = cat_w(lo(t69), Z1);
						res = R(core::array::from_fn(|r| vbslq_u32(t63[0], t78[r], res[r])));
						live = R([vbicq_u32(live[0], t63[0])]);
					}
					if any(&live) {
						let t79: R<1> = R([vceqq_u32(x3[0], t21[0])]);
						let t80: R<1> = R([vceqq_u32(x3[0], t40[0])]);
						let t81: R<1> = R([vorrq_u32(t79[0], t80[0])]);
						let t82: R<1> = R([vceqq_u32(x5[0], t19[0])]);
						let t83: R<1> = R([vandq_u32(t81[0], t82[0])]);
						let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
						if any(&t84) {
							let t85: R<1>;
							let t86 = bits(&t84);
							if t86.count_ones() <= 2 {
								let t87 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
								let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let mut t89 = [0u32; 16];
								let mut t90 = t86;
								while t90 != 0 {
									let j = t90.trailing_zeros() as usize;
									t90 &= t90 - 1;
									let t91 = idec85cca5d9676b7(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j]);
									t89[j] = vgetq_lane_u32::<0>(t91[0]);
								}
								t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
							} else {
								t85 = iafcf55db4f299264(l, lid0, t84, x1, x4);
							}
							x6 = t85;
							let t92 = splat(4294967295u32);
							let t93: R<1> = R([vceqq_u32(x6[0], t92[0])]);
							let mut t94 = Z2;
							let t95: R<1> = R([vandq_u32(t84[0], t93[0])]);
							let t96: R<1> = R([vbicq_u32(t84[0], t93[0])]);
							{
								let t97 = splat64(((-1i32) as i64) as u64);
								t94 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t97[r], t94[r])));
							}
							{
								let t98 = cat_w(lo(x6), Z1);
								t94 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t98[r], t94[r])));
							}
							res = R(core::array::from_fn(|r| vbslq_u32(t84[0], t94[r], res[r])));
							live = R([vbicq_u32(live[0], t84[0])]);
						}
						if any(&live) {
							let t99: R<1> = R([vceqq_u32(x3[0], t21[0])]);
							let t100: R<1> = R([vceqq_u32(x5[0], t21[0])]);
							let t101: R<1> = R([vandq_u32(t99[0], t100[0])]);
							let t102: R<1> = R([vandq_u32(live[0], t101[0])]);
							if any(&t102) {
								let t103: R<1>;
								let t104 = bits(&t102);
								if t104.count_ones() <= 2 {
									let t105 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
									let t106 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let mut t107 = [0u32; 16];
									let mut t108 = t104;
									while t108 != 0 {
										let j = t108.trailing_zeros() as usize;
										t108 &= t108 - 1;
										let t109 = i3646e6d6b5badfcb(l, lid0, splat(u32::MAX), ((t105[16 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8, t106[j]);
										t107[j] = vgetq_lane_u32::<0>(t109[0]);
									}
									t103 = core::mem::transmute::<[u32; 16], R<1>>(t107);
								} else {
									t103 = i2afaa814dc12c6ef(l, lid0, t102, x1, x4);
								}
								let t110 = splat(111u32);
								let t111: R<1> = R([vaddq_u32(t110[0], t103[0])]);
								let t112: R<1> = R([vmulq_u32(t60[0], t111[0])]);
								let t113 = splat(576u32);
								let t114: R<1> = R([vaddq_u32(t113[0], t112[0])]);
								let t115 = ix_on(t102, t114);
								let t116 = ld_u32(x0 as *const u8, t115, 1);
								let t117 = cat_w(lo(t116), Z1);
								res = R(core::array::from_fn(|r| vbslq_u32(t102[0], t117[r], res[r])));
								live = R([vbicq_u32(live[0], t102[0])]);
							}
							if any(&live) {
								let t118: R<1> = R([vceqq_u32(x3[0], t40[0])]);
								let t119: R<1> = R([vceqq_u32(x5[0], t40[0])]);
								let t120: R<1> = R([vandq_u32(t118[0], t119[0])]);
								let t121: R<1> = R([vandq_u32(live[0], t120[0])]);
								if any(&t121) {
									let t122: R<1>;
									let t123 = bits(&t121);
									if t123.count_ones() <= 2 {
										let t124 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
										let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let mut t126 = [0u32; 16];
										let mut t127 = t123;
										while t127 != 0 {
											let j = t127.trailing_zeros() as usize;
											t127 &= t127 - 1;
											let t128 = idec85cca5d9676b7(l, lid0, splat(u32::MAX), ((t124[16 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j]);
											t126[j] = vgetq_lane_u32::<0>(t128[0]);
										}
										t122 = core::mem::transmute::<[u32; 16], R<1>>(t126);
									} else {
										t122 = iafcf55db4f299264(l, lid0, t121, x1, x4);
									}
									x7 = t122;
									let t129 = splat(4294967295u32);
									let t130: R<1> = R([vceqq_u32(x7[0], t129[0])]);
									let mut t131 = Z2;
									let t132: R<1> = R([vandq_u32(t121[0], t130[0])]);
									let t133: R<1> = R([vbicq_u32(t121[0], t130[0])]);
									{
										let t134 = splat64(((-1i32) as i64) as u64);
										t131 = R(core::array::from_fn(|r| vbslq_u32(t132[0], t134[r], t131[r])));
									}
									if any(&t133) {
										let t135: R<2>;
										let t136 = bits(&t133);
										if t136.count_ones() <= 2 {
											let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
											let t138 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
											let t139 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let mut t140 = [0u32; 32];
											let mut t141 = t136;
											while t141 != 0 {
												let j = t141.trailing_zeros() as usize;
												t141 &= t141 - 1;
												let t142 = i49331cfcd76c8e91(l, lid0, splat(u32::MAX), ((t137[16 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8, t138[j], t139[j]);
												t140[j] = vgetq_lane_u32::<0>(t142[0]);
												t140[16 + j] = vgetq_lane_u32::<0>(t142[1]);
											}
											t135 = core::mem::transmute::<[u32; 32], R<2>>(t140);
										} else {
											t135 = i33814af6b08f1cd4(l, lid0, t133, x1, x7, x4);
										}
										t131 = R(core::array::from_fn(|r| vbslq_u32(t133[0], t135[r], t131[r])));
									}
									res = R(core::array::from_fn(|r| vbslq_u32(t121[0], t131[r], res[r])));
									live = R([vbicq_u32(live[0], t121[0])]);
								}
								if any(&live) {
									let t143: R<1> = R([vceqq_u32(x3[0], t60[0])]);
									let t144: R<1> = R([vceqq_u32(x5[0], t21[0])]);
									let t145: R<1> = R([vandq_u32(t143[0], t144[0])]);
									let t146: R<1> = R([vandq_u32(live[0], t145[0])]);
									if any(&t146) {
										let t147: R<1>;
										let t148 = bits(&t146);
										if t148.count_ones() <= 2 {
											let t149 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
											let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let mut t151 = [0u32; 16];
											let mut t152 = t148;
											while t152 != 0 {
												let j = t152.trailing_zeros() as usize;
												t152 &= t152 - 1;
												let t153 = i1cba9b614f67d330(l, lid0, splat(u32::MAX), ((t149[16 + j] as u64) << 32 | t149[j] as u64) as usize as *const u8, t150[j]);
												t151[j] = t153;
											}
											t147 = core::mem::transmute::<[u32; 16], R<1>>(t151);
										} else {
											t147 = id7ff4ee21ded30b0(l, lid0, t146, x1, x4);
										}
										let t154 = cat_w(lo(t147), Z1);
										res = R(core::array::from_fn(|r| vbslq_u32(t146[0], t154[r], res[r])));
										live = R([vbicq_u32(live[0], t146[0])]);
									}
									if any(&live) {
										let t155 = splat(5u32);
										let t156: R<1> = R([vceqq_u32(x3[0], t155[0])]);
										let t157: R<1> = R([vceqq_u32(x5[0], t21[0])]);
										let t158: R<1> = R([vandq_u32(t156[0], t157[0])]);
										let t159: R<1> = R([vandq_u32(live[0], t158[0])]);
										if any(&t159) {
											x8 = splat64(0i64 as u64);
											let t160 = icfb6b0424d89ae8e(l, lid0, t159, x1, x4, &mut x8);
											let t161: R<1> = R([vandq_u32(t159[0], t160[0])]);
											{
												res = R(core::array::from_fn(|r| vbslq_u32(t161[0], x8[r], res[r])));
												live = R([vbicq_u32(live[0], t161[0])]);
											}
											let t162: R<1> = R([vandq_u32(t159[0], live[0])]);
											if any(&t162) {
												let t163: R<1>;
												let t164 = bits(&t162);
												if t164.count_ones() <= 2 {
													let t165 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
													let t166 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let mut t167 = [0u32; 16];
													let mut t168 = t164;
													while t168 != 0 {
														let j = t168.trailing_zeros() as usize;
														t168 &= t168 - 1;
														let t169 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), ((t165[16 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, t166[j]);
														t167[j] = t169;
													}
													t163 = core::mem::transmute::<[u32; 16], R<1>>(t167);
												} else {
													t163 = ib6ac208a007de605(l, lid0, t162, x1, x4);
												}
												let t170 = cat_w(lo(t163), Z1);
												res = R(core::array::from_fn(|r| vbslq_u32(t162[0], t170[r], res[r])));
												live = R([vbicq_u32(live[0], t162[0])]);
											}
										}
										if any(&live) {
											let t171 = cat_w(lo(x4), Z1);
											res = R(core::array::from_fn(|r| vbslq_u32(live[0], t171[r], res[r])));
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
	}
	res
}

/// `wv_map_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a218a7be02e74d8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>, x7: R<1>, x8: R<1>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z1; 3];
	let mut x12 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i799ee5f73faa8141(l, lid0, live, x4, &mut (*x5), x6);
	let t1 = splat(x9);
	x10 = R([vandq_u32(t0[0], t1[0])]);
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let mut t4 = Z1;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x10[0])]);
		let t8: R<1> = R([t7[0]]);
		x12 = t5 + cat_w(t8, Z1);
		let t9 = addrs_w(x12, t2);
		let t10: R<1> = R([vandq_u32(x7[0], t2[0])]);
		if any(&t10) {
			x13 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t2)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x12)))));
			let t11: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t12 = splat(7u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vceqq_u32(t13[0], x4[0])]);
			let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
			let mut t16: R<1> = t14;
			if any(&t15) {
				let t17 = splat64(x1 as usize as u64);
				let t18 = ia82ec950aa83c3a4(l, lid0, t15, x0, t17, x2, x4, x13, &mut (*x5), x6);
				t16 = R([vbslq_u32(t15[0], t18[0], t16[0])]);
			}
			let t19: R<1> = R([vandq_u32(t2[0], t16[0])]);
			if any(&t19) {
				::rerail_ukl_lanes::lib_ukl::ukl_atomic_store(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t19)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x12)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x8)));
				live = R([vbicq_u32(live[0], t19[0])]);
			}
		} else {
			x14 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t2)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x12)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x8)))));
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vceqq_u32(x14[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t2[0], t21[0])]);
			if any(&t22) {
				t4 = R([vorrq_u32(t4[0], t22[0])]);
			}
			let t23: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
			if any(&t23) {
				let t24 = Z1;
				let t25: R<1> = R([vceqq_u32(x14[0], t24[0])]);
				let t26: R<1> = R([vandq_u32(t23[0], t25[0])]);
				{
					live = R([vbicq_u32(live[0], t26[0])]);
				}
			}
		}
		let t27: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
		if any(&t27) {
			let t28 = splat(1u32);
			let t29: R<1> = R([vaddq_u32(x10[0], t28[0])]);
			let t30 = splat(x9);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			x10 = R([vbslq_u32(t27[0], t31[0], x10[0])]);
		}
		let t32: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t33 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
}

/// `enc_forms`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a442a235001e739(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 352);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t5, 352);
		let t7 = splat(1u32);
		let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t4[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t4[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], t7[0], t9[0])]);
		}
		if any(&t11) {
			let t12 = ix_on(t11, t0);
			let t13 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t12, 352);
			let t14: R<1>;
			let t15 = bits(&t11);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t19 = [0u32; 16];
				let mut t20 = t15;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i59c15114f03ac938(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
					t19[j] = t21;
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t19);
			} else {
				t14 = ic7f44277739d01b5(l, lid0, t11, x1, t13, x2);
			}
			let t22 = Z1;
			let t23: R<1> = R([vcneq_u32(t14[0], t22[0])]);
			let mut t24 = Z1;
			let t25: R<1> = R([vandq_u32(t11[0], t23[0])]);
			let t26: R<1> = R([vbicq_u32(t11[0], t23[0])]);
			{
				let t27 = splat(6u32);
				t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
			}
			{
				let t28 = splat(3u32);
				t24 = R([vbslq_u32(t26[0], t28[0], t24[0])]);
			}
			t9 = R([vbslq_u32(t11[0], t24[0], t9[0])]);
		}
		res = R([vbslq_u32(t4[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t29 = ix_on(live, t0);
		let t30 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t29, 352);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t31, 352);
		let t33: R<1> = R([vaddq_u32(t30[0], t32[0])]);
		let t34: R<1> = R([vcgeq_u32(x2[0], t33[0])]);
		let t35 = ix_on(live, t0);
		let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 352);
		let t37: R<1> = R([vsubq_u32(x2[0], t36[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t38, 352);
		let t40: R<1> = R([vsubq_u32(t37[0], t39[0])]);
		let t41 = ix_on(live, t0);
		let t42 = ld_u32(x0b.wrapping_add(76u64 as usize) as *const u8, t41, 352);
		let t43: R<1> = R([vcgeq_u32(t40[0], t42[0])]);
		let t44: R<1> = R([vandq_u32(t34[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
		{
			let t46 = Z1;
			res = R([vbslq_u32(t45[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], t45[0])]);
		}
		if any(&live) {
			let t47 = splat(1u32);
			res = R([vbslq_u32(live[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_head_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a6c5a90ba1e3d9c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: u32) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = ie87b9e27d1fb4d24(l, lid0, live, x1, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t1[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = i9dd3d0ba811d979b(l, lid0, t7, x0, x1, x4, x6, x7, x5);
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			let t15 = splat(x9);
			t9 = i76407ef7fb0397e1(l, lid0, t7, x8, t15);
		}
		let t16 = i13d111100eb98602(l, lid0, t7, t8.as_ptr(), t9);
		res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t16[r], res[r])));
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t20 = [0u32; 16];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i5eb6b67aede8ef98(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = i29056564de542235(l, lid0, live, x0, x2, x10, x3);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
			let mut t30 = [0u32; 32];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[16 + j] = (t33 >> 32) as u32;
			}
			t27 = core::mem::transmute::<[u32; 32], R<2>>(t30);
		} else {
			t27 = iad27f547e8f12d89(l, lid0, live, x2, x10);
		}
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t37 = [0u32; 16];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
		} else {
			let t40 = splat(x9);
			t34 = i76407ef7fb0397e1(l, lid0, live, x8, t40);
		}
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
			let mut t46 = [0u32; 32];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = idf6fe127fe965306(l, lid0, splat(u32::MAX), x1, t26.as_ptr(), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t48[0]);
				t46[16 + j] = vgetq_lane_u32::<0>(t48[1]);
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t46);
		} else {
			let t49 = splat64(t26.as_ptr() as usize as u64);
			t41 = i25d8c8cb75454c64(l, lid0, live, x1, t49, t27, x6, x7, t34);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `blk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a9b378795c53f91(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 280);
	let t3 = i501d144acd223c19(l, lid0, live, t2, x1);
	let t4 = t3 + splat64(16u64);
	x2 = lda_u64(t4, live);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t5, 280);
	let t7 = t6 + splat64(0u64.wrapping_mul(4u64));
	let t8 = lda_u32(t7, live);
	let t9 = shr64(x2, 32u64 as u32);
	let t10: R<1> = R([t9[0]]);
	let t11: R<1> = R([vceqq_u32(t8[0], t10[0])]);
	let mut t12 = Z2;
	let t13: R<1> = R([vandq_u32(live[0], t11[0])]);
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t13) {
		let t15 = ix_on(t13, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 280);
		let t17 = ix_on(t13, t0);
		let t18 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t17, 280);
		let t19 = t18 + splat64(1u64.wrapping_mul(4u64));
		let t20 = lda_u32(t19, t13);
		let t21: R<1> = R([t20[0]]);
		let t22 = t16 - cat_w(t21, Z1);
		t12 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t22[r], t12[r])));
	}
	if any(&t14) {
		let t23 = ix_on(t14, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t23, 280);
		let t25 = t24 + splat64(0u64.wrapping_mul(4u64));
		let t26 = lda_u32(t25, t14);
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		let mut t29 = Z2;
		let t30: R<1> = R([vandq_u32(t14[0], t28[0])]);
		let t31: R<1> = R([vbicq_u32(t14[0], t28[0])]);
		{
			let t32 = splat64(0u64);
			t29 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t32[r], t29[r])));
		}
		if any(&t31) {
			let t33 = ix_on(t31, t0);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t33, 280);
			let t35 = t34 + splat64(2u64.wrapping_mul(4u64));
			let t36 = lda_u32(t35, t31);
			let t37 = shr64(x2, 32u64 as u32);
			let t38: R<1> = R([t37[0]]);
			let t39: R<1> = R([vceqq_u32(t36[0], t38[0])]);
			let mut t40 = Z2;
			let t41: R<1> = R([vandq_u32(t31[0], t39[0])]);
			let t42: R<1> = R([vbicq_u32(t31[0], t39[0])]);
			if any(&t41) {
				let t43 = ix_on(t41, t0);
				let t44 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t43, 280);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t45, 280);
				let t47 = t46 + splat64(3u64.wrapping_mul(4u64));
				let t48 = lda_u32(t47, t41);
				let t49: R<1> = R([t48[0]]);
				let t50 = t44 - cat_w(t49, Z1);
				t40 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t50[r], t40[r])));
			}
			if any(&t42) {
				let t51 = ix_on(t42, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t51, 280);
				let t53 = t52 + splat64(2u64.wrapping_mul(4u64));
				let t54 = lda_u32(t53, t42);
				let t55: R<1> = R([vceqq_u32(t54[0], t27[0])]);
				let mut t56 = Z2;
				let t57: R<1> = R([vandq_u32(t42[0], t55[0])]);
				let t58: R<1> = R([vbicq_u32(t42[0], t55[0])]);
				{
					let t59 = splat64(0u64);
					t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t59[r], t56[r])));
				}
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t60, 280);
					let t62 = t61 + splat64(4u64.wrapping_mul(4u64));
					let t63 = lda_u32(t62, t58);
					let t64 = shr64(x2, 32u64 as u32);
					let t65: R<1> = R([t64[0]]);
					let t66: R<1> = R([vceqq_u32(t63[0], t65[0])]);
					let mut t67 = Z2;
					let t68: R<1> = R([vandq_u32(t58[0], t66[0])]);
					let t69: R<1> = R([vbicq_u32(t58[0], t66[0])]);
					if any(&t68) {
						let t70 = ix_on(t68, t0);
						let t71 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t70, 280);
						let t72 = ix_on(t68, t0);
						let t73 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t72, 280);
						let t74 = t73 + splat64(5u64.wrapping_mul(4u64));
						let t75 = lda_u32(t74, t68);
						let t76: R<1> = R([t75[0]]);
						let t77 = t71 - cat_w(t76, Z1);
						t67 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t77[r], t67[r])));
					}
					if any(&t69) {
						let t78 = ix_on(t69, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t78, 280);
						let t80 = t79 + splat64(4u64.wrapping_mul(4u64));
						let t81 = lda_u32(t80, t69);
						let t82: R<1> = R([vceqq_u32(t81[0], t27[0])]);
						let mut t83 = Z2;
						let t84: R<1> = R([vandq_u32(t69[0], t82[0])]);
						let t85: R<1> = R([vbicq_u32(t69[0], t82[0])]);
						{
							let t86 = splat64(0u64);
							t83 = R(core::array::from_fn(|r| vbslq_u32(t84[0], t86[r], t83[r])));
						}
						if any(&t85) {
							let t87 = ix_on(t85, t0);
							let t88 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t87, 280);
							let t89 = t88 + splat64(6u64.wrapping_mul(4u64));
							let t90 = lda_u32(t89, t85);
							let t91 = shr64(x2, 32u64 as u32);
							let t92: R<1> = R([t91[0]]);
							let t93: R<1> = R([vceqq_u32(t90[0], t92[0])]);
							let mut t94 = Z2;
							let t95: R<1> = R([vandq_u32(t85[0], t93[0])]);
							let t96: R<1> = R([vbicq_u32(t85[0], t93[0])]);
							if any(&t95) {
								let t97 = ix_on(t95, t0);
								let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t97, 280);
								let t99 = ix_on(t95, t0);
								let t100 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t99, 280);
								let t101 = t100 + splat64(7u64.wrapping_mul(4u64));
								let t102 = lda_u32(t101, t95);
								let t103: R<1> = R([t102[0]]);
								let t104 = t98 - cat_w(t103, Z1);
								t94 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t104[r], t94[r])));
							}
							if any(&t96) {
								let t105 = ix_on(t96, t0);
								let t106 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t105, 280);
								let t107 = t106 + splat64(6u64.wrapping_mul(4u64));
								let t108 = lda_u32(t107, t96);
								let t109: R<1> = R([vceqq_u32(t108[0], t27[0])]);
								let mut t110 = Z2;
								let t111: R<1> = R([vandq_u32(t96[0], t109[0])]);
								let t112: R<1> = R([vbicq_u32(t96[0], t109[0])]);
								{
									let t113 = splat64(0u64);
									t110 = R(core::array::from_fn(|r| vbslq_u32(t111[0], t113[r], t110[r])));
								}
								if any(&t112) {
									let t114 = ix_on(t112, t0);
									let t115 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t114, 280);
									let t116 = t115 + splat64(8u64.wrapping_mul(4u64));
									let t117 = lda_u32(t116, t112);
									let t118 = shr64(x2, 32u64 as u32);
									let t119: R<1> = R([t118[0]]);
									let t120: R<1> = R([vceqq_u32(t117[0], t119[0])]);
									let mut t121 = Z2;
									let t122: R<1> = R([vandq_u32(t112[0], t120[0])]);
									let t123: R<1> = R([vbicq_u32(t112[0], t120[0])]);
									if any(&t122) {
										let t124 = ix_on(t122, t0);
										let t125 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t124, 280);
										let t126 = ix_on(t122, t0);
										let t127 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t126, 280);
										let t128 = t127 + splat64(9u64.wrapping_mul(4u64));
										let t129 = lda_u32(t128, t122);
										let t130: R<1> = R([t129[0]]);
										let t131 = t125 - cat_w(t130, Z1);
										t121 = R(core::array::from_fn(|r| vbslq_u32(t122[0], t131[r], t121[r])));
									}
									if any(&t123) {
										let t132 = ix_on(t123, t0);
										let t133 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t132, 280);
										let t134 = t133 + splat64(8u64.wrapping_mul(4u64));
										let t135 = lda_u32(t134, t123);
										let t136: R<1> = R([vceqq_u32(t135[0], t27[0])]);
										let mut t137 = Z2;
										let t138: R<1> = R([vandq_u32(t123[0], t136[0])]);
										let t139: R<1> = R([vbicq_u32(t123[0], t136[0])]);
										{
											let t140 = splat64(0u64);
											t137 = R(core::array::from_fn(|r| vbslq_u32(t138[0], t140[r], t137[r])));
										}
										if any(&t139) {
											let t141 = ix_on(t139, t0);
											let t142 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t141, 280);
											let t143 = t142 + splat64(10u64.wrapping_mul(4u64));
											let t144 = lda_u32(t143, t139);
											let t145 = shr64(x2, 32u64 as u32);
											let t146: R<1> = R([t145[0]]);
											let t147: R<1> = R([vceqq_u32(t144[0], t146[0])]);
											let mut t148 = Z2;
											let t149: R<1> = R([vandq_u32(t139[0], t147[0])]);
											let t150: R<1> = R([vbicq_u32(t139[0], t147[0])]);
											if any(&t149) {
												let t151 = ix_on(t149, t0);
												let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t151, 280);
												let t153 = ix_on(t149, t0);
												let t154 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t153, 280);
												let t155 = t154 + splat64(11u64.wrapping_mul(4u64));
												let t156 = lda_u32(t155, t149);
												let t157: R<1> = R([t156[0]]);
												let t158 = t152 - cat_w(t157, Z1);
												t148 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t158[r], t148[r])));
											}
											if any(&t150) {
												let t159 = ix_on(t150, t0);
												let t160 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t159, 280);
												let t161 = t160 + splat64(10u64.wrapping_mul(4u64));
												let t162 = lda_u32(t161, t150);
												let t163: R<1> = R([vceqq_u32(t162[0], t27[0])]);
												let mut t164 = Z2;
												let t165: R<1> = R([vandq_u32(t150[0], t163[0])]);
												let t166: R<1> = R([vbicq_u32(t150[0], t163[0])]);
												{
													let t167 = splat64(0u64);
													t164 = R(core::array::from_fn(|r| vbslq_u32(t165[0], t167[r], t164[r])));
												}
												if any(&t166) {
													let t168 = ix_on(t166, t0);
													let t169 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t168, 280);
													let t170 = t169 + splat64(12u64.wrapping_mul(4u64));
													let t171 = lda_u32(t170, t166);
													let t172 = shr64(x2, 32u64 as u32);
													let t173: R<1> = R([t172[0]]);
													let t174: R<1> = R([vceqq_u32(t171[0], t173[0])]);
													let mut t175 = Z2;
													let t176: R<1> = R([vandq_u32(t166[0], t174[0])]);
													let t177: R<1> = R([vbicq_u32(t166[0], t174[0])]);
													if any(&t176) {
														let t178 = ix_on(t176, t0);
														let t179 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t178, 280);
														let t180 = ix_on(t176, t0);
														let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t180, 280);
														let t182 = t181 + splat64(13u64.wrapping_mul(4u64));
														let t183 = lda_u32(t182, t176);
														let t184: R<1> = R([t183[0]]);
														let t185 = t179 - cat_w(t184, Z1);
														t175 = R(core::array::from_fn(|r| vbslq_u32(t176[0], t185[r], t175[r])));
													}
													if any(&t177) {
														let t186 = ix_on(t177, t0);
														let t187 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t186, 280);
														let t188 = t187 + splat64(12u64.wrapping_mul(4u64));
														let t189 = lda_u32(t188, t177);
														let t190: R<1> = R([vceqq_u32(t189[0], t27[0])]);
														let mut t191 = Z2;
														let t192: R<1> = R([vandq_u32(t177[0], t190[0])]);
														let t193: R<1> = R([vbicq_u32(t177[0], t190[0])]);
														{
															let t194 = splat64(0u64);
															t191 = R(core::array::from_fn(|r| vbslq_u32(t192[0], t194[r], t191[r])));
														}
														if any(&t193) {
															let t195 = ix_on(t193, t0);
															let t196 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t195, 280);
															let t197 = t196 + splat64(14u64.wrapping_mul(4u64));
															let t198 = lda_u32(t197, t193);
															let t199 = shr64(x2, 32u64 as u32);
															let t200: R<1> = R([t199[0]]);
															let t201: R<1> = R([vceqq_u32(t198[0], t200[0])]);
															let mut t202 = Z2;
															let t203: R<1> = R([vandq_u32(t193[0], t201[0])]);
															let t204: R<1> = R([vbicq_u32(t193[0], t201[0])]);
															if any(&t203) {
																let t205 = ix_on(t203, t0);
																let t206 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t205, 280);
																let t207 = ix_on(t203, t0);
																let t208 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t207, 280);
																let t209 = t208 + splat64(15u64.wrapping_mul(4u64));
																let t210 = lda_u32(t209, t203);
																let t211: R<1> = R([t210[0]]);
																let t212 = t206 - cat_w(t211, Z1);
																t202 = R(core::array::from_fn(|r| vbslq_u32(t203[0], t212[r], t202[r])));
															}
															if any(&t204) {
																let t213 = ix_on(t204, t0);
																let t214 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t213, 280);
																let t215 = t214 + splat64(14u64.wrapping_mul(4u64));
																let t216 = lda_u32(t215, t204);
																let t217: R<1> = R([vceqq_u32(t216[0], t27[0])]);
																let mut t218 = Z2;
																let t219: R<1> = R([vandq_u32(t204[0], t217[0])]);
																let t220: R<1> = R([vbicq_u32(t204[0], t217[0])]);
																{
																	let t221 = splat64(0u64);
																	t218 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t221[r], t218[r])));
																}
																if any(&t220) {
																	let t222 = ix_on(t220, t0);
																	let t223 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t222, 280);
																	let t224 = t223 + splat64(16u64.wrapping_mul(4u64));
																	let t225 = lda_u32(t224, t220);
																	let t226 = shr64(x2, 32u64 as u32);
																	let t227: R<1> = R([t226[0]]);
																	let t228: R<1> = R([vceqq_u32(t225[0], t227[0])]);
																	let mut t229 = Z2;
																	let t230: R<1> = R([vandq_u32(t220[0], t228[0])]);
																	let t231: R<1> = R([vbicq_u32(t220[0], t228[0])]);
																	if any(&t230) {
																		let t232 = ix_on(t230, t0);
																		let t233 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t232, 280);
																		let t234 = ix_on(t230, t0);
																		let t235 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t234, 280);
																		let t236 = t235 + splat64(17u64.wrapping_mul(4u64));
																		let t237 = lda_u32(t236, t230);
																		let t238: R<1> = R([t237[0]]);
																		let t239 = t233 - cat_w(t238, Z1);
																		t229 = R(core::array::from_fn(|r| vbslq_u32(t230[0], t239[r], t229[r])));
																	}
																	if any(&t231) {
																		let t240 = ix_on(t231, t0);
																		let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t240, 280);
																		let t242 = t241 + splat64(16u64.wrapping_mul(4u64));
																		let t243 = lda_u32(t242, t231);
																		let t244: R<1> = R([vceqq_u32(t243[0], t27[0])]);
																		let mut t245 = Z2;
																		let t246: R<1> = R([vandq_u32(t231[0], t244[0])]);
																		let t247: R<1> = R([vbicq_u32(t231[0], t244[0])]);
																		{
																			let t248 = splat64(0u64);
																			t245 = R(core::array::from_fn(|r| vbslq_u32(t246[0], t248[r], t245[r])));
																		}
																		if any(&t247) {
																			let t249 = ix_on(t247, t0);
																			let t250 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t249, 280);
																			let t251 = t250 + splat64(18u64.wrapping_mul(4u64));
																			let t252 = lda_u32(t251, t247);
																			let t253 = shr64(x2, 32u64 as u32);
																			let t254: R<1> = R([t253[0]]);
																			let t255: R<1> = R([vceqq_u32(t252[0], t254[0])]);
																			let mut t256 = Z2;
																			let t257: R<1> = R([vandq_u32(t247[0], t255[0])]);
																			let t258: R<1> = R([vbicq_u32(t247[0], t255[0])]);
																			if any(&t257) {
																				let t259 = ix_on(t257, t0);
																				let t260 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t259, 280);
																				let t261 = ix_on(t257, t0);
																				let t262 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t261, 280);
																				let t263 = t262 + splat64(19u64.wrapping_mul(4u64));
																				let t264 = lda_u32(t263, t257);
																				let t265: R<1> = R([t264[0]]);
																				let t266 = t260 - cat_w(t265, Z1);
																				t256 = R(core::array::from_fn(|r| vbslq_u32(t257[0], t266[r], t256[r])));
																			}
																			if any(&t258) {
																				let t267 = ix_on(t258, t0);
																				let t268 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t267, 280);
																				let t269 = t268 + splat64(18u64.wrapping_mul(4u64));
																				let t270 = lda_u32(t269, t258);
																				let t271: R<1> = R([vceqq_u32(t270[0], t27[0])]);
																				let mut t272 = Z2;
																				let t273: R<1> = R([vandq_u32(t258[0], t271[0])]);
																				let t274: R<1> = R([vbicq_u32(t258[0], t271[0])]);
																				{
																					let t275 = splat64(0u64);
																					t272 = R(core::array::from_fn(|r| vbslq_u32(t273[0], t275[r], t272[r])));
																				}
																				if any(&t274) {
																					let t276 = ix_on(t274, t0);
																					let t277 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t276, 280);
																					let t278 = t277 + splat64(20u64.wrapping_mul(4u64));
																					let t279 = lda_u32(t278, t274);
																					let t280 = shr64(x2, 32u64 as u32);
																					let t281: R<1> = R([t280[0]]);
																					let t282: R<1> = R([vceqq_u32(t279[0], t281[0])]);
																					let mut t283 = Z2;
																					let t284: R<1> = R([vandq_u32(t274[0], t282[0])]);
																					let t285: R<1> = R([vbicq_u32(t274[0], t282[0])]);
																					if any(&t284) {
																						let t286 = ix_on(t284, t0);
																						let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t286, 280);
																						let t288 = ix_on(t284, t0);
																						let t289 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t288, 280);
																						let t290 = t289 + splat64(21u64.wrapping_mul(4u64));
																						let t291 = lda_u32(t290, t284);
																						let t292: R<1> = R([t291[0]]);
																						let t293 = t287 - cat_w(t292, Z1);
																						t283 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t293[r], t283[r])));
																					}
																					if any(&t285) {
																						let t294 = ix_on(t285, t0);
																						let t295 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t294, 280);
																						let t296 = t295 + splat64(20u64.wrapping_mul(4u64));
																						let t297 = lda_u32(t296, t285);
																						let t298: R<1> = R([vceqq_u32(t297[0], t27[0])]);
																						let mut t299 = Z2;
																						let t300: R<1> = R([vandq_u32(t285[0], t298[0])]);
																						let t301: R<1> = R([vbicq_u32(t285[0], t298[0])]);
																						{
																							let t302 = splat64(0u64);
																							t299 = R(core::array::from_fn(|r| vbslq_u32(t300[0], t302[r], t299[r])));
																						}
																						if any(&t301) {
																							let t303 = ix_on(t301, t0);
																							let t304 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t303, 280);
																							let t305 = t304 + splat64(22u64.wrapping_mul(4u64));
																							let t306 = lda_u32(t305, t301);
																							let t307 = shr64(x2, 32u64 as u32);
																							let t308: R<1> = R([t307[0]]);
																							let t309: R<1> = R([vceqq_u32(t306[0], t308[0])]);
																							let mut t310 = Z2;
																							let t311: R<1> = R([vandq_u32(t301[0], t309[0])]);
																							let t312: R<1> = R([vbicq_u32(t301[0], t309[0])]);
																							if any(&t311) {
																								let t313 = ix_on(t311, t0);
																								let t314 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t313, 280);
																								let t315 = ix_on(t311, t0);
																								let t316 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t315, 280);
																								let t317 = t316 + splat64(23u64.wrapping_mul(4u64));
																								let t318 = lda_u32(t317, t311);
																								let t319: R<1> = R([t318[0]]);
																								let t320 = t314 - cat_w(t319, Z1);
																								t310 = R(core::array::from_fn(|r| vbslq_u32(t311[0], t320[r], t310[r])));
																							}
																							if any(&t312) {
																								let t321 = ix_on(t312, t0);
																								let t322 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t321, 280);
																								let t323 = t322 + splat64(22u64.wrapping_mul(4u64));
																								let t324 = lda_u32(t323, t312);
																								let t325: R<1> = R([vceqq_u32(t324[0], t27[0])]);
																								let mut t326 = Z2;
																								let t327: R<1> = R([vandq_u32(t312[0], t325[0])]);
																								let t328: R<1> = R([vbicq_u32(t312[0], t325[0])]);
																								{
																									let t329 = splat64(0u64);
																									t326 = R(core::array::from_fn(|r| vbslq_u32(t327[0], t329[r], t326[r])));
																								}
																								if any(&t328) {
																									let t330 = ix_on(t328, t0);
																									let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t330, 280);
																									let t332 = t331 + splat64(24u64.wrapping_mul(4u64));
																									let t333 = lda_u32(t332, t328);
																									let t334 = shr64(x2, 32u64 as u32);
																									let t335: R<1> = R([t334[0]]);
																									let t336: R<1> = R([vceqq_u32(t333[0], t335[0])]);
																									let mut t337 = Z2;
																									let t338: R<1> = R([vandq_u32(t328[0], t336[0])]);
																									let t339: R<1> = R([vbicq_u32(t328[0], t336[0])]);
																									if any(&t338) {
																										let t340 = ix_on(t338, t0);
																										let t341 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t340, 280);
																										let t342 = ix_on(t338, t0);
																										let t343 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t342, 280);
																										let t344 = t343 + splat64(25u64.wrapping_mul(4u64));
																										let t345 = lda_u32(t344, t338);
																										let t346: R<1> = R([t345[0]]);
																										let t347 = t341 - cat_w(t346, Z1);
																										t337 = R(core::array::from_fn(|r| vbslq_u32(t338[0], t347[r], t337[r])));
																									}
																									if any(&t339) {
																										let t348 = ix_on(t339, t0);
																										let t349 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t348, 280);
																										let t350 = t349 + splat64(24u64.wrapping_mul(4u64));
																										let t351 = lda_u32(t350, t339);
																										let t352: R<1> = R([vceqq_u32(t351[0], t27[0])]);
																										let mut t353 = Z2;
																										let t354: R<1> = R([vandq_u32(t339[0], t352[0])]);
																										let t355: R<1> = R([vbicq_u32(t339[0], t352[0])]);
																										{
																											let t356 = splat64(0u64);
																											t353 = R(core::array::from_fn(|r| vbslq_u32(t354[0], t356[r], t353[r])));
																										}
																										if any(&t355) {
																											let t357 = ix_on(t355, t0);
																											let t358 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t357, 280);
																											let t359 = t358 + splat64(26u64.wrapping_mul(4u64));
																											let t360 = lda_u32(t359, t355);
																											let t361 = shr64(x2, 32u64 as u32);
																											let t362: R<1> = R([t361[0]]);
																											let t363: R<1> = R([vceqq_u32(t360[0], t362[0])]);
																											let mut t364 = Z2;
																											let t365: R<1> = R([vandq_u32(t355[0], t363[0])]);
																											let t366: R<1> = R([vbicq_u32(t355[0], t363[0])]);
																											if any(&t365) {
																												let t367 = ix_on(t365, t0);
																												let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t367, 280);
																												let t369 = ix_on(t365, t0);
																												let t370 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t369, 280);
																												let t371 = t370 + splat64(27u64.wrapping_mul(4u64));
																												let t372 = lda_u32(t371, t365);
																												let t373: R<1> = R([t372[0]]);
																												let t374 = t368 - cat_w(t373, Z1);
																												t364 = R(core::array::from_fn(|r| vbslq_u32(t365[0], t374[r], t364[r])));
																											}
																											if any(&t366) {
																												let t375 = ix_on(t366, t0);
																												let t376 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t375, 280);
																												let t377 = t376 + splat64(26u64.wrapping_mul(4u64));
																												let t378 = lda_u32(t377, t366);
																												let t379: R<1> = R([vceqq_u32(t378[0], t27[0])]);
																												let mut t380 = Z2;
																												let t381: R<1> = R([vandq_u32(t366[0], t379[0])]);
																												let t382: R<1> = R([vbicq_u32(t366[0], t379[0])]);
																												{
																													let t383 = splat64(0u64);
																													t380 = R(core::array::from_fn(|r| vbslq_u32(t381[0], t383[r], t380[r])));
																												}
																												if any(&t382) {
																													let t384 = ix_on(t382, t0);
																													let t385 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t384, 280);
																													let t386 = t385 + splat64(28u64.wrapping_mul(4u64));
																													let t387 = lda_u32(t386, t382);
																													let t388 = shr64(x2, 32u64 as u32);
																													let t389: R<1> = R([t388[0]]);
																													let t390: R<1> = R([vceqq_u32(t387[0], t389[0])]);
																													let mut t391 = Z2;
																													let t392: R<1> = R([vandq_u32(t382[0], t390[0])]);
																													let t393: R<1> = R([vbicq_u32(t382[0], t390[0])]);
																													if any(&t392) {
																														let t394 = ix_on(t392, t0);
																														let t395 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t394, 280);
																														let t396 = ix_on(t392, t0);
																														let t397 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t396, 280);
																														let t398 = t397 + splat64(29u64.wrapping_mul(4u64));
																														let t399 = lda_u32(t398, t392);
																														let t400: R<1> = R([t399[0]]);
																														let t401 = t395 - cat_w(t400, Z1);
																														t391 = R(core::array::from_fn(|r| vbslq_u32(t392[0], t401[r], t391[r])));
																													}
																													if any(&t393) {
																														let t402 = ix_on(t393, t0);
																														let t403 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t402, 280);
																														let t404 = t403 + splat64(28u64.wrapping_mul(4u64));
																														let t405 = lda_u32(t404, t393);
																														let t406: R<1> = R([vceqq_u32(t405[0], t27[0])]);
																														let mut t407 = Z2;
																														let t408: R<1> = R([vandq_u32(t393[0], t406[0])]);
																														let t409: R<1> = R([vbicq_u32(t393[0], t406[0])]);
																														{
																															let t410 = splat64(0u64);
																															t407 = R(core::array::from_fn(|r| vbslq_u32(t408[0], t410[r], t407[r])));
																														}
																														if any(&t409) {
																															let t411 = ix_on(t409, t0);
																															let t412 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t411, 280);
																															let t413 = t412 + splat64(30u64.wrapping_mul(4u64));
																															let t414 = lda_u32(t413, t409);
																															let t415 = shr64(x2, 32u64 as u32);
																															let t416: R<1> = R([t415[0]]);
																															let t417: R<1> = R([vceqq_u32(t414[0], t416[0])]);
																															let mut t418 = Z2;
																															let t419: R<1> = R([vandq_u32(t409[0], t417[0])]);
																															let t420: R<1> = R([vbicq_u32(t409[0], t417[0])]);
																															if any(&t419) {
																																let t421 = ix_on(t419, t0);
																																let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t421, 280);
																																let t423 = ix_on(t419, t0);
																																let t424 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t423, 280);
																																let t425 = t424 + splat64(31u64.wrapping_mul(4u64));
																																let t426 = lda_u32(t425, t419);
																																let t427: R<1> = R([t426[0]]);
																																let t428 = t422 - cat_w(t427, Z1);
																																t418 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t428[r], t418[r])));
																															}
																															if any(&t420) {
																																let t429 = ix_on(t420, t0);
																																let t430 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t429, 280);
																																let t431 = t430 + splat64(30u64.wrapping_mul(4u64));
																																let t432 = lda_u32(t431, t420);
																																let t433: R<1> = R([vceqq_u32(t432[0], t27[0])]);
																																let mut t434 = Z2;
																																let t435: R<1> = R([vandq_u32(t420[0], t433[0])]);
																																let t436: R<1> = R([vbicq_u32(t420[0], t433[0])]);
																																{
																																	let t437 = splat64(0u64);
																																	t434 = R(core::array::from_fn(|r| vbslq_u32(t435[0], t437[r], t434[r])));
																																}
																																if any(&t436) {
																																	let t438 = ix_on(t436, t0);
																																	let t439 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t438, 280);
																																	let t440 = t439 + splat64(32u64.wrapping_mul(4u64));
																																	let t441 = lda_u32(t440, t436);
																																	let t442 = shr64(x2, 32u64 as u32);
																																	let t443: R<1> = R([t442[0]]);
																																	let t444: R<1> = R([vceqq_u32(t441[0], t443[0])]);
																																	let mut t445 = Z2;
																																	let t446: R<1> = R([vandq_u32(t436[0], t444[0])]);
																																	let t447: R<1> = R([vbicq_u32(t436[0], t444[0])]);
																																	if any(&t446) {
																																		let t448 = ix_on(t446, t0);
																																		let t449 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t448, 280);
																																		let t450 = ix_on(t446, t0);
																																		let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t450, 280);
																																		let t452 = t451 + splat64(33u64.wrapping_mul(4u64));
																																		let t453 = lda_u32(t452, t446);
																																		let t454: R<1> = R([t453[0]]);
																																		let t455 = t449 - cat_w(t454, Z1);
																																		t445 = R(core::array::from_fn(|r| vbslq_u32(t446[0], t455[r], t445[r])));
																																	}
																																	if any(&t447) {
																																		let t456 = ix_on(t447, t0);
																																		let t457 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t456, 280);
																																		let t458 = t457 + splat64(32u64.wrapping_mul(4u64));
																																		let t459 = lda_u32(t458, t447);
																																		let t460: R<1> = R([vceqq_u32(t459[0], t27[0])]);
																																		let mut t461 = Z2;
																																		let t462: R<1> = R([vandq_u32(t447[0], t460[0])]);
																																		let t463: R<1> = R([vbicq_u32(t447[0], t460[0])]);
																																		{
																																			let t464 = splat64(0u64);
																																			t461 = R(core::array::from_fn(|r| vbslq_u32(t462[0], t464[r], t461[r])));
																																		}
																																		if any(&t463) {
																																			let t465 = ix_on(t463, t0);
																																			let t466 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t465, 280);
																																			let t467 = t466 + splat64(34u64.wrapping_mul(4u64));
																																			let t468 = lda_u32(t467, t463);
																																			let t469 = shr64(x2, 32u64 as u32);
																																			let t470: R<1> = R([t469[0]]);
																																			let t471: R<1> = R([vceqq_u32(t468[0], t470[0])]);
																																			let mut t472 = Z2;
																																			let t473: R<1> = R([vandq_u32(t463[0], t471[0])]);
																																			let t474: R<1> = R([vbicq_u32(t463[0], t471[0])]);
																																			if any(&t473) {
																																				let t475 = ix_on(t473, t0);
																																				let t476 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t475, 280);
																																				let t477 = ix_on(t473, t0);
																																				let t478 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t477, 280);
																																				let t479 = t478 + splat64(35u64.wrapping_mul(4u64));
																																				let t480 = lda_u32(t479, t473);
																																				let t481: R<1> = R([t480[0]]);
																																				let t482 = t476 - cat_w(t481, Z1);
																																				t472 = R(core::array::from_fn(|r| vbslq_u32(t473[0], t482[r], t472[r])));
																																			}
																																			if any(&t474) {
																																				let t483 = ix_on(t474, t0);
																																				let t484 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t483, 280);
																																				let t485 = t484 + splat64(34u64.wrapping_mul(4u64));
																																				let t486 = lda_u32(t485, t474);
																																				let t487: R<1> = R([vceqq_u32(t486[0], t27[0])]);
																																				let mut t488 = Z2;
																																				let t489: R<1> = R([vandq_u32(t474[0], t487[0])]);
																																				let t490: R<1> = R([vbicq_u32(t474[0], t487[0])]);
																																				{
																																					let t491 = splat64(0u64);
																																					t488 = R(core::array::from_fn(|r| vbslq_u32(t489[0], t491[r], t488[r])));
																																				}
																																				if any(&t490) {
																																					let t492 = ix_on(t490, t0);
																																					let t493 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t492, 280);
																																					let t494 = t493 + splat64(36u64.wrapping_mul(4u64));
																																					let t495 = lda_u32(t494, t490);
																																					let t496 = shr64(x2, 32u64 as u32);
																																					let t497: R<1> = R([t496[0]]);
																																					let t498: R<1> = R([vceqq_u32(t495[0], t497[0])]);
																																					let mut t499 = Z2;
																																					let t500: R<1> = R([vandq_u32(t490[0], t498[0])]);
																																					let t501: R<1> = R([vbicq_u32(t490[0], t498[0])]);
																																					if any(&t500) {
																																						let t502 = ix_on(t500, t0);
																																						let t503 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t502, 280);
																																						let t504 = ix_on(t500, t0);
																																						let t505 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t504, 280);
																																						let t506 = t505 + splat64(37u64.wrapping_mul(4u64));
																																						let t507 = lda_u32(t506, t500);
																																						let t508: R<1> = R([t507[0]]);
																																						let t509 = t503 - cat_w(t508, Z1);
																																						t499 = R(core::array::from_fn(|r| vbslq_u32(t500[0], t509[r], t499[r])));
																																					}
																																					if any(&t501) {
																																						let t510 = ix_on(t501, t0);
																																						let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t510, 280);
																																						let t512 = t511 + splat64(36u64.wrapping_mul(4u64));
																																						let t513 = lda_u32(t512, t501);
																																						let t514: R<1> = R([vceqq_u32(t513[0], t27[0])]);
																																						let mut t515 = Z2;
																																						let t516: R<1> = R([vandq_u32(t501[0], t514[0])]);
																																						let t517: R<1> = R([vbicq_u32(t501[0], t514[0])]);
																																						{
																																							let t518 = splat64(0u64);
																																							t515 = R(core::array::from_fn(|r| vbslq_u32(t516[0], t518[r], t515[r])));
																																						}
																																						if any(&t517) {
																																							let t519 = ix_on(t517, t0);
																																							let t520 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t519, 280);
																																							let t521 = t520 + splat64(38u64.wrapping_mul(4u64));
																																							let t522 = lda_u32(t521, t517);
																																							let t523 = shr64(x2, 32u64 as u32);
																																							let t524: R<1> = R([t523[0]]);
																																							let t525: R<1> = R([vceqq_u32(t522[0], t524[0])]);
																																							let mut t526 = Z2;
																																							let t527: R<1> = R([vandq_u32(t517[0], t525[0])]);
																																							let t528: R<1> = R([vbicq_u32(t517[0], t525[0])]);
																																							if any(&t527) {
																																								let t529 = ix_on(t527, t0);
																																								let t530 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t529, 280);
																																								let t531 = ix_on(t527, t0);
																																								let t532 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t531, 280);
																																								let t533 = t532 + splat64(39u64.wrapping_mul(4u64));
																																								let t534 = lda_u32(t533, t527);
																																								let t535: R<1> = R([t534[0]]);
																																								let t536 = t530 - cat_w(t535, Z1);
																																								t526 = R(core::array::from_fn(|r| vbslq_u32(t527[0], t536[r], t526[r])));
																																							}
																																							if any(&t528) {
																																								let t537 = ix_on(t528, t0);
																																								let t538 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t537, 280);
																																								let t539 = t538 + splat64(38u64.wrapping_mul(4u64));
																																								let t540 = lda_u32(t539, t528);
																																								let t541: R<1> = R([vceqq_u32(t540[0], t27[0])]);
																																								let mut t542 = Z2;
																																								let t543: R<1> = R([vandq_u32(t528[0], t541[0])]);
																																								let t544: R<1> = R([vbicq_u32(t528[0], t541[0])]);
																																								{
																																									let t545 = splat64(0u64);
																																									t542 = R(core::array::from_fn(|r| vbslq_u32(t543[0], t545[r], t542[r])));
																																								}
																																								{
																																									let t546 = splat64(0u64);
																																									t542 = R(core::array::from_fn(|r| vbslq_u32(t544[0], t546[r], t542[r])));
																																								}
																																								t526 = R(core::array::from_fn(|r| vbslq_u32(t528[0], t542[r], t526[r])));
																																							}
																																							t515 = R(core::array::from_fn(|r| vbslq_u32(t517[0], t526[r], t515[r])));
																																						}
																																						t499 = R(core::array::from_fn(|r| vbslq_u32(t501[0], t515[r], t499[r])));
																																					}
																																					t488 = R(core::array::from_fn(|r| vbslq_u32(t490[0], t499[r], t488[r])));
																																				}
																																				t472 = R(core::array::from_fn(|r| vbslq_u32(t474[0], t488[r], t472[r])));
																																			}
																																			t461 = R(core::array::from_fn(|r| vbslq_u32(t463[0], t472[r], t461[r])));
																																		}
																																		t445 = R(core::array::from_fn(|r| vbslq_u32(t447[0], t461[r], t445[r])));
																																	}
																																	t434 = R(core::array::from_fn(|r| vbslq_u32(t436[0], t445[r], t434[r])));
																																}
																																t418 = R(core::array::from_fn(|r| vbslq_u32(t420[0], t434[r], t418[r])));
																															}
																															t407 = R(core::array::from_fn(|r| vbslq_u32(t409[0], t418[r], t407[r])));
																														}
																														t391 = R(core::array::from_fn(|r| vbslq_u32(t393[0], t407[r], t391[r])));
																													}
																													t380 = R(core::array::from_fn(|r| vbslq_u32(t382[0], t391[r], t380[r])));
																												}
																												t364 = R(core::array::from_fn(|r| vbslq_u32(t366[0], t380[r], t364[r])));
																											}
																											t353 = R(core::array::from_fn(|r| vbslq_u32(t355[0], t364[r], t353[r])));
																										}
																										t337 = R(core::array::from_fn(|r| vbslq_u32(t339[0], t353[r], t337[r])));
																									}
																									t326 = R(core::array::from_fn(|r| vbslq_u32(t328[0], t337[r], t326[r])));
																								}
																								t310 = R(core::array::from_fn(|r| vbslq_u32(t312[0], t326[r], t310[r])));
																							}
																							t299 = R(core::array::from_fn(|r| vbslq_u32(t301[0], t310[r], t299[r])));
																						}
																						t283 = R(core::array::from_fn(|r| vbslq_u32(t285[0], t299[r], t283[r])));
																					}
																					t272 = R(core::array::from_fn(|r| vbslq_u32(t274[0], t283[r], t272[r])));
																				}
																				t256 = R(core::array::from_fn(|r| vbslq_u32(t258[0], t272[r], t256[r])));
																			}
																			t245 = R(core::array::from_fn(|r| vbslq_u32(t247[0], t256[r], t245[r])));
																		}
																		t229 = R(core::array::from_fn(|r| vbslq_u32(t231[0], t245[r], t229[r])));
																	}
																	t218 = R(core::array::from_fn(|r| vbslq_u32(t220[0], t229[r], t218[r])));
																}
																t202 = R(core::array::from_fn(|r| vbslq_u32(t204[0], t218[r], t202[r])));
															}
															t191 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t202[r], t191[r])));
														}
														t175 = R(core::array::from_fn(|r| vbslq_u32(t177[0], t191[r], t175[r])));
													}
													t164 = R(core::array::from_fn(|r| vbslq_u32(t166[0], t175[r], t164[r])));
												}
												t148 = R(core::array::from_fn(|r| vbslq_u32(t150[0], t164[r], t148[r])));
											}
											t137 = R(core::array::from_fn(|r| vbslq_u32(t139[0], t148[r], t137[r])));
										}
										t121 = R(core::array::from_fn(|r| vbslq_u32(t123[0], t137[r], t121[r])));
									}
									t110 = R(core::array::from_fn(|r| vbslq_u32(t112[0], t121[r], t110[r])));
								}
								t94 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t110[r], t94[r])));
							}
							t83 = R(core::array::from_fn(|r| vbslq_u32(t85[0], t94[r], t83[r])));
						}
						t67 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t83[r], t67[r])));
					}
					t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t67[r], t56[r])));
				}
				t40 = R(core::array::from_fn(|r| vbslq_u32(t42[0], t56[r], t40[r])));
			}
			t29 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t40[r], t29[r])));
		}
		t12 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t29[r], t12[r])));
	}
	let t547: R<1> = R([x2[0]]);
	let t548: R<1> = R([t547[0]]);
	res = t12 + cat_w(t548, Z1);
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aadaeb906155f57(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i75070219de7368b5(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0 = id48491391a37ad16(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x4)))));
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t1)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(*((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 1) as *mut R<1>))))));
	return res;
}

/// `own_bloom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8af221291e0dc410(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x4 = Z1;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = idaf11e0ce7804221(l, lid0, live, x1, x2);
	let t0 = ic011848b981a63cb(l, lid0, live, x1, x2, 0u32);
	x5 = if9d96bdcd169dfc8(l, lid0, live, x0b, x0i, x3, t0);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		x6 = splat64(2611923443488327891u64);
		x7 = 0u32;
		let mut t4 = t3;
		loop {
			let t5 = splat(x7);
			let t6: R<1> = R([vcltq_u32(t5[0], x4[0])]);
			t4 = R([vandq_u32(t4[0], t6[0])]);
			if !any(&t4) { break; }
			let t7: R<1>;
			let t8 = bits(&t4);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t11 = [0u32; 16];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i45a7f71f59c91c44(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x7);
					t11[j] = t13;
				}
				t7 = core::mem::transmute::<[u32; 16], R<1>>(t11);
			} else {
				t7 = ic011848b981a63cb(l, lid0, t4, x1, x2, x7);
			}
			let t14 = if9d96bdcd169dfc8(l, lid0, t4, x0b, x0i, x3, t7);
			let t15 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t4)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x6)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t14)))));
			x6 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t15[r], x6[r])));
			let t16: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t17 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t18 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t3)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x6)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(24301u64))));
		x5 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t18[r], x5[r])));
	}
	res = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_bloom_hash(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x5)))));
	return res;
}

/// `wv_chain_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b008846a4031683(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(488u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = x0 + cat_w(t5, Z1);
	res = lda_u32(t6, live);
	return res;
}


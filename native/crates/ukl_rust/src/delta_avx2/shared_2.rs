//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `scan_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09a326857403bec3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, mut x3: R<1>) -> [[u8; 32]; 8] {
	let mut x11 = [[0u8; 56]; 8];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x4_26: u16 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [Z1; 13];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	x4_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x4_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x4_28 = t0;
	let t1: R<1> = R([vcltq_u32(x3[0], x2[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ia6b5768d1d484c62(l, lid0, t2, (x0.wrapping_add(24usize) as *const *const u8).read_unaligned(), x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 24);
		x4_0 = R([vbslq_u32(t2[0], t6[0], x4_0[0])]);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t7, 24);
		x4_4 = R([vbslq_u32(t2[0], t8[0], x4_4[0])]);
		let t9 = ix_on(t2, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		x4_8 = R([vbslq_u32(t2[0], t10[0], x4_8[0])]);
		let t11 = ix_on(t2, t4);
		let t12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t11, 24);
		x4_12 = R([vbslq_u32(t2[0], t12[0], x4_12[0])]);
		let t13 = ix_on(t2, t4);
		let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t13, 24);
		x4_16 = R([vbslq_u32(t2[0], t14[0], x4_16[0])]);
		let t15 = ix_on(t2, t4);
		let t16 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(20) as *const u8, t15, 24);
		x4_20 = R([vbslq_u32(t2[0], t16[0], x4_20[0])]);
		let mut t17 = [[0u8; 32]; 8];
		let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
		let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
		let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
		let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
		let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
		let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
		let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
		for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t18[j]); (t17[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t17[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t22[j]); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t23[j]); (t17[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t24[j] != 0); (t17[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t25[j] != 0); (t17[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t17[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t26[j]); }
		let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
		for j in 0..8 { if t27[j] != 0 { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x3 = R([vsubq_u32(x3[0], x2[0])]);
		x5 = (x1.wrapping_add(344usize) as *const u32).read_unaligned();
		x6 = (x1.wrapping_add(348usize) as *const u32).read_unaligned();
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x3[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = i6e79adbd32c800ab(l, lid0, t30, x1, 488u32, 488u32.wrapping_add(x5));
			let t32 = splat((t31.as_ptr() as *const u32).read_unaligned());
			x4_0 = R([vbslq_u32(t30[0], t32[0], x4_0[0])]);
			let t33 = splat((t31.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x4_4 = R([vbslq_u32(t30[0], t33[0], x4_4[0])]);
			let t34 = splat((t31.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x4_8 = R([vbslq_u32(t30[0], t34[0], x4_8[0])]);
			let t35 = splat((t31.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x4_12 = R([vbslq_u32(t30[0], t35[0], x4_12[0])]);
			let t36 = splat((t31.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x4_16 = R([vbslq_u32(t30[0], t36[0], x4_16[0])]);
			let t37 = splat((t31.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x4_20 = R([vbslq_u32(t30[0], t37[0], x4_20[0])]);
			let t38 = splat(336u32);
			x4_28 = R([vbslq_u32(t30[0], t38[0], x4_28[0])]);
			let mut t39 = [[0u8; 32]; 8];
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
			let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
			let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
			for j in 0..8 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); (t39[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t42[j]); (t39[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t43[j]); (t39[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t44[j]); (t39[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t45[j]); (t39[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t46[j] != 0); (t39[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t47[j] != 0); (t39[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t39[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t48[j]); }
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
			for j in 0..8 { if t49[j] != 0 { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t50 = splat(1u32);
			let t51: R<1> = R([vceqq_u32(x3[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			if any(&t52) {
				let t53 = i6e79adbd32c800ab(l, lid0, t52, x1, 488u32.wrapping_add(x5), 488u32.wrapping_add(x5).wrapping_add(x6));
				let t54 = splat((t53.as_ptr() as *const u32).read_unaligned());
				x4_0 = R([vbslq_u32(t52[0], t54[0], x4_0[0])]);
				let t55 = splat((t53.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x4_4 = R([vbslq_u32(t52[0], t55[0], x4_4[0])]);
				let t56 = splat((t53.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x4_8 = R([vbslq_u32(t52[0], t56[0], x4_8[0])]);
				let t57 = splat((t53.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x4_12 = R([vbslq_u32(t52[0], t57[0], x4_12[0])]);
				let t58 = splat((t53.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x4_16 = R([vbslq_u32(t52[0], t58[0], x4_16[0])]);
				let t59 = splat((t53.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x4_20 = R([vbslq_u32(t52[0], t59[0], x4_20[0])]);
				let t60 = splat(340u32);
				x4_28 = R([vbslq_u32(t52[0], t60[0], x4_28[0])]);
				let mut t61 = [[0u8; 32]; 8];
				let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
				let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
				let t70 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
				for j in 0..8 { (t61[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t62[j]); (t61[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t61[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t66[j]); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t67[j]); (t61[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t68[j] != 0); (t61[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t69[j] != 0); (t61[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t61[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t70[j]); }
				let t71 = core::mem::transmute::<R<1>, [u32; 8]>(t52);
				for j in 0..8 { if t71[j] != 0 { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				let t72 = splat(2u32);
				let t73: R<1> = R([vsubq_u32(x3[0], t72[0])]);
				x7 = R([vshlq_u32(t73[0], vdupq_n_s32(-1))]);
				let t74: R<2>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t77 = [0u32; 16];
					let mut t78 = t75;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i549b476427d77a98(l, lid0, splat(u32::MAX), x0, t76[j]);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<2>>(t77);
				} else {
					let t81 = splat64(x0 as usize as u64);
					t74 = iadd55a9bdecd8be8(l, lid0, live, t81, x7);
				}
				x8 = R([t74[0]]);
				let t82: R<1> = R([vsubq_u32(x3[0], t72[0])]);
				let t83: R<1> = R([vandq_u32(t82[0], vdupq_n_u32(1u32))]);
				let t84 = splat(4u32);
				let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
				let t86: R<1> = R([vaddq_u32(x8[0], t85[0])]);
				let t87 = ix_on(live, t86);
				x9 = ld_u32(x1 as *const u8, t87, 1);
				let t88: R<1> = R([vsubq_u32(x3[0], t72[0])]);
				let t89: R<1> = R([vandq_u32(t88[0], vdupq_n_u32(1u32))]);
				x10 = R([vceqq_u32(t89[0], t50[0])]);
				let mut t90 = Z1;
				let t91: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t92: R<1> = R([vbicq_u32(live[0], x10[0])]);
				{
					t90 = R([vbslq_u32(t91[0], t84[0], t90[0])]);
				}
				{
					t90 = R([vbslq_u32(t92[0], t28[0], t90[0])]);
				}
				x4_28 = R([vaddq_u32(x8[0], t90[0])]);
				let mut t93 = Z1;
				let t94: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t95: R<1> = R([vbicq_u32(live[0], x10[0])]);
				{
					let t96: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t97: R<1> = R([vshrq_n_u32::<31>(t96[0])]);
					t93 = R([vbslq_u32(t94[0], t97[0], t93[0])]);
				}
				{
					let t98: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t99 = splat(4294967294u32);
					let t100: R<1> = R([vceqq_u32(x9[0], t99[0])]);
					let t101: R<1> = R([vorrq_u32(t98[0], t100[0])]);
					let t102: R<1> = R([vshrq_n_u32::<31>(t101[0])]);
					t93 = R([vbslq_u32(t95[0], t102[0], t93[0])]);
				}
				x4_24 = R([vtstq_u32(t93[0], t93[0])]);
				let t103: R<1> = R([vmvnq_u32(x4_24[0])]);
				let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
				if any(&t104) {
					let t105 = i6e79adbd32c800ab(l, lid0, t104, x1, 0u32, 0u32);
					let t106 = splat((t105.as_ptr() as *const u32).read_unaligned());
					x4_0 = R([vbslq_u32(t104[0], t106[0], x4_0[0])]);
					let t107 = splat((t105.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x4_4 = R([vbslq_u32(t104[0], t107[0], x4_4[0])]);
					let t108 = splat((t105.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x4_8 = R([vbslq_u32(t104[0], t108[0], x4_8[0])]);
					let t109 = splat((t105.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x4_12 = R([vbslq_u32(t104[0], t109[0], x4_12[0])]);
					let t110 = splat((t105.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x4_16 = R([vbslq_u32(t104[0], t110[0], x4_16[0])]);
					let t111 = splat((t105.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x4_20 = R([vbslq_u32(t104[0], t111[0], x4_20[0])]);
					let mut t112 = [[0u8; 32]; 8];
					let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
					let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
					let t115 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
					let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
					let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
					let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
					let t119 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
					let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
					let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
					for j in 0..8 { (t112[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t113[j]); (t112[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t114[j]); (t112[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t115[j]); (t112[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t116[j]); (t112[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t119[j] != 0); (t112[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t120[j] != 0); (t112[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t112[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t121[j]); }
					let t122 = core::mem::transmute::<R<1>, [u32; 8]>(t104);
					for j in 0..8 { if t122[j] != 0 { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], t104[0])]);
				}
				if any(&live) {
					let t123 = ic2fbafca171fa9aa(l, lid0, live, x0, x7);
					let t124 = core::mem::transmute::<R<1>, [u32; 8]>(live);
					for j in 0..8 { if t124[j] != 0 { core::ptr::copy(((t123.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t125 = Z1;
					let t126: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t127: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t126) {
						let t128 = iota(0u32);
						let t129 = ix_on(t126, t128);
						let t130 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t129, 56);
						t125 = R([vbslq_u32(t126[0], t130[0], t125[0])]);
					}
					if any(&t127) {
						let t131 = iota(0u32);
						let t132 = ix_on(t127, t131);
						let t133 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t132, 56);
						t125 = R([vbslq_u32(t127[0], t133[0], t125[0])]);
					}
					x4_24 = R([vtstq_u32(t125[0], t125[0])]);
					let t134: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					x4_25 = R([vorrq_u32(x10[0], t134[0])]);
					let mut t135 = Z2;
					let t136: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t137: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t138 = iota(0u32);
						let t139: R<1> = R([vmulq_u32(t138[0], vdupq_n_u32(56))]);
						let t140: R<1> = R([vmulhiq_u32(t138[0], vdupq_n_u32(56))]);
						let t141 = cat_w(lo(t139), lo(t140));
						let t142 = splat64((x11.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t141;
						let t143 = cat_w(lo(t142), hi(t142));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t136[0], t143[r], t135[r])));
					}
					{
						let t144 = iota(0u32);
						let t145: R<1> = R([vmulq_u32(t144[0], vdupq_n_u32(56))]);
						let t146: R<1> = R([vmulhiq_u32(t144[0], vdupq_n_u32(56))]);
						let t147 = cat_w(lo(t145), lo(t146));
						let t148 = splat64((x11.as_mut_ptr() as *const u8) as usize as u64) + t147;
						let t149 = cat_w(lo(t148), hi(t148));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t137[0], t149[r], t135[r])));
					}
					x4_0 = lda_u32(t135, live);
					let t150 = t135 + splat64(4u64);
					x4_4 = lda_u32(t150, live);
					let t151 = t135 + splat64(8u64);
					x4_8 = lda_u32(t151, live);
					let t152 = t135 + splat64(12u64);
					x4_12 = lda_u32(t152, live);
					let t153 = t135 + splat64(16u64);
					x4_16 = lda_u32(t153, live);
					let t154 = t135 + splat64(20u64);
					x4_20 = lda_u32(t154, live);
					let mut t155 = [[0u8; 32]; 8];
					let t156 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
					let t157 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
					let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
					let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
					let t160 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
					let t161 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
					let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
					let t163 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
					let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
					for j in 0..8 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t162[j] != 0); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t163[j] != 0); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t164[j]); }
					let t165 = core::mem::transmute::<R<1>, [u32; 8]>(live);
					for j in 0..8 { if t165[j] != 0 { res[j] = (((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `cache_index_room`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09bfa32b7b3a4511(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i12904d9fceec0513(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `clif_tape_parent`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a7553c7c3bf2745(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = i58cde8b99c95b09e(l, lid0, x0, x1, x2, x3);
		return res;
	}
	res = if3cadad170d07119(l, lid0, x0, x1, x2, x3);
	return res;
}

/// `work_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0aa8d24318f1973d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = i90a502af94061c4f(l, lid0, live, 552u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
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

/// `delta_sort_again`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ae9de9c8bf4cb17(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(16u32.wrapping_mul(x3));
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() ^ 1u32);
	res = 16u32.wrapping_mul(x3) < x2;
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b08943fc415f9de(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i19afb7a1c8e1c410(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], t0[0])]);
	let t3 = splat(336u32);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `src_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b1cfc492c872b06(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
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
			let t14 = i374425182cddefce(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `kill_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b695c2e87aec63a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t4 = splat(x6);
	x7 = R([vmulq_u32(t3[0], t4[0])]);
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<1> = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t8 = splat(x4);
	x8 = R([vmulq_u32(t7[0], t8[0])]);
	let t9: R<1>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(8 * r))));
	} else {
		let mut t11 = Z1;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16: R<1> = R([vsubq_u32(t0[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t16[0])]);
	let t17: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t18 = splat(x6);
	let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
	let mut t20 = Z1;
	let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
	let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
	{
		t20 = R([vbslq_u32(t21[0], x3[0], t20[0])]);
	}
	{
		let t23 = splat(x6);
		let t24: R<1> = R([vaddq_u32(x7[0], t23[0])]);
		t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
	}
	x11 = t20;
	x12 = x7;
	let mut t25 = live;
	loop {
		let t26: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t25 = R([vandq_u32(t25[0], t26[0])]);
		if !any(&t25) { break; }
		let mut t27 = Z1;
		let t28: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t29: R<1> = R([vandq_u32(t25[0], t28[0])]);
		if any(&t29) {
			t27 = R([vorrq_u32(t27[0], t29[0])]);
		}
		let t30: R<1> = R([vbicq_u32(vandq_u32(t25[0], live[0]), t27[0])]);
		if any(&t30) {
			x13 = x12;
			let t31: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t32 = splat(x4);
			let t33: R<1> = R([vcltq_u32(t31[0], t32[0])]);
			let mut t34 = Z1;
			let t35: R<1> = R([vandq_u32(t30[0], t33[0])]);
			let t36: R<1> = R([vbicq_u32(t30[0], t33[0])]);
			{
				t34 = R([vbslq_u32(t35[0], x11[0], t34[0])]);
			}
			{
				let t37 = splat(x4);
				let t38: R<1> = R([vaddq_u32(x12[0], t37[0])]);
				t34 = R([vbslq_u32(t36[0], t38[0], t34[0])]);
			}
			x14 = t34;
			let mut t39 = t30;
			loop {
				let t40: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t41[0], vdupq_n_s32(-1))]);
				let t42 = splat(4u32);
				let t43: R<1> = R([vmulq_u32(t42[0], x15[0])]);
				let t44 = splat(x2);
				let t45: R<1> = R([vaddq_u32(t44[0], t43[0])]);
				let t46 = ix_on(t39, t45);
				let t47 = ld_u32(x1 as *const u8, t46, 1);
				let t48: R<1>;
				let t49 = bits(&t39);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t52 = [0u32; 8];
					let mut t53 = t49;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, t50[j], t51[j]);
						t52[j] = if t54 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t52);
				} else {
					t48 = i2c6b2c14cad040fb(l, lid0, t39, x0, t47, x9);
				}
				let t55: R<1> = R([vandq_u32(t39[0], t48[0])]);
				{
					let t56 = splat(1u32);
					let t57: R<1> = R([vaddq_u32(x15[0], t56[0])]);
					x13 = R([vbslq_u32(t55[0], t57[0], x13[0])]);
				}
				let t58: R<1> = R([vbicq_u32(t39[0], t48[0])]);
				{
					x14 = R([vbslq_u32(t58[0], x15[0], x14[0])]);
				}
			}
			let t59: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t60: R<1> = R([vaddq_u32(x10[0], t59[0])]);
			x10 = R([vbslq_u32(t30[0], t60[0], x10[0])]);
		}
		let t61: R<1> = R([vandq_u32(t25[0], live[0])]);
		let t62 = splat(x4);
		let t63: R<1> = R([vaddq_u32(x12[0], t62[0])]);
		x12 = R([vbslq_u32(t61[0], t63[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0be9b95ce77278f4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		t0 = idb90ef6f2db55143(l, lid0, live, x0, x1, a0);
	}
	res = t0;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c7755f49ff7ced9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 280);
	i7027bd2a5f43b330(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 280);
	res = i8662c43f4e55a1aa(l, lid0, live, t4, x1, x2);
	return res;
}

/// `ukl_reduce64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c8f0abfc36d3c6c(l: &Launch, lid0: u32, x0: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z1;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<2>;
	if ((x0) == (1u32)) {
		let mut t1 = Z2;
		let t2: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x1[r], t1[r])));
		}
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(t2[0], x2[r], t1[r])));
		}
		t0 = t1;
	} else {
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x2[r], t3[r])));
		}
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], x1[r], t3[r])));
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d309f8837085f1d(l: &Launch, lid0: u32, x0: R<2>, x1: u32, x2: u32, arg29_x3: *const u8) -> [[u8; 16]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = i1ce004b41c940797(l, lid0, x7, x8);
		if ((x4) as u64 + 7) < ((x8) as u64) {
		} else if (((x4) as u64 + 7) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			{
				let t4 = x7 + x9;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], x7[r])));
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(7u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			let t9: R<1> = R([x7[0]]);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg29_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<1> = R([t11[0]]);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg29_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t12)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg29_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg29_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 8];
	let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x14_0);
	for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[8 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..8 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0da41ddeb96d7acb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = i7951f63b382b448e(l, lid0, live, x0, x1, x2, 3u32);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x5 = i055efe942d03c7e3(l, lid0, live, x0, x1, x2, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x4[0])]);
	let t4 = ia66c7ab3719bcb6e(l, lid0, live, x0, x1, x2, x5, t3, 8u32);
	let t5 = i021962cfc8765814(l, lid0, live, x4);
	res = t4 & t5;
	return res;
}

/// `span_set`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dbf0ffad259971c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
	let mut x5: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x5 = (x1 & (!x4.wrapping_sub(1u32))) as i64;
	let t0: i32;
	if ((x3) == (0u32)) {
		t0 = 0i32;
	} else {
		t0 = (x2 as i64).wrapping_sub(x5).checked_div(x4 as i64).unwrap_or(0) as i32;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut i32).write_unaligned(t0);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x3);
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ddfe0a7e0b0e79f(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = (*x0)[1];
	res = i18b97ddc2c8f4952(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), t1, x1);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0df47e3f69b398a5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let [mut x4, mut x6, mut x7, mut x13] = [Z1; 4];
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x4 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x5 = i0da41ddeb96d7acb(l, lid0, live, x0, x1, x2, x4);
	let t0 = splat(8u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	x7 = R([vsubq_u32(x3[0], x6[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x7[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x5[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t10 = [0u32; 8];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic98fe408eba121a3(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, 1u32);
				t10[j] = t12;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t5 = i7951f63b382b448e(l, lid0, live, x0, x1, x2, 1u32);
		}
		let t13 = splat(1u32);
		let t14: R<1> = R([vceqq_u32(t5[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
		if any(&t15) {
			let t16: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t17: R<1>;
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
				let mut t23 = [0u32; 8];
				let mut t24 = t18;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i542dd618bd791b93(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, 2u32, t22[j]);
					t23[j] = t25;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				t17 = i055efe942d03c7e3(l, lid0, live, x0, x1, x2, 2u32, t16);
			}
			let t26 = splat(1023u32);
			let t27: R<1> = R([vandq_u32(x6[0], t26[0])]);
			let t28: R<2>;
			let t29 = bits(&live);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t17);
				let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
				let mut t35 = [0u32; 16];
				let mut t36 = t29;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i9c6c934080944aa7(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], t34[j], 8u32);
					let t38: u64 = t37;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t28 = core::mem::transmute::<[u32; 16], R<2>>(t35);
			} else {
				t28 = ia66c7ab3719bcb6e(l, lid0, live, x0, x1, x2, t17, t27, 8u32);
			}
			x8 = t28;
			let t39 = splat(7u32);
			let t40: R<1> = R([vsubq_u32(t39[0], x7[0])]);
			let t41: R<1> = R([vmulq_u32(t40[0], t0[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = shrv64(splat64(!0u64), t42);
			x9 = t43 & splat64(!255u64);
			x8 = x8 & x9;
			x10 = R(core::array::from_fn(|r| vmvnq_u32(x8[r])));
			let t44 = x10 & splat64(9187201950435737471u64);
			let t45 = t44 + splat64(9187201950435737471u64);
			let t46 = t45 | x10;
			let t47 = !t46;
			x11 = t47 & splat64(9259542123273814144u64);
			let t48 = x11 & x9;
			let t49 = eq64(t48, splat64(0u64));
			let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
			if any(&t50) {
				let t51 = x8 & splat64(71777214294589695u64);
				let t52 = shr64(x8, 8u64 as u32);
				let t53 = t52 & splat64(71777214294589695u64);
				let t54 = t51 + t53;
				x8 = R(core::array::from_fn(|r| vbslq_u32(t50[0], t54[r], x8[r])));
				let t55 = x8 & splat64(281470681808895u64);
				let t56 = shr64(x8, 16u64 as u32);
				let t57 = t56 & splat64(281470681808895u64);
				let t58 = t55 + t57;
				x8 = R(core::array::from_fn(|r| vbslq_u32(t50[0], t58[r], x8[r])));
				let t59 = splat(4294967295u32);
				let t60: R<1> = R([vandq_u32(x8[0], t59[0])]);
				let t61 = shr64(x8, 32u64 as u32);
				let t62 = cat_w(t60, Z1) + t61;
				x8 = R(core::array::from_fn(|r| vbslq_u32(t50[0], t62[r], x8[r])));
				let t63 = x5 + x8;
				let t64: R<1> = R([t63[0]]);
				res = R([vbslq_u32(t50[0], t64[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
		}
		if any(&live) {
			x12 = x5;
			x13 = R([vaddq_u32(x6[0], t13[0])]);
			let mut t65 = live;
			loop {
				let t66: R<1> = R([vcleq_u32(x13[0], x3[0])]);
				t65 = R([vandq_u32(t65[0], t66[0])]);
				if !any(&t65) { break; }
				let t67: R<2>;
				let t68 = bits(&t65);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t70 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t71 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let t72 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
					let mut t73 = [0u32; 16];
					let mut t74 = t68;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = i1dffbde4ca76f791(l, lid0, splat(u32::MAX), ((t69[8 + j] as u64) << 32 | t69[j] as u64) as usize as *const u8, ((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8, ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, 1u32, t72[j]);
						t73[j] = vgetq_lane_u32::<0>(t75[0]);
						t73[8 + j] = vgetq_lane_u32::<0>(t75[1]);
					}
					t67 = core::mem::transmute::<[u32; 16], R<2>>(t73);
				} else {
					t67 = i3562a663d79800f1(l, lid0, t65, x0, x1, x2, 1u32, x13);
				}
				let t76 = x12 + t67;
				x12 = R(core::array::from_fn(|r| vbslq_u32(t65[0], t76[r], x12[r])));
				let t77: R<1> = R([vandq_u32(t65[0], live[0])]);
				let t78: R<1> = R([vaddq_u32(x13[0], t13[0])]);
				let t79 = x13;
				x13 = t78;
			}
			let t80: R<1> = R([x12[0]]);
			res = R([vbslq_u32(live[0], t80[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `kill_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e2a76dc9c2b1481(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x6 = x4.wrapping_mul(16u32);
	x7 = x5.checked_div(x6).unwrap_or(0).wrapping_mul(x6);
	x8 = x5.checked_div(x4).unwrap_or(0).wrapping_mul(x4);
	x9 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned();
	x10 = x7.wrapping_add(x5.wrapping_sub(x8));
	let t0: u32;
	if (((x3).wrapping_sub(x7)) < (x6)) {
		t0 = x3;
	} else {
		t0 = x7.wrapping_add(x6);
	}
	x11 = t0;
	x12 = x7;
	't1: loop {
		if !(x12 < x11) { break; }
		't2: {
			if ((x12) == (x8)) {
				break 't2;
			}
			x13 = x12;
			let t3: u32;
			if (((x11).wrapping_sub(x12)) < (x4)) {
				t3 = x11;
			} else {
				t3 = x12.wrapping_add(x4);
			}
			x14 = t3;
			loop {
				if !(x13 < x14) { break; }
				x15 = x13.wrapping_add(x14).checked_div(2u32).unwrap_or(0);
				let t4: u32 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x15)) as u64) as usize) as *const u32).read_unaligned();
				let t5 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, t4, x9);
				if t5 {
					x13 = x15.wrapping_add(1u32);
				} else {
					x14 = x15;
				}
			}
			x10 = x10.wrapping_add(x13.wrapping_sub(x12));
		}
		x12 = x12.wrapping_add(x4);
	}
	res = x10;
	return res;
}

/// `k_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e2f8fc94ddb5f59(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1 = [0u8; 32];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x1.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2u32);
	res = ((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e5e4786c9cbaee0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ic2d7e5a1cd64532c(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(x3.wrapping_add(1u32));
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e6c1d7e587d3802(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6c40b92d20ca353a(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `k0_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e6e5d808e3990d6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: i64, x6: R<2>, x7: R<2>) {
	let mut x8 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], t6[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10: R<1>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i0e2f8fc94ddb5f59(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = i0e2f8fc94ddb5f59(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 136);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 136);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t17);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			iafb49baa218721ba(l, lid0, t9, t17, t19, 0u32, x2);
		}
		let t25 = ix_on(t9, t0);
		let t26 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t25, 136);
		let t27 = ix_on(t9, t0);
		let t28 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t27, 136);
		let t29 = bits(&t9);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
			let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 1u32, ((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64);
			}
		} else {
			iafb49baa218721ba(l, lid0, t9, t26, t28, 1u32, x3);
		}
		let t34 = splat(2u32);
		let t35: R<1> = R([vcgtq_u32(x8[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(t35[0], t9[0])]);
		if any(&t36) {
			let t37 = ix_on(t9, t0);
			let t38 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t37, 136);
			let t39 = ix_on(t9, t0);
			let t40 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t39, 136);
			let t41 = bits(&t9);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(t40);
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t45 = t41;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64);
				}
			} else {
				iafb49baa218721ba(l, lid0, t9, t38, t40, 2u32, x4);
			}
		}
		let t46 = splat(3u32);
		let t47: R<1> = R([vcgtq_u32(x8[0], t46[0])]);
		let t48: R<1> = R([vandq_u32(t47[0], t9[0])]);
		if any(&t48) {
			let t49 = ix_on(t9, t0);
			let t50 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t49, 136);
			let t51 = ix_on(t9, t0);
			let t52 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t51, 136);
			let t53 = bits(&t9);
			if t53.count_ones() <= 2 {
				let t54 = core::mem::transmute::<R<2>, [u32; 16]>(t50);
				let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t52);
				let mut t56 = t53;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], 3u32, x5);
				}
			} else {
				let t57 = splat64(x5 as u64);
				iafb49baa218721ba(l, lid0, t9, t50, t52, 3u32, t57);
			}
			let t58 = ix_on(t9, t0);
			let t59 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t58, 136);
			let t60 = ix_on(t9, t0);
			let t61 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 136);
			let t62 = bits(&t9);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t61);
				let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 4u32, ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64);
				}
			} else {
				iafb49baa218721ba(l, lid0, t9, t59, t61, 4u32, x6);
			}
			let t67 = ix_on(t9, t0);
			let t68 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t67, 136);
			let t69 = ix_on(t9, t0);
			let t70 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t69, 136);
			let t71 = bits(&t9);
			if t71.count_ones() <= 2 {
				let t72 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
				let t73 = core::mem::transmute::<R<1>, [u32; 8]>(t70);
				let t74 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
				let mut t75 = t71;
				while t75 != 0 {
					let j = t75.trailing_zeros() as usize;
					t75 &= t75 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], 5u32, ((t74[8 + j] as u64) << 32 | t74[j] as u64) as i64);
				}
			} else {
				iafb49baa218721ba(l, lid0, t9, t68, t70, 5u32, x7);
			}
		}
		let t76 = ix_on(t9, t0);
		let t77 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t76, 136);
		let t78 = ix_on(t9, t0);
		let t79 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t78, 136);
		let t80 = ix_on(t9, t0);
		let t81 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t80, 136);
		let t82 = bits(&t9);
		if t82.count_ones() <= 2 {
			let t83 = core::mem::transmute::<R<2>, [u32; 16]>(t77);
			let t84 = core::mem::transmute::<R<1>, [u32; 8]>(t79);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(t81);
			let mut t86 = t82;
			while t86 != 0 {
				let j = t86.trailing_zeros() as usize;
				t86 &= t86 - 1;
				ia01749e3fb8a189c(l, lid0, splat(u32::MAX), ((t83[8 + j] as u64) << 32 | t83[j] as u64) as usize as *const u8, t84[j], t85[j] as i32);
			}
		} else {
			i32ca016f1705c17e(l, lid0, t9, t77, t79, t81);
		}
		let t87 = ix_on(t9, t0);
		let t88 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t87, 136);
		let t89 = t88;
		let t90 = splat(1u32);
		let t91: R<1> = R([vaddq_u32(t88[0], t90[0])]);
		let t92 = words1(t0);
		stj_u32(t9, t91, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t92[j] as usize * 136));
	}
	let t93 = ix_on(live, t0);
	let t94 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t93, 136);
	let t95 = t94;
	let t96 = splat(1u32);
	let t97: R<1> = R([vaddq_u32(t94[0], t96[0])]);
	let t98 = words1(t0);
	stj_u32(live, t97, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t98[j] as usize * 136));
}

/// `sk_byte`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f21845251b93e01(l: &Launch, lid0: u32, x0: *const u8) -> u8 {
	let mut live = splat(u32::MAX);
	let mut res: u8 = 0;
	if (((x0.wrapping_add(8usize) as *const u32).read_unaligned()) >= ((x0.wrapping_add(12usize) as *const u32).read_unaligned())) {
		(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
		res = 0u8;
		return res;
	}
	let t0 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	(x0.wrapping_add(8usize) as *mut u32).write_unaligned((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0 as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned();
	return res;
}

/// `sk_page_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i100fd5a2e5555371(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z1;
		let t7 = words1(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z1);
		let t8 = eq64(x4, splat64(0u64));
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		{
			let t10 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
			if any(&t9) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
		}
		let t11 = splat64(2u64) * x4;
		let t12 = t11 * splat64(x2);
		let t13 = t12 + splat64(x2.wrapping_mul(x2));
		let t14 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) + t13;
		let t15 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
		let t16 = bits(&live);
		if t16 != 0 { let j = 31 - t16.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t15[8 + j] as u64) << 32 | t15[j] as u64); }
		let t17 = ix_on(live, x3);
		let t18 = x0.wrapping_add(2384usize) as *const u32;
		let mut t19 = Z1;
		let t20 = words1(t17);
		t19 = ldj_u32(|j| t18.add(t20[j] as usize) as *const u8);
		let t21 = splat(x2 as u32);
		let t22: R<1> = R([vaddq_u32(t19[0], t21[0])]);
		let t23 = words1(x3);
		stj_u32(live, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
		let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_work`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1015ce79a5c9f648(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	x1 = lda_u64(t2, live);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 208);
	let t5 = t4 + splat64(8u64);
	let t6 = x1 - splat64(1u64);
	let t7 = t6 * splat64(32u64);
	x2 = t5 + t7;
	let t8 = addrs_w(x2, live);
	let t9 = eq64(x1, splat64(0u64));
	let t10 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let t11 = splat(4294967295u32);
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vorrq_u32(t9[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(t13[0], live[0])]);
	if any(&t14) {
		res = splat64(0u64);
		return res;
	}
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t15, 208);
	let t17 = t16 + splat64(0u64.wrapping_mul(4u64));
	let t18 = lda_u32(t17, live);
	let t19 = x2 + splat64(16u64);
	let t20: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
	let t21 = ldj_u64(|j| (t20[j] as *const u8) as *const u8);
	let t22 = shr64(t21, 32u64 as u32);
	let t23: R<1> = R([t22[0]]);
	let t24: R<1> = R([vceqq_u32(t18[0], t23[0])]);
	let mut t25 = Z2;
	let t26: R<1> = R([vandq_u32(live[0], t24[0])]);
	let t27: R<1> = R([vbicq_u32(live[0], t24[0])]);
	if any(&t26) {
		let t28 = ix_on(t26, t0);
		let t29 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t28, 208);
		let t30 = ix_on(t26, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t30, 208);
		let t32 = t31 + splat64(1u64.wrapping_mul(4u64));
		let t33 = lda_u32(t32, t26);
		let t34: R<1> = R([t33[0]]);
		let t35 = t29 - cat_w(t34, Z1);
		t25 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t35[r], t25[r])));
	}
	if any(&t27) {
		let t36 = ix_on(t27, t0);
		let t37 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t36, 208);
		let t38 = t37 + splat64(0u64.wrapping_mul(4u64));
		let t39 = lda_u32(t38, t27);
		let t40 = Z1;
		let t41: R<1> = R([vceqq_u32(t39[0], t40[0])]);
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(t27[0], t41[0])]);
		let t44: R<1> = R([vbicq_u32(t27[0], t41[0])]);
		{
			let t45 = splat64(0u64);
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		if any(&t44) {
			let t46 = ix_on(t44, t0);
			let t47 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t46, 208);
			let t48 = t47 + splat64(2u64.wrapping_mul(4u64));
			let t49 = lda_u32(t48, t44);
			let t50 = x2 + splat64(16u64);
			let t51: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
			let t52 = ldj_u64(|j| (t51[j] as *const u8) as *const u8);
			let t53 = shr64(t52, 32u64 as u32);
			let t54: R<1> = R([t53[0]]);
			let t55: R<1> = R([vceqq_u32(t49[0], t54[0])]);
			let mut t56 = Z2;
			let t57: R<1> = R([vandq_u32(t44[0], t55[0])]);
			let t58: R<1> = R([vbicq_u32(t44[0], t55[0])]);
			if any(&t57) {
				let t59 = ix_on(t57, t0);
				let t60 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t59, 208);
				let t61 = ix_on(t57, t0);
				let t62 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t61, 208);
				let t63 = t62 + splat64(3u64.wrapping_mul(4u64));
				let t64 = lda_u32(t63, t57);
				let t65: R<1> = R([t64[0]]);
				let t66 = t60 - cat_w(t65, Z1);
				t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t66[r], t56[r])));
			}
			if any(&t58) {
				let t67 = ix_on(t58, t0);
				let t68 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t67, 208);
				let t69 = t68 + splat64(2u64.wrapping_mul(4u64));
				let t70 = lda_u32(t69, t58);
				let t71: R<1> = R([vceqq_u32(t70[0], t40[0])]);
				let mut t72 = Z2;
				let t73: R<1> = R([vandq_u32(t58[0], t71[0])]);
				let t74: R<1> = R([vbicq_u32(t58[0], t71[0])]);
				{
					let t75 = splat64(0u64);
					t72 = R(core::array::from_fn(|r| vbslq_u32(t73[0], t75[r], t72[r])));
				}
				if any(&t74) {
					let t76 = ix_on(t74, t0);
					let t77 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t76, 208);
					let t78 = t77 + splat64(4u64.wrapping_mul(4u64));
					let t79 = lda_u32(t78, t74);
					let t80 = x2 + splat64(16u64);
					let t81: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
					let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
					let t83 = shr64(t82, 32u64 as u32);
					let t84: R<1> = R([t83[0]]);
					let t85: R<1> = R([vceqq_u32(t79[0], t84[0])]);
					let mut t86 = Z2;
					let t87: R<1> = R([vandq_u32(t74[0], t85[0])]);
					let t88: R<1> = R([vbicq_u32(t74[0], t85[0])]);
					if any(&t87) {
						let t89 = ix_on(t87, t0);
						let t90 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t89, 208);
						let t91 = ix_on(t87, t0);
						let t92 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t91, 208);
						let t93 = t92 + splat64(5u64.wrapping_mul(4u64));
						let t94 = lda_u32(t93, t87);
						let t95: R<1> = R([t94[0]]);
						let t96 = t90 - cat_w(t95, Z1);
						t86 = R(core::array::from_fn(|r| vbslq_u32(t87[0], t96[r], t86[r])));
					}
					if any(&t88) {
						let t97 = ix_on(t88, t0);
						let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t97, 208);
						let t99 = t98 + splat64(4u64.wrapping_mul(4u64));
						let t100 = lda_u32(t99, t88);
						let t101: R<1> = R([vceqq_u32(t100[0], t40[0])]);
						let mut t102 = Z2;
						let t103: R<1> = R([vandq_u32(t88[0], t101[0])]);
						let t104: R<1> = R([vbicq_u32(t88[0], t101[0])]);
						{
							let t105 = splat64(0u64);
							t102 = R(core::array::from_fn(|r| vbslq_u32(t103[0], t105[r], t102[r])));
						}
						if any(&t104) {
							let t106 = ix_on(t104, t0);
							let t107 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t106, 208);
							let t108 = t107 + splat64(6u64.wrapping_mul(4u64));
							let t109 = lda_u32(t108, t104);
							let t110 = x2 + splat64(16u64);
							let t111: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
							let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
							let t113 = shr64(t112, 32u64 as u32);
							let t114: R<1> = R([t113[0]]);
							let t115: R<1> = R([vceqq_u32(t109[0], t114[0])]);
							let mut t116 = Z2;
							let t117: R<1> = R([vandq_u32(t104[0], t115[0])]);
							let t118: R<1> = R([vbicq_u32(t104[0], t115[0])]);
							if any(&t117) {
								let t119 = ix_on(t117, t0);
								let t120 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t119, 208);
								let t121 = ix_on(t117, t0);
								let t122 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t121, 208);
								let t123 = t122 + splat64(7u64.wrapping_mul(4u64));
								let t124 = lda_u32(t123, t117);
								let t125: R<1> = R([t124[0]]);
								let t126 = t120 - cat_w(t125, Z1);
								t116 = R(core::array::from_fn(|r| vbslq_u32(t117[0], t126[r], t116[r])));
							}
							if any(&t118) {
								let t127 = ix_on(t118, t0);
								let t128 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t127, 208);
								let t129 = t128 + splat64(6u64.wrapping_mul(4u64));
								let t130 = lda_u32(t129, t118);
								let t131: R<1> = R([vceqq_u32(t130[0], t40[0])]);
								let mut t132 = Z2;
								let t133: R<1> = R([vandq_u32(t118[0], t131[0])]);
								let t134: R<1> = R([vbicq_u32(t118[0], t131[0])]);
								{
									let t135 = splat64(0u64);
									t132 = R(core::array::from_fn(|r| vbslq_u32(t133[0], t135[r], t132[r])));
								}
								if any(&t134) {
									let t136 = ix_on(t134, t0);
									let t137 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t136, 208);
									let t138 = t137 + splat64(8u64.wrapping_mul(4u64));
									let t139 = lda_u32(t138, t134);
									let t140 = x2 + splat64(16u64);
									let t141: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
									let t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
									let t143 = shr64(t142, 32u64 as u32);
									let t144: R<1> = R([t143[0]]);
									let t145: R<1> = R([vceqq_u32(t139[0], t144[0])]);
									let mut t146 = Z2;
									let t147: R<1> = R([vandq_u32(t134[0], t145[0])]);
									let t148: R<1> = R([vbicq_u32(t134[0], t145[0])]);
									if any(&t147) {
										let t149 = ix_on(t147, t0);
										let t150 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t149, 208);
										let t151 = ix_on(t147, t0);
										let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t151, 208);
										let t153 = t152 + splat64(9u64.wrapping_mul(4u64));
										let t154 = lda_u32(t153, t147);
										let t155: R<1> = R([t154[0]]);
										let t156 = t150 - cat_w(t155, Z1);
										t146 = R(core::array::from_fn(|r| vbslq_u32(t147[0], t156[r], t146[r])));
									}
									if any(&t148) {
										let t157 = ix_on(t148, t0);
										let t158 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t157, 208);
										let t159 = t158 + splat64(8u64.wrapping_mul(4u64));
										let t160 = lda_u32(t159, t148);
										let t161: R<1> = R([vceqq_u32(t160[0], t40[0])]);
										let mut t162 = Z2;
										let t163: R<1> = R([vandq_u32(t148[0], t161[0])]);
										let t164: R<1> = R([vbicq_u32(t148[0], t161[0])]);
										{
											let t165 = splat64(0u64);
											t162 = R(core::array::from_fn(|r| vbslq_u32(t163[0], t165[r], t162[r])));
										}
										if any(&t164) {
											let t166 = ix_on(t164, t0);
											let t167 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t166, 208);
											let t168 = t167 + splat64(10u64.wrapping_mul(4u64));
											let t169 = lda_u32(t168, t164);
											let t170 = x2 + splat64(16u64);
											let t171: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
											let t172 = ldj_u64(|j| (t171[j] as *const u8) as *const u8);
											let t173 = shr64(t172, 32u64 as u32);
											let t174: R<1> = R([t173[0]]);
											let t175: R<1> = R([vceqq_u32(t169[0], t174[0])]);
											let mut t176 = Z2;
											let t177: R<1> = R([vandq_u32(t164[0], t175[0])]);
											let t178: R<1> = R([vbicq_u32(t164[0], t175[0])]);
											if any(&t177) {
												let t179 = ix_on(t177, t0);
												let t180 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t179, 208);
												let t181 = ix_on(t177, t0);
												let t182 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t181, 208);
												let t183 = t182 + splat64(11u64.wrapping_mul(4u64));
												let t184 = lda_u32(t183, t177);
												let t185: R<1> = R([t184[0]]);
												let t186 = t180 - cat_w(t185, Z1);
												t176 = R(core::array::from_fn(|r| vbslq_u32(t177[0], t186[r], t176[r])));
											}
											if any(&t178) {
												let t187 = ix_on(t178, t0);
												let t188 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t187, 208);
												let t189 = t188 + splat64(10u64.wrapping_mul(4u64));
												let t190 = lda_u32(t189, t178);
												let t191: R<1> = R([vceqq_u32(t190[0], t40[0])]);
												let mut t192 = Z2;
												let t193: R<1> = R([vandq_u32(t178[0], t191[0])]);
												let t194: R<1> = R([vbicq_u32(t178[0], t191[0])]);
												{
													let t195 = splat64(0u64);
													t192 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t195[r], t192[r])));
												}
												if any(&t194) {
													let t196 = ix_on(t194, t0);
													let t197 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t196, 208);
													let t198 = t197 + splat64(12u64.wrapping_mul(4u64));
													let t199 = lda_u32(t198, t194);
													let t200 = x2 + splat64(16u64);
													let t201: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
													let t202 = ldj_u64(|j| (t201[j] as *const u8) as *const u8);
													let t203 = shr64(t202, 32u64 as u32);
													let t204: R<1> = R([t203[0]]);
													let t205: R<1> = R([vceqq_u32(t199[0], t204[0])]);
													let mut t206 = Z2;
													let t207: R<1> = R([vandq_u32(t194[0], t205[0])]);
													let t208: R<1> = R([vbicq_u32(t194[0], t205[0])]);
													if any(&t207) {
														let t209 = ix_on(t207, t0);
														let t210 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t209, 208);
														let t211 = ix_on(t207, t0);
														let t212 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t211, 208);
														let t213 = t212 + splat64(13u64.wrapping_mul(4u64));
														let t214 = lda_u32(t213, t207);
														let t215: R<1> = R([t214[0]]);
														let t216 = t210 - cat_w(t215, Z1);
														t206 = R(core::array::from_fn(|r| vbslq_u32(t207[0], t216[r], t206[r])));
													}
													if any(&t208) {
														let t217 = ix_on(t208, t0);
														let t218 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t217, 208);
														let t219 = t218 + splat64(12u64.wrapping_mul(4u64));
														let t220 = lda_u32(t219, t208);
														let t221: R<1> = R([vceqq_u32(t220[0], t40[0])]);
														let mut t222 = Z2;
														let t223: R<1> = R([vandq_u32(t208[0], t221[0])]);
														let t224: R<1> = R([vbicq_u32(t208[0], t221[0])]);
														{
															let t225 = splat64(0u64);
															t222 = R(core::array::from_fn(|r| vbslq_u32(t223[0], t225[r], t222[r])));
														}
														if any(&t224) {
															let t226 = ix_on(t224, t0);
															let t227 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t226, 208);
															let t228 = t227 + splat64(14u64.wrapping_mul(4u64));
															let t229 = lda_u32(t228, t224);
															let t230 = x2 + splat64(16u64);
															let t231: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
															let t232 = ldj_u64(|j| (t231[j] as *const u8) as *const u8);
															let t233 = shr64(t232, 32u64 as u32);
															let t234: R<1> = R([t233[0]]);
															let t235: R<1> = R([vceqq_u32(t229[0], t234[0])]);
															let mut t236 = Z2;
															let t237: R<1> = R([vandq_u32(t224[0], t235[0])]);
															let t238: R<1> = R([vbicq_u32(t224[0], t235[0])]);
															if any(&t237) {
																let t239 = ix_on(t237, t0);
																let t240 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t239, 208);
																let t241 = ix_on(t237, t0);
																let t242 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t241, 208);
																let t243 = t242 + splat64(15u64.wrapping_mul(4u64));
																let t244 = lda_u32(t243, t237);
																let t245: R<1> = R([t244[0]]);
																let t246 = t240 - cat_w(t245, Z1);
																t236 = R(core::array::from_fn(|r| vbslq_u32(t237[0], t246[r], t236[r])));
															}
															if any(&t238) {
																let t247 = ix_on(t238, t0);
																let t248 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t247, 208);
																let t249 = t248 + splat64(14u64.wrapping_mul(4u64));
																let t250 = lda_u32(t249, t238);
																let t251: R<1> = R([vceqq_u32(t250[0], t40[0])]);
																let mut t252 = Z2;
																let t253: R<1> = R([vandq_u32(t238[0], t251[0])]);
																let t254: R<1> = R([vbicq_u32(t238[0], t251[0])]);
																{
																	let t255 = splat64(0u64);
																	t252 = R(core::array::from_fn(|r| vbslq_u32(t253[0], t255[r], t252[r])));
																}
																if any(&t254) {
																	let t256 = ix_on(t254, t0);
																	let t257 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t256, 208);
																	let t258 = t257 + splat64(16u64.wrapping_mul(4u64));
																	let t259 = lda_u32(t258, t254);
																	let t260 = x2 + splat64(16u64);
																	let t261: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																	let t262 = ldj_u64(|j| (t261[j] as *const u8) as *const u8);
																	let t263 = shr64(t262, 32u64 as u32);
																	let t264: R<1> = R([t263[0]]);
																	let t265: R<1> = R([vceqq_u32(t259[0], t264[0])]);
																	let mut t266 = Z2;
																	let t267: R<1> = R([vandq_u32(t254[0], t265[0])]);
																	let t268: R<1> = R([vbicq_u32(t254[0], t265[0])]);
																	if any(&t267) {
																		let t269 = ix_on(t267, t0);
																		let t270 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t269, 208);
																		let t271 = ix_on(t267, t0);
																		let t272 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t271, 208);
																		let t273 = t272 + splat64(17u64.wrapping_mul(4u64));
																		let t274 = lda_u32(t273, t267);
																		let t275: R<1> = R([t274[0]]);
																		let t276 = t270 - cat_w(t275, Z1);
																		t266 = R(core::array::from_fn(|r| vbslq_u32(t267[0], t276[r], t266[r])));
																	}
																	if any(&t268) {
																		let t277 = ix_on(t268, t0);
																		let t278 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t277, 208);
																		let t279 = t278 + splat64(16u64.wrapping_mul(4u64));
																		let t280 = lda_u32(t279, t268);
																		let t281: R<1> = R([vceqq_u32(t280[0], t40[0])]);
																		let mut t282 = Z2;
																		let t283: R<1> = R([vandq_u32(t268[0], t281[0])]);
																		let t284: R<1> = R([vbicq_u32(t268[0], t281[0])]);
																		{
																			let t285 = splat64(0u64);
																			t282 = R(core::array::from_fn(|r| vbslq_u32(t283[0], t285[r], t282[r])));
																		}
																		if any(&t284) {
																			let t286 = ix_on(t284, t0);
																			let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t286, 208);
																			let t288 = t287 + splat64(18u64.wrapping_mul(4u64));
																			let t289 = lda_u32(t288, t284);
																			let t290 = x2 + splat64(16u64);
																			let t291: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																			let t292 = ldj_u64(|j| (t291[j] as *const u8) as *const u8);
																			let t293 = shr64(t292, 32u64 as u32);
																			let t294: R<1> = R([t293[0]]);
																			let t295: R<1> = R([vceqq_u32(t289[0], t294[0])]);
																			let mut t296 = Z2;
																			let t297: R<1> = R([vandq_u32(t284[0], t295[0])]);
																			let t298: R<1> = R([vbicq_u32(t284[0], t295[0])]);
																			if any(&t297) {
																				let t299 = ix_on(t297, t0);
																				let t300 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t299, 208);
																				let t301 = ix_on(t297, t0);
																				let t302 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t301, 208);
																				let t303 = t302 + splat64(19u64.wrapping_mul(4u64));
																				let t304 = lda_u32(t303, t297);
																				let t305: R<1> = R([t304[0]]);
																				let t306 = t300 - cat_w(t305, Z1);
																				t296 = R(core::array::from_fn(|r| vbslq_u32(t297[0], t306[r], t296[r])));
																			}
																			if any(&t298) {
																				let t307 = ix_on(t298, t0);
																				let t308 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t307, 208);
																				let t309 = t308 + splat64(18u64.wrapping_mul(4u64));
																				let t310 = lda_u32(t309, t298);
																				let t311: R<1> = R([vceqq_u32(t310[0], t40[0])]);
																				let mut t312 = Z2;
																				let t313: R<1> = R([vandq_u32(t298[0], t311[0])]);
																				let t314: R<1> = R([vbicq_u32(t298[0], t311[0])]);
																				{
																					let t315 = splat64(0u64);
																					t312 = R(core::array::from_fn(|r| vbslq_u32(t313[0], t315[r], t312[r])));
																				}
																				if any(&t314) {
																					let t316 = ix_on(t314, t0);
																					let t317 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t316, 208);
																					let t318 = t317 + splat64(20u64.wrapping_mul(4u64));
																					let t319 = lda_u32(t318, t314);
																					let t320 = x2 + splat64(16u64);
																					let t321: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																					let t322 = ldj_u64(|j| (t321[j] as *const u8) as *const u8);
																					let t323 = shr64(t322, 32u64 as u32);
																					let t324: R<1> = R([t323[0]]);
																					let t325: R<1> = R([vceqq_u32(t319[0], t324[0])]);
																					let mut t326 = Z2;
																					let t327: R<1> = R([vandq_u32(t314[0], t325[0])]);
																					let t328: R<1> = R([vbicq_u32(t314[0], t325[0])]);
																					if any(&t327) {
																						let t329 = ix_on(t327, t0);
																						let t330 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t329, 208);
																						let t331 = ix_on(t327, t0);
																						let t332 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t331, 208);
																						let t333 = t332 + splat64(21u64.wrapping_mul(4u64));
																						let t334 = lda_u32(t333, t327);
																						let t335: R<1> = R([t334[0]]);
																						let t336 = t330 - cat_w(t335, Z1);
																						t326 = R(core::array::from_fn(|r| vbslq_u32(t327[0], t336[r], t326[r])));
																					}
																					if any(&t328) {
																						let t337 = ix_on(t328, t0);
																						let t338 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t337, 208);
																						let t339 = t338 + splat64(20u64.wrapping_mul(4u64));
																						let t340 = lda_u32(t339, t328);
																						let t341: R<1> = R([vceqq_u32(t340[0], t40[0])]);
																						let mut t342 = Z2;
																						let t343: R<1> = R([vandq_u32(t328[0], t341[0])]);
																						let t344: R<1> = R([vbicq_u32(t328[0], t341[0])]);
																						{
																							let t345 = splat64(0u64);
																							t342 = R(core::array::from_fn(|r| vbslq_u32(t343[0], t345[r], t342[r])));
																						}
																						if any(&t344) {
																							let t346 = ix_on(t344, t0);
																							let t347 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t346, 208);
																							let t348 = t347 + splat64(22u64.wrapping_mul(4u64));
																							let t349 = lda_u32(t348, t344);
																							let t350 = x2 + splat64(16u64);
																							let t351: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																							let t352 = ldj_u64(|j| (t351[j] as *const u8) as *const u8);
																							let t353 = shr64(t352, 32u64 as u32);
																							let t354: R<1> = R([t353[0]]);
																							let t355: R<1> = R([vceqq_u32(t349[0], t354[0])]);
																							let mut t356 = Z2;
																							let t357: R<1> = R([vandq_u32(t344[0], t355[0])]);
																							let t358: R<1> = R([vbicq_u32(t344[0], t355[0])]);
																							if any(&t357) {
																								let t359 = ix_on(t357, t0);
																								let t360 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t359, 208);
																								let t361 = ix_on(t357, t0);
																								let t362 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t361, 208);
																								let t363 = t362 + splat64(23u64.wrapping_mul(4u64));
																								let t364 = lda_u32(t363, t357);
																								let t365: R<1> = R([t364[0]]);
																								let t366 = t360 - cat_w(t365, Z1);
																								t356 = R(core::array::from_fn(|r| vbslq_u32(t357[0], t366[r], t356[r])));
																							}
																							if any(&t358) {
																								let t367 = ix_on(t358, t0);
																								let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t367, 208);
																								let t369 = t368 + splat64(22u64.wrapping_mul(4u64));
																								let t370 = lda_u32(t369, t358);
																								let t371: R<1> = R([vceqq_u32(t370[0], t40[0])]);
																								let mut t372 = Z2;
																								let t373: R<1> = R([vandq_u32(t358[0], t371[0])]);
																								let t374: R<1> = R([vbicq_u32(t358[0], t371[0])]);
																								{
																									let t375 = splat64(0u64);
																									t372 = R(core::array::from_fn(|r| vbslq_u32(t373[0], t375[r], t372[r])));
																								}
																								if any(&t374) {
																									let t376 = ix_on(t374, t0);
																									let t377 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t376, 208);
																									let t378 = t377 + splat64(24u64.wrapping_mul(4u64));
																									let t379 = lda_u32(t378, t374);
																									let t380 = x2 + splat64(16u64);
																									let t381: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																									let t382 = ldj_u64(|j| (t381[j] as *const u8) as *const u8);
																									let t383 = shr64(t382, 32u64 as u32);
																									let t384: R<1> = R([t383[0]]);
																									let t385: R<1> = R([vceqq_u32(t379[0], t384[0])]);
																									let mut t386 = Z2;
																									let t387: R<1> = R([vandq_u32(t374[0], t385[0])]);
																									let t388: R<1> = R([vbicq_u32(t374[0], t385[0])]);
																									if any(&t387) {
																										let t389 = ix_on(t387, t0);
																										let t390 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t389, 208);
																										let t391 = ix_on(t387, t0);
																										let t392 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t391, 208);
																										let t393 = t392 + splat64(25u64.wrapping_mul(4u64));
																										let t394 = lda_u32(t393, t387);
																										let t395: R<1> = R([t394[0]]);
																										let t396 = t390 - cat_w(t395, Z1);
																										t386 = R(core::array::from_fn(|r| vbslq_u32(t387[0], t396[r], t386[r])));
																									}
																									if any(&t388) {
																										let t397 = ix_on(t388, t0);
																										let t398 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t397, 208);
																										let t399 = t398 + splat64(24u64.wrapping_mul(4u64));
																										let t400 = lda_u32(t399, t388);
																										let t401: R<1> = R([vceqq_u32(t400[0], t40[0])]);
																										let mut t402 = Z2;
																										let t403: R<1> = R([vandq_u32(t388[0], t401[0])]);
																										let t404: R<1> = R([vbicq_u32(t388[0], t401[0])]);
																										{
																											let t405 = splat64(0u64);
																											t402 = R(core::array::from_fn(|r| vbslq_u32(t403[0], t405[r], t402[r])));
																										}
																										if any(&t404) {
																											let t406 = ix_on(t404, t0);
																											let t407 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t406, 208);
																											let t408 = t407 + splat64(26u64.wrapping_mul(4u64));
																											let t409 = lda_u32(t408, t404);
																											let t410 = x2 + splat64(16u64);
																											let t411: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																											let t412 = ldj_u64(|j| (t411[j] as *const u8) as *const u8);
																											let t413 = shr64(t412, 32u64 as u32);
																											let t414: R<1> = R([t413[0]]);
																											let t415: R<1> = R([vceqq_u32(t409[0], t414[0])]);
																											let mut t416 = Z2;
																											let t417: R<1> = R([vandq_u32(t404[0], t415[0])]);
																											let t418: R<1> = R([vbicq_u32(t404[0], t415[0])]);
																											if any(&t417) {
																												let t419 = ix_on(t417, t0);
																												let t420 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t419, 208);
																												let t421 = ix_on(t417, t0);
																												let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t421, 208);
																												let t423 = t422 + splat64(27u64.wrapping_mul(4u64));
																												let t424 = lda_u32(t423, t417);
																												let t425: R<1> = R([t424[0]]);
																												let t426 = t420 - cat_w(t425, Z1);
																												t416 = R(core::array::from_fn(|r| vbslq_u32(t417[0], t426[r], t416[r])));
																											}
																											if any(&t418) {
																												let t427 = ix_on(t418, t0);
																												let t428 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t427, 208);
																												let t429 = t428 + splat64(26u64.wrapping_mul(4u64));
																												let t430 = lda_u32(t429, t418);
																												let t431: R<1> = R([vceqq_u32(t430[0], t40[0])]);
																												let mut t432 = Z2;
																												let t433: R<1> = R([vandq_u32(t418[0], t431[0])]);
																												let t434: R<1> = R([vbicq_u32(t418[0], t431[0])]);
																												{
																													let t435 = splat64(0u64);
																													t432 = R(core::array::from_fn(|r| vbslq_u32(t433[0], t435[r], t432[r])));
																												}
																												if any(&t434) {
																													let t436 = ix_on(t434, t0);
																													let t437 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t436, 208);
																													let t438 = t437 + splat64(28u64.wrapping_mul(4u64));
																													let t439 = lda_u32(t438, t434);
																													let t440 = x2 + splat64(16u64);
																													let t441: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																													let t442 = ldj_u64(|j| (t441[j] as *const u8) as *const u8);
																													let t443 = shr64(t442, 32u64 as u32);
																													let t444: R<1> = R([t443[0]]);
																													let t445: R<1> = R([vceqq_u32(t439[0], t444[0])]);
																													let mut t446 = Z2;
																													let t447: R<1> = R([vandq_u32(t434[0], t445[0])]);
																													let t448: R<1> = R([vbicq_u32(t434[0], t445[0])]);
																													if any(&t447) {
																														let t449 = ix_on(t447, t0);
																														let t450 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t449, 208);
																														let t451 = ix_on(t447, t0);
																														let t452 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t451, 208);
																														let t453 = t452 + splat64(29u64.wrapping_mul(4u64));
																														let t454 = lda_u32(t453, t447);
																														let t455: R<1> = R([t454[0]]);
																														let t456 = t450 - cat_w(t455, Z1);
																														t446 = R(core::array::from_fn(|r| vbslq_u32(t447[0], t456[r], t446[r])));
																													}
																													if any(&t448) {
																														let t457 = ix_on(t448, t0);
																														let t458 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t457, 208);
																														let t459 = t458 + splat64(28u64.wrapping_mul(4u64));
																														let t460 = lda_u32(t459, t448);
																														let t461: R<1> = R([vceqq_u32(t460[0], t40[0])]);
																														let mut t462 = Z2;
																														let t463: R<1> = R([vandq_u32(t448[0], t461[0])]);
																														let t464: R<1> = R([vbicq_u32(t448[0], t461[0])]);
																														{
																															let t465 = splat64(0u64);
																															t462 = R(core::array::from_fn(|r| vbslq_u32(t463[0], t465[r], t462[r])));
																														}
																														if any(&t464) {
																															let t466 = ix_on(t464, t0);
																															let t467 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t466, 208);
																															let t468 = t467 + splat64(30u64.wrapping_mul(4u64));
																															let t469 = lda_u32(t468, t464);
																															let t470 = x2 + splat64(16u64);
																															let t471: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																															let t472 = ldj_u64(|j| (t471[j] as *const u8) as *const u8);
																															let t473 = shr64(t472, 32u64 as u32);
																															let t474: R<1> = R([t473[0]]);
																															let t475: R<1> = R([vceqq_u32(t469[0], t474[0])]);
																															let mut t476 = Z2;
																															let t477: R<1> = R([vandq_u32(t464[0], t475[0])]);
																															let t478: R<1> = R([vbicq_u32(t464[0], t475[0])]);
																															if any(&t477) {
																																let t479 = ix_on(t477, t0);
																																let t480 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t479, 208);
																																let t481 = ix_on(t477, t0);
																																let t482 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t481, 208);
																																let t483 = t482 + splat64(31u64.wrapping_mul(4u64));
																																let t484 = lda_u32(t483, t477);
																																let t485: R<1> = R([t484[0]]);
																																let t486 = t480 - cat_w(t485, Z1);
																																t476 = R(core::array::from_fn(|r| vbslq_u32(t477[0], t486[r], t476[r])));
																															}
																															if any(&t478) {
																																let t487 = ix_on(t478, t0);
																																let t488 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t487, 208);
																																let t489 = t488 + splat64(30u64.wrapping_mul(4u64));
																																let t490 = lda_u32(t489, t478);
																																let t491: R<1> = R([vceqq_u32(t490[0], t40[0])]);
																																let mut t492 = Z2;
																																let t493: R<1> = R([vandq_u32(t478[0], t491[0])]);
																																let t494: R<1> = R([vbicq_u32(t478[0], t491[0])]);
																																{
																																	let t495 = splat64(0u64);
																																	t492 = R(core::array::from_fn(|r| vbslq_u32(t493[0], t495[r], t492[r])));
																																}
																																if any(&t494) {
																																	let t496 = ix_on(t494, t0);
																																	let t497 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t496, 208);
																																	let t498 = t497 + splat64(32u64.wrapping_mul(4u64));
																																	let t499 = lda_u32(t498, t494);
																																	let t500 = x2 + splat64(16u64);
																																	let t501: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																	let t502 = ldj_u64(|j| (t501[j] as *const u8) as *const u8);
																																	let t503 = shr64(t502, 32u64 as u32);
																																	let t504: R<1> = R([t503[0]]);
																																	let t505: R<1> = R([vceqq_u32(t499[0], t504[0])]);
																																	let mut t506 = Z2;
																																	let t507: R<1> = R([vandq_u32(t494[0], t505[0])]);
																																	let t508: R<1> = R([vbicq_u32(t494[0], t505[0])]);
																																	if any(&t507) {
																																		let t509 = ix_on(t507, t0);
																																		let t510 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t509, 208);
																																		let t511 = ix_on(t507, t0);
																																		let t512 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t511, 208);
																																		let t513 = t512 + splat64(33u64.wrapping_mul(4u64));
																																		let t514 = lda_u32(t513, t507);
																																		let t515: R<1> = R([t514[0]]);
																																		let t516 = t510 - cat_w(t515, Z1);
																																		t506 = R(core::array::from_fn(|r| vbslq_u32(t507[0], t516[r], t506[r])));
																																	}
																																	if any(&t508) {
																																		let t517 = ix_on(t508, t0);
																																		let t518 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t517, 208);
																																		let t519 = t518 + splat64(32u64.wrapping_mul(4u64));
																																		let t520 = lda_u32(t519, t508);
																																		let t521: R<1> = R([vceqq_u32(t520[0], t40[0])]);
																																		let mut t522 = Z2;
																																		let t523: R<1> = R([vandq_u32(t508[0], t521[0])]);
																																		let t524: R<1> = R([vbicq_u32(t508[0], t521[0])]);
																																		{
																																			let t525 = splat64(0u64);
																																			t522 = R(core::array::from_fn(|r| vbslq_u32(t523[0], t525[r], t522[r])));
																																		}
																																		if any(&t524) {
																																			let t526 = ix_on(t524, t0);
																																			let t527 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t526, 208);
																																			let t528 = t527 + splat64(34u64.wrapping_mul(4u64));
																																			let t529 = lda_u32(t528, t524);
																																			let t530 = x2 + splat64(16u64);
																																			let t531: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																			let t532 = ldj_u64(|j| (t531[j] as *const u8) as *const u8);
																																			let t533 = shr64(t532, 32u64 as u32);
																																			let t534: R<1> = R([t533[0]]);
																																			let t535: R<1> = R([vceqq_u32(t529[0], t534[0])]);
																																			let mut t536 = Z2;
																																			let t537: R<1> = R([vandq_u32(t524[0], t535[0])]);
																																			let t538: R<1> = R([vbicq_u32(t524[0], t535[0])]);
																																			if any(&t537) {
																																				let t539 = ix_on(t537, t0);
																																				let t540 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t539, 208);
																																				let t541 = ix_on(t537, t0);
																																				let t542 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t541, 208);
																																				let t543 = t542 + splat64(35u64.wrapping_mul(4u64));
																																				let t544 = lda_u32(t543, t537);
																																				let t545: R<1> = R([t544[0]]);
																																				let t546 = t540 - cat_w(t545, Z1);
																																				t536 = R(core::array::from_fn(|r| vbslq_u32(t537[0], t546[r], t536[r])));
																																			}
																																			if any(&t538) {
																																				let t547 = ix_on(t538, t0);
																																				let t548 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t547, 208);
																																				let t549 = t548 + splat64(34u64.wrapping_mul(4u64));
																																				let t550 = lda_u32(t549, t538);
																																				let t551: R<1> = R([vceqq_u32(t550[0], t40[0])]);
																																				let mut t552 = Z2;
																																				let t553: R<1> = R([vandq_u32(t538[0], t551[0])]);
																																				let t554: R<1> = R([vbicq_u32(t538[0], t551[0])]);
																																				{
																																					let t555 = splat64(0u64);
																																					t552 = R(core::array::from_fn(|r| vbslq_u32(t553[0], t555[r], t552[r])));
																																				}
																																				if any(&t554) {
																																					let t556 = ix_on(t554, t0);
																																					let t557 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t556, 208);
																																					let t558 = t557 + splat64(36u64.wrapping_mul(4u64));
																																					let t559 = lda_u32(t558, t554);
																																					let t560 = x2 + splat64(16u64);
																																					let t561: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																					let t562 = ldj_u64(|j| (t561[j] as *const u8) as *const u8);
																																					let t563 = shr64(t562, 32u64 as u32);
																																					let t564: R<1> = R([t563[0]]);
																																					let t565: R<1> = R([vceqq_u32(t559[0], t564[0])]);
																																					let mut t566 = Z2;
																																					let t567: R<1> = R([vandq_u32(t554[0], t565[0])]);
																																					let t568: R<1> = R([vbicq_u32(t554[0], t565[0])]);
																																					if any(&t567) {
																																						let t569 = ix_on(t567, t0);
																																						let t570 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t569, 208);
																																						let t571 = ix_on(t567, t0);
																																						let t572 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t571, 208);
																																						let t573 = t572 + splat64(37u64.wrapping_mul(4u64));
																																						let t574 = lda_u32(t573, t567);
																																						let t575: R<1> = R([t574[0]]);
																																						let t576 = t570 - cat_w(t575, Z1);
																																						t566 = R(core::array::from_fn(|r| vbslq_u32(t567[0], t576[r], t566[r])));
																																					}
																																					if any(&t568) {
																																						let t577 = ix_on(t568, t0);
																																						let t578 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t577, 208);
																																						let t579 = t578 + splat64(36u64.wrapping_mul(4u64));
																																						let t580 = lda_u32(t579, t568);
																																						let t581: R<1> = R([vceqq_u32(t580[0], t40[0])]);
																																						let mut t582 = Z2;
																																						let t583: R<1> = R([vandq_u32(t568[0], t581[0])]);
																																						let t584: R<1> = R([vbicq_u32(t568[0], t581[0])]);
																																						{
																																							let t585 = splat64(0u64);
																																							t582 = R(core::array::from_fn(|r| vbslq_u32(t583[0], t585[r], t582[r])));
																																						}
																																						if any(&t584) {
																																							let t586 = ix_on(t584, t0);
																																							let t587 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t586, 208);
																																							let t588 = t587 + splat64(38u64.wrapping_mul(4u64));
																																							let t589 = lda_u32(t588, t584);
																																							let t590 = x2 + splat64(16u64);
																																							let t591: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																							let t592 = ldj_u64(|j| (t591[j] as *const u8) as *const u8);
																																							let t593 = shr64(t592, 32u64 as u32);
																																							let t594: R<1> = R([t593[0]]);
																																							let t595: R<1> = R([vceqq_u32(t589[0], t594[0])]);
																																							let mut t596 = Z2;
																																							let t597: R<1> = R([vandq_u32(t584[0], t595[0])]);
																																							let t598: R<1> = R([vbicq_u32(t584[0], t595[0])]);
																																							if any(&t597) {
																																								let t599 = ix_on(t597, t0);
																																								let t600 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t599, 208);
																																								let t601 = ix_on(t597, t0);
																																								let t602 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t601, 208);
																																								let t603 = t602 + splat64(39u64.wrapping_mul(4u64));
																																								let t604 = lda_u32(t603, t597);
																																								let t605: R<1> = R([t604[0]]);
																																								let t606 = t600 - cat_w(t605, Z1);
																																								t596 = R(core::array::from_fn(|r| vbslq_u32(t597[0], t606[r], t596[r])));
																																							}
																																							if any(&t598) {
																																								let t607 = ix_on(t598, t0);
																																								let t608 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t607, 208);
																																								let t609 = t608 + splat64(38u64.wrapping_mul(4u64));
																																								let t610 = lda_u32(t609, t598);
																																								let t611: R<1> = R([vceqq_u32(t610[0], t40[0])]);
																																								let mut t612 = Z2;
																																								let t613: R<1> = R([vandq_u32(t598[0], t611[0])]);
																																								let t614: R<1> = R([vbicq_u32(t598[0], t611[0])]);
																																								{
																																									let t615 = splat64(0u64);
																																									t612 = R(core::array::from_fn(|r| vbslq_u32(t613[0], t615[r], t612[r])));
																																								}
																																								{
																																									let t616 = splat64(0u64);
																																									t612 = R(core::array::from_fn(|r| vbslq_u32(t614[0], t616[r], t612[r])));
																																								}
																																								t596 = R(core::array::from_fn(|r| vbslq_u32(t598[0], t612[r], t596[r])));
																																							}
																																							t582 = R(core::array::from_fn(|r| vbslq_u32(t584[0], t596[r], t582[r])));
																																						}
																																						t566 = R(core::array::from_fn(|r| vbslq_u32(t568[0], t582[r], t566[r])));
																																					}
																																					t552 = R(core::array::from_fn(|r| vbslq_u32(t554[0], t566[r], t552[r])));
																																				}
																																				t536 = R(core::array::from_fn(|r| vbslq_u32(t538[0], t552[r], t536[r])));
																																			}
																																			t522 = R(core::array::from_fn(|r| vbslq_u32(t524[0], t536[r], t522[r])));
																																		}
																																		t506 = R(core::array::from_fn(|r| vbslq_u32(t508[0], t522[r], t506[r])));
																																	}
																																	t492 = R(core::array::from_fn(|r| vbslq_u32(t494[0], t506[r], t492[r])));
																																}
																																t476 = R(core::array::from_fn(|r| vbslq_u32(t478[0], t492[r], t476[r])));
																															}
																															t462 = R(core::array::from_fn(|r| vbslq_u32(t464[0], t476[r], t462[r])));
																														}
																														t446 = R(core::array::from_fn(|r| vbslq_u32(t448[0], t462[r], t446[r])));
																													}
																													t432 = R(core::array::from_fn(|r| vbslq_u32(t434[0], t446[r], t432[r])));
																												}
																												t416 = R(core::array::from_fn(|r| vbslq_u32(t418[0], t432[r], t416[r])));
																											}
																											t402 = R(core::array::from_fn(|r| vbslq_u32(t404[0], t416[r], t402[r])));
																										}
																										t386 = R(core::array::from_fn(|r| vbslq_u32(t388[0], t402[r], t386[r])));
																									}
																									t372 = R(core::array::from_fn(|r| vbslq_u32(t374[0], t386[r], t372[r])));
																								}
																								t356 = R(core::array::from_fn(|r| vbslq_u32(t358[0], t372[r], t356[r])));
																							}
																							t342 = R(core::array::from_fn(|r| vbslq_u32(t344[0], t356[r], t342[r])));
																						}
																						t326 = R(core::array::from_fn(|r| vbslq_u32(t328[0], t342[r], t326[r])));
																					}
																					t312 = R(core::array::from_fn(|r| vbslq_u32(t314[0], t326[r], t312[r])));
																				}
																				t296 = R(core::array::from_fn(|r| vbslq_u32(t298[0], t312[r], t296[r])));
																			}
																			t282 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t296[r], t282[r])));
																		}
																		t266 = R(core::array::from_fn(|r| vbslq_u32(t268[0], t282[r], t266[r])));
																	}
																	t252 = R(core::array::from_fn(|r| vbslq_u32(t254[0], t266[r], t252[r])));
																}
																t236 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t252[r], t236[r])));
															}
															t222 = R(core::array::from_fn(|r| vbslq_u32(t224[0], t236[r], t222[r])));
														}
														t206 = R(core::array::from_fn(|r| vbslq_u32(t208[0], t222[r], t206[r])));
													}
													t192 = R(core::array::from_fn(|r| vbslq_u32(t194[0], t206[r], t192[r])));
												}
												t176 = R(core::array::from_fn(|r| vbslq_u32(t178[0], t192[r], t176[r])));
											}
											t162 = R(core::array::from_fn(|r| vbslq_u32(t164[0], t176[r], t162[r])));
										}
										t146 = R(core::array::from_fn(|r| vbslq_u32(t148[0], t162[r], t146[r])));
									}
									t132 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t146[r], t132[r])));
								}
								t116 = R(core::array::from_fn(|r| vbslq_u32(t118[0], t132[r], t116[r])));
							}
							t102 = R(core::array::from_fn(|r| vbslq_u32(t104[0], t116[r], t102[r])));
						}
						t86 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t102[r], t86[r])));
					}
					t72 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t86[r], t72[r])));
				}
				t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t72[r], t56[r])));
			}
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t56[r], t42[r])));
		}
		t25 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t42[r], t25[r])));
	}
	let t617 = x2 + splat64(16u64);
	let t618: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
	let t619 = ldj_u64(|j| (t618[j] as *const u8) as *const u8);
	let t620: R<1> = R([t619[0]]);
	let t621: R<1> = R([t620[0]]);
	let t622 = t25 + cat_w(t621, Z1);
	res = t622 + splat64(320u64);
	return res;
}

/// `consolidate_segments_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i102ea49e40c60308(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = ic185ac819b4d14c3(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = ic185ac819b4d14c3(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}


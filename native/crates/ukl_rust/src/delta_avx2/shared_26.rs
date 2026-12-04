//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `one_level`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a65a8e4f9a0aa5a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z1; 8];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = R([vsubq_u32(t0[0], t1[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t4 + cat_w(t9, Z1);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 40);
	x7 = i996b45b1f757e0a0(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z1;
		let t17: R<1> = R([vcgtq_u32(x5[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		let mut t19: R<1> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24: R<1> = R([vsubq_u32(x5[0], t1[0])]);
			let t25 = splat(4u32);
			let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
			let t27: R<1> = R([vaddq_u32(t23[0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t21 + cat_w(t28, Z1);
			let t30 = lda_u32(t29, t18);
			let t31 = i7912ee2bba313bd8(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = R([vbslq_u32(t18[0], t31[0], t19[0])]);
		}
		t15 = R([vandq_u32(t15[0], t19[0])]);
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = R([vaddq_u32(x5[0], t15[0])]);
	}
	let mut t33 = live;
	loop {
		let t34: R<1>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i31094903b6b44f74(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			t34 = iafa774092d0910a3(l, lid0, t33, x1b, x1i);
		}
		let t39: R<1> = R([vcltq_u32(x6[0], t34[0])]);
		let t40: R<1> = R([vandq_u32(t33[0], t39[0])]);
		let mut t41: R<1> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x6[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, t40);
			let t52 = i7912ee2bba313bd8(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = R([vbslq_u32(t40[0], t52[0], t41[0])]);
		}
		t33 = R([vandq_u32(t33[0], t41[0])]);
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = R([vsubq_u32(x6[0], t33[0])]);
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55: R<1> = R([vcltq_u32(x8[0], x6[0])]);
		t54 = R([vandq_u32(t54[0], t55[0])]);
		if !any(&t54) { break; }
		let t56: R<1> = R([vcneq_u32(x8[0], t11[0])]);
		let t57 = ix_on(t54, t2);
		let t58 = ld_u64(x1b as *const u8, t57, 64);
		let t59 = ix_on(t54, t2);
		let t60 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t59, 64);
		let t61 = splat(4u32);
		let t62: R<1> = R([vmulq_u32(t61[0], x8[0])]);
		let t63: R<1> = R([vaddq_u32(t60[0], t62[0])]);
		let t64: R<1> = R([t63[0]]);
		let t65 = t58 + cat_w(t64, Z1);
		let t66 = lda_u32(t65, t54);
		let t67: R<1> = R([vceqq_u32(t66[0], t1[0])]);
		let t68: R<1> = R([vandq_u32(t56[0], t67[0])]);
		let t69: R<1> = R([vandq_u32(t54[0], t68[0])]);
		{
			let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t69[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t69[0])]);
		}
		let t71: R<1> = R([vandq_u32(t54[0], live[0])]);
		let t72: R<1> = R([vaddq_u32(x8[0], t1[0])]);
		let t73 = x8;
		x8 = t72;
		t54 = R([vandq_u32(t54[0], live[0])]);
	}
	if any(&live) {
		let t74 = ix_on(live, t12);
		let t75 = ld_u64(x0b as *const u8, t74, 40);
		let t76 = ix_on(live, t12);
		let t77 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t76, 40);
		let t78 = ix_on(live, t12);
		let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 40);
		let t80 = i932533ff3e22ccb9(l, lid0, live, t75, t77, t79, x4, x7, x3);
		x10 = iefd3aa7c79041492(l, lid0, live, t80.as_ptr() as *const u8, 0u32);
		let mut t81 = live;
		loop {
			let t82 = splat(4294967295u32);
			let t83: R<1> = R([vcneq_u32(x10[0], t82[0])]);
			t81 = R([vandq_u32(t81[0], t83[0])]);
			if !any(&t81) { break; }
			let t84 = ix_on(t81, t12);
			let t85 = ld_u64(x0b as *const u8, t84, 40);
			let t86 = ix_on(t81, t12);
			let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 40);
			x11 = ie66e47c31f67939d(l, lid0, t81, t85, t87, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t88 = t81;
			loop {
				let t89: R<1> = R([vcltq_u32(x13[0], x6[0])]);
				let t90: R<1> = R([vmvnq_u32(x12[0])]);
				let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
				t88 = R([vandq_u32(t88[0], t91[0])]);
				if !any(&t88) { break; }
				let t92 = ix_on(t88, t2);
				let t93 = ld_u64(x1b as *const u8, t92, 64);
				let t94 = ix_on(t88, t2);
				let t95 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t94, 64);
				let t96 = splat(4u32);
				let t97: R<1> = R([vmulq_u32(t96[0], x13[0])]);
				let t98: R<1> = R([vaddq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([t98[0]]);
				let t100 = t93 + cat_w(t99, Z1);
				let t101 = lda_u32(t100, t88);
				let t102: R<1> = R([vcneq_u32(t101[0], t1[0])]);
				let t103: R<1> = R([vandq_u32(t88[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t2);
					let t106 = ld_u64(x1b as *const u8, t105, 64);
					let t107 = ix_on(t103, t2);
					let t108 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t107, 64);
					let t109: R<1> = R([vmulq_u32(t96[0], x13[0])]);
					let t110: R<1> = R([vaddq_u32(t108[0], t109[0])]);
					let t111: R<1> = R([t110[0]]);
					let t112 = t106 + cat_w(t111, Z1);
					let t113 = lda_u32(t112, t103);
					let t114 = i218fe4c6db533ea3(l, lid0, t103, x0b, x0i, t113, x3);
					let t115 = eq64(t114, x11);
					t104 = R([vbslq_u32(t103[0], t115[0], t104[0])]);
				}
				x12 = R([vbslq_u32(t88[0], t104[0], x12[0])]);
				let t116: R<1> = R([vandq_u32(t88[0], live[0])]);
				let t117 = x13;
				x13 = R([vsubq_u32(x13[0], t116[0])]);
			}
			let t118: R<1> = R([vmvnq_u32(x12[0])]);
			let t119: R<1> = R([vandq_u32(t81[0], t118[0])]);
			{
				let t120 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t119[0], t120[0], res[0])]);
				live = R([vbicq_u32(live[0], t119[0])]);
			}
			let t121: R<1> = R([vandq_u32(t81[0], live[0])]);
			x10 = iefd3aa7c79041492(l, lid0, t121, t80.as_ptr() as *const u8, 0u32);
			t81 = R([vandq_u32(t81[0], live[0])]);
		}
		if any(&live) {
			let t122 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t122[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a821bfbf336214e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 200);
	i7027bd2a5f43b330(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 200);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 200);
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
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 200);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 200);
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
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 200);
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 200);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 200);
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
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 200);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 200);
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

/// `docs_of_docs_of_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a9e9f2b2c80da33(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_seed_seed_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9aa343a4bf4e737c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19] = [Z1; 4];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i50f14941f585e4f8(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z1;
		x16 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(500usize) as *const u32).read_unaligned();
			let t13 = splat(x20);
			let mut t14x = [0u32; 8];
			let mut t14y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(8 * r), t13[r]); }
			for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
			x17 = i18020c1d9e92c5db(l, lid0, live, x11, 500u32, t15);
			let t16 = splat(x20);
			let mut t17x = [0u32; 8];
			let mut t17y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t17x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t17y.as_mut_ptr().add(8 * r), t16[r]); }
			for j in 0..8 { t17x[j] = (t17x[j] as u32).checked_div(t17y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t17x.as_ptr().add(0))]);
		} else {
			if ((x14) == (1u32)) {
				x17 = i18020c1d9e92c5db(l, lid0, live, x11, 512u32, t0);
			} else {
				if ((x14) == (2u32)) {
					let t18 = i59cd80ad08d379e9(l, lid0, live, x11, x12);
					let t19 = iota(x10.wrapping_add(t18));
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 520u32, t19);
				} else {
					x21 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
					let t20 = splat(x21);
					let mut t21x = [0u32; 8];
					let mut t21y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t21y.as_mut_ptr().add(8 * r), t20[r]); }
					for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
					let t22: R<1> = R([vld1q_u32(t21x.as_ptr().add(0))]);
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 528u32, t22);
					let t23: R<1>;
					if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t25 = splat(x21);
						let mut t26x = [0u32; 8];
						let mut t26y = [0u32; 8];
						for r in 0..1 { vst1q_u32(t26x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t26y.as_mut_ptr().add(8 * r), t25[r]); }
						for j in 0..8 { t26x[j] = (t26x[j] as u32).checked_div(t26y[j] as u32).unwrap_or(0) as u32; }
						let t27: R<1> = R([vld1q_u32(t26x.as_ptr().add(0))]);
						let t28 = splat(4u32);
						let t29: R<1> = R([vmulq_u32(t28[0], t27[0])]);
						let t30 = splat(384u32);
						let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
						let t32 = ix_on(live, t31);
						t23 = ld_u32(t24 as *const u8, t32, 1);
					} else {
						let t33 = splat(x21);
						let mut t34x = [0u32; 8];
						let mut t34y = [0u32; 8];
						for r in 0..1 { vst1q_u32(t34x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t34y.as_mut_ptr().add(8 * r), t33[r]); }
						for j in 0..8 { t34x[j] = (t34x[j] as u32).checked_div(t34y[j] as u32).unwrap_or(0) as u32; }
						t23 = R([vld1q_u32(t34x.as_ptr().add(0))]);
					}
					x18 = t23;
					let t35 = splat(8u32);
					let t36: R<1> = R([vmulq_u32(t35[0], x18[0])]);
					let t37 = splat(1u32);
					let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
					let t39 = splat(4u32);
					let t40: R<1> = R([vmulq_u32(t39[0], t38[0])]);
					let t41 = splat(480u32);
					let t42: R<1> = R([vaddq_u32(t41[0], t40[0])]);
					let t43 = ix_on(live, t42);
					x19 = ld_u32(x12 as *const u8, t43, 1);
				}
			}
		}
		x22 = 0u32;
		loop {
			if !(x22 < x15) { break; }
			let t44 = splat(4u32.wrapping_mul(x22));
			let t45: R<1> = R([vaddq_u32(x16[0], t44[0])]);
			let t46 = words1(t45);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t46[j] as usize * 1));
			let t47 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t48: R<1> = R([vaddq_u32(x16[0], t12[0])]);
		let t49 = words1(t48);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t49[j] as usize * 1));
		let t50 = splat(4u32);
		let t51: R<1> = R([vaddq_u32(x16[0], t50[0])]);
		let t52 = words1(t51);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t52[j] as usize * 1));
		let t53 = splat(8u32);
		let t54: R<1> = R([vaddq_u32(x16[0], t53[0])]);
		let t55 = splat(1u32);
		let t56 = words1(t54);
		stj_u32(live, t55, |j| (x13 as *mut u8).add(t56[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t57 = splat(16u32);
			let t58: R<1> = R([vaddq_u32(x16[0], t57[0])]);
			let t59 = words1(t58);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t59[j] as usize * 1));
		}
	}
}

/// `enc_end_field`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9aadf7d144cc37b5(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = (x0 as u64).wrapping_mul(64u64).wrapping_add(63u64).checked_div(x1 as u64).unwrap_or(0).wrapping_add(1u64);
	let t0: u32;
	if ((x3) < (((x2) as u64))) {
		t0 = x3 as u32;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `ix_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ad87c1796635ff3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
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
			let t14 = iba3a8a242a32a3e5(l, lid0, t12, x0b, x0i, x6, t0);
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

/// `probe_below`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b0579a3244d8e7c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(184u64);
	sta_u32(t0, live, x1);
	let t1 = x0 + splat64(192u64);
	sta_u64(t1, live, x2);
}

/// `span_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b1c3f4b861184ea(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([x1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<1> = R([t1[0]]);
	let t8 = cat_w(t7, Z1) + t6;
	res = R([t8[0]]);
	return res;
}

/// `text_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b26401d099d4eb7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z1;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = ib57779e0cfac104c(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5: R<1> = R([vcneq_u32(t4[0], t2[0])]);
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vcneq_u32(x3[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(t5[0], t7[0])]);
		t3 = R([vandq_u32(t3[0], t8[0])]);
		if !any(&t3) { break; }
		let t9: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t3[0], t9[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `st_neg`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b718872bf565273(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t6 = splat(1u32);
	let t7: R<1> = R([vandq_u32(t5[0], t6[0])]);
	let t8 = Z1;
	res = R([vcneq_u32(t7[0], t8[0])]);
	return res;
}

/// `consolidate_open_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9bd4948000d8d850(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8a736af0189a1ff8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8a736af0189a1ff8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rec_b`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9be79de6207788fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c3098a79334c569(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut [R<1>; 16], x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2: R<1> = R([vandq_u32((*x3)[t0][0], t1[0])]);
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
		let t5 = Z1;
		let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
		let t7 = words1(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10: R<1> = R([vceqq_u32((*x3)[t8][0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(4u32);
		let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
		let t20 = words1(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = words1(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26: R<1> = R([vaddq_u32(x1[0], t25[0])]);
	let t27 = splat(x4);
	let t28 = words1(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30: R<1> = R([vaddq_u32(x1[0], t29[0])]);
	let t31 = splat(x4);
	i2fda202160dbcb07(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `wave_filter_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c30b9c51869e4de(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iddaebe3e2d5d900a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iddaebe3e2d5d900a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c48cbfc344f5def(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 304);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 304);
	let t5 = i8606449c724b172b(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t14 = i509417f24d424a76(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t22, 304);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 8], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 16], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = i8662c43f4e55a1aa(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 304);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i8606449c724b172b(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `drop_part`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c961fb505c8f61e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: i32) -> R<1> {
	let mut x6: [R<1>; 65] = [Z1; 65];
	let mut x7: [R<1>; 65] = [Z1; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x8 = Z1;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i7ba4dd9251d6829a(l, lid0, live, x0.wrapping_add((x9 as u64).wrapping_mul(80u64) as usize), x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = R([vbslq_u32(live[0], x10_0[0], x6[t4][0])]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = R([vbslq_u32(live[0], x10_4[0], x7[t5][0])]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let mut t9 = Z1;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13: R<1> = R([vcltq_u32(x6[t11][0], x7[t12][0])]);
			let t14: R<1> = R([vandq_u32(t7[0], t13[0])]);
			let mut t15: R<1> = t13;
			if any(&t14) {
				let t16: R<1> = R([vceqq_u32(x11[0], t10[0])]);
				let t17: R<1> = R([vbicq_u32(t14[0], t16[0])]);
				let mut t18: R<1> = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
					let t21: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
					let t22 = cat_w(t20, t21);
					let t23: [u32; 8] = words1(t17);
					let t24: [u32; 8] = core::array::from_fn(|j| if t23[j] != 0 { let e = words1(lo(t22))[j] / 4; assert!(e < 65); e } else { 0 });
					let t25 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t24[j] as usize * 8 + j)));
					let t26 = i47f214bdcd4d8fcd(l, lid0, t17, x0.wrapping_add((x12 as u64).wrapping_mul(80u64) as usize), x6[t19], x0, x11, t25);
					t18 = R([vbslq_u32(t17[0], t26[0], t18[0])]);
				}
				t15 = R([vbslq_u32(t14[0], t18[0], t15[0])]);
			}
			let t27: R<1> = R([vandq_u32(t7[0], t15[0])]);
			{
				let t28 = splat(x12);
				x11 = R([vbslq_u32(t27[0], t28[0], x11[0])]);
			}
			let t29 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t30: R<1> = R([vceqq_u32(x11[0], t10[0])]);
		let t31: R<1> = R([vandq_u32(t7[0], t30[0])]);
		{
			res = R([vbslq_u32(t31[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t31[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t7[0], live[0]), t9[0])]);
		if any(&t32) {
			let t33: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
			let t34: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
			let t35 = cat_w(t33, t34);
			let t36: [u32; 8] = words1(t32);
			let t37: [u32; 8] = core::array::from_fn(|j| if t36[j] != 0 { let e = words1(lo(t35))[j] / 4; assert!(e < 65); e } else { 0 });
			let t38 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t37[j] as usize * 8 + j)));
			let t39 = t38;
			let t40 = splat(1u32);
			let t41: R<1> = R([vaddq_u32(t38[0], t40[0])]);
			let t42: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
			let t43: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
			let t44 = cat_w(t42, t43);
			let t45: [u32; 8] = words1(t32);
			let t46: [u32; 8] = core::array::from_fn(|j| if t45[j] != 0 { let e = words1(lo(t44))[j] / 4; assert!(e < 65); e } else { 0 });
			let t47: [u32; 8] = words1(t32);
			let t48 = words1(t41);
			for j in 0..8 { if t47[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t46[j] as usize * 8 + h * 8 + j) = t48[h * 8 + j]; } } }
			x13 = t39;
			let t49 = ix_on(t32, x11);
			let t50 = ld_u8(x0.wrapping_add(64u64 as usize) as *const u8, t49, 80);
			let t51: R<1> = R([vtstq_u32(t50[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(t32[0], t51[0])]);
			let mut t53: R<1> = t51;
			if any(&t52) {
				let t54 = i382fbde85a53b908(l, lid0, t52, x0, x11, x13);
				let t55 = ne64(t54, x2);
				t53 = R([vbslq_u32(t52[0], t55[0], t53[0])]);
			}
			let t56: R<1> = R([vandq_u32(t32[0], t53[0])]);
			if any(&t56) {
				t9 = R([vorrq_u32(t9[0], t56[0])]);
			}
			let t57: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t9[0])]);
			if any(&t57) {
				let t58 = i1e6e2dc1079fe8ee(l, lid0, t57, x0, x11, x2, x13);
				let t59: R<1> = R([vandq_u32(t57[0], t58[0])]);
				if any(&t59) {
					t9 = R([vorrq_u32(t9[0], t59[0])]);
				}
				let t60: R<1> = R([vbicq_u32(vandq_u32(t57[0], live[0]), t9[0])]);
				if any(&t60) {
					if ((x3) != (((0u64) as u64 as usize as *const u8))) {
						x14 = 0u32;
						let mut t61 = t60;
						loop {
							let t62 = ix_on(t61, x11);
							let t63 = ld_u32(x0.wrapping_add(56u64 as usize) as *const u8, t62, 80);
							let t64 = splat(x14);
							let t65: R<1> = R([vcltq_u32(t64[0], t63[0])]);
							t61 = R([vandq_u32(t61[0], t65[0])]);
							if !any(&t61) { break; }
							let t66: R<1> = R([vaddq_u32(x4[0], x8[0])]);
							let t67 = splat(x14);
							let t68 = i53f67c9294f978b8(l, lid0, t61, x0, x11, x13, t67);
							let t69 = bits(&t61);
							if t69.count_ones() <= 2 {
								let t70 = core::mem::transmute::<R<1>, [u32; 8]>(t66);
								let t71 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
								let mut t72 = t69;
								while t72 != 0 {
									let j = t72.trailing_zeros() as usize;
									t72 &= t72 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t70[j], x14, ((t71[8 + j] as u64) << 32 | t71[j] as u64) as i64);
								}
							} else {
								let t73 = splat64(x3 as usize as u64);
								let t74 = splat(x14);
								ib268247b768f5e80(l, lid0, t61, t73, t66, t74, t68);
							}
							let t75: R<1> = R([vandq_u32(t61[0], live[0])]);
							let t76 = x14;
							x14 = x14.wrapping_add(1u32);
						}
						let t77: R<1> = R([vaddq_u32(x4[0], x8[0])]);
						let t78 = splat64(x3 as usize as u64);
						let t79 = splat(x5 as u32);
						i85354f40b8bb50f2(l, lid0, t60, t78, t77, t79);
					}
					let t80 = x8;
					x8 = R([vsubq_u32(x8[0], t60[0])]);
				}
			}
		}
		let t81: R<1> = R([vandq_u32(t7[0], live[0])]);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d446a8809749de3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i70b161821fa77060(l, lid0, live, x0, x1, x2);
	let t1 = i6cf290150e39ca08(l, lid0, live, x0, t0);
	res = i40203ab05b57a920(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `is_delta`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d717b69ec7f538a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u32).read_unaligned() == 810440018u32;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d7d5c5c7e3eed44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = iccf92246b536d40a(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `wave_gate_pick_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ddaa22e51d8ed7b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2f8c22e78badfcdb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2f8c22e78badfcdb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ow_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e6c931d04aff286(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i3ffa2bb7ab8ecc95(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i3ffa2bb7ab8ecc95(l, lid0, t0, x0b, x0i, x2, t7);
		let t9 = ne64(t5, t8);
		let t10: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `one_chunk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8c38cba9212e07(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `ch_measure`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ea06fd1035510bc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let [mut x3, mut x6, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19] = [Z1; 12];
	let [mut x4, mut x5, mut x13, mut x14] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
	let t0 = Z1;
	let t1 = words1(x3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t1[j] as usize * 1));
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4 = words1(t3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t4[j] as usize * 1));
	let t5 = splat(8u32);
	let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
	let t7 = words1(t6);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(12u32);
	let t9: R<1> = R([vaddq_u32(x3[0], t8[0])]);
	let t10 = words1(t9);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
	let t11 = iota(x2);
	let t12 = ibf5e303eb96b96e9(l, lid0, live, x0, t11);
	let t13 = splat(4294967295u32);
	let t14: R<1> = R([vceqq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
	{
		live = R([vbicq_u32(live[0], t15[0])]);
	}
	if any(&live) {
		let t16 = splat64(a0 as usize as u64);
		let t17 = splat(a1);
		x4 = ie66e47c31f67939d(l, lid0, live, t16, t17, t11, t0);
		let t18 = splat(1u32);
		x5 = ie66e47c31f67939d(l, lid0, live, t16, t17, t11, t18);
		x6 = ia659e4b87f2ec7e0(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		x10 = t0;
		x11 = t0;
		x12 = t0;
		let t19 = splat64(0i64 as u64);
		x13 = t19;
		x14 = t19;
		x15 = icca1fcad25473cfd(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21: R<1> = R([vcneq_u32(x15[0], t13[0])]);
			t20 = R([vandq_u32(t20[0], t21[0])]);
			if !any(&t20) { break; }
			let mut t22 = Z1;
			x13 = i28f2cc2fe7408237(l, lid0, t20, x0, x15);
			x14 = ia88efc4e3f2d8073(l, lid0, t20, x0, x15);
			x7 = 0i32 != 0;
			x16 = i1a5493a2aded57ce(l, lid0, t20, x0, x4, x5, x13, x14);
			let t23 = x8;
			x8 = R([vsubq_u32(x8[0], t20[0])]);
			let t24: R<1> = R([vaddq_u32(x9[0], x16[0])]);
			x9 = R([vbslq_u32(t20[0], t24[0], x9[0])]);
			let t25 = splat(16u32);
			let t26: R<1> = R([vcgtq_u32(x16[0], t25[0])]);
			let t27: R<1> = R([vceqq_u32(x11[0], t0[0])]);
			let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(t20[0], t28[0])]);
			{
				let t30 = splat(2u32);
				x11 = R([vbslq_u32(t29[0], t30[0], x11[0])]);
			}
			let t31 = splat(a2);
			let t32 = ie66e47c31f67939d(l, lid0, t20, t16, t31, x15, t2);
			let t33: R<2>;
			let t34 = bits(&t20);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 16];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t33 = core::mem::transmute::<[u32; 16], R<2>>(t35);
			} else {
				let t39 = i33c18fc931fb820f(l, lid0, t20, x1, 23u32);
				t33 = splat64(t39 as u64);
			}
			let t40 = eq64(t32, t33);
			let t41: R<1> = R([vandq_u32(t20[0], t40[0])]);
			if any(&t41) {
				t22 = R([vorrq_u32(t22[0], t41[0])]);
			}
			let t42: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t22[0])]);
			if any(&t42) {
				let t43 = x12;
				x12 = R([vsubq_u32(x12[0], t42[0])]);
				let t44 = splat(5u32);
				let t45 = ie66e47c31f67939d(l, lid0, t42, t16, t31, x15, t44);
				let t46: R<1>;
				let t47 = bits(&t42);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, t49[j]);
						t50[j] = t52;
					}
					t46 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t46 = i21085499b6ed55be(l, lid0, t42, x1, t45, x16);
				}
				x17 = t46;
				let t53: R<1> = R([vceqq_u32(x17[0], t13[0])]);
				let t54: R<1> = R([vandq_u32(t42[0], t53[0])]);
				{
					let t55 = x10;
					x10 = R([vsubq_u32(x10[0], t54[0])]);
				}
				let t56: R<1> = R([vbicq_u32(t42[0], t53[0])]);
				{
					let t57: R<1> = R([vmvnq_u32(x6[0])]);
					let t58 = splat(6u32);
					let t59: R<1> = R([vcneq_u32(x17[0], t58[0])]);
					let t60: R<1> = R([vandq_u32(t57[0], t59[0])]);
					let t61: R<1> = R([vceqq_u32(x11[0], t0[0])]);
					let t62: R<1> = R([vandq_u32(t60[0], t61[0])]);
					let t63: R<1> = R([vandq_u32(t56[0], t62[0])]);
					{
						let t64 = splat(3u32);
						x11 = R([vbslq_u32(t63[0], t64[0], x11[0])]);
					}
				}
			}
			let t65: R<1> = R([vandq_u32(t20[0], live[0])]);
			let t66 = icca1fcad25473cfd(l, lid0, t65, x0, x4, x5, x7, x13, x14);
			x15 = R([vbslq_u32(t65[0], t66[0], x15[0])]);
		}
		let t67 = splat64(((-1i32) as i64) as u64);
		let t68 = splat64(((-1i32) as i64) as u64);
		x18 = i1a5493a2aded57ce(l, lid0, live, x0, x4, x5, t67, t68);
		let t69 = splat(64u32);
		let t70: R<1> = R([vcgtq_u32(x8[0], t69[0])]);
		let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
		{
			x11 = R([vbslq_u32(t71[0], t18[0], x11[0])]);
		}
		let t72: R<1> = R([vbicq_u32(live[0], t70[0])]);
		{
			let t73 = splat(16u32);
			let t74: R<1> = R([vcgtq_u32(x18[0], t73[0])]);
			let t75: R<1> = R([vceqq_u32(x11[0], t0[0])]);
			let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(t72[0], t76[0])]);
			{
				let t78 = splat(2u32);
				x11 = R([vbslq_u32(t77[0], t78[0], x11[0])]);
			}
		}
		let t79: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let t80: R<1> = R([vandq_u32(live[0], t79[0])]);
		if any(&t80) {
			let t81: R<1> = R([vaddq_u32(x3[0], t8[0])]);
			let t82 = words1(t81);
			stj_u32(t80, x11, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
			live = R([vbicq_u32(live[0], t80[0])]);
		}
		if any(&live) {
			let mut t83 = Z1;
			let t84: R<1> = R([vandq_u32(live[0], x6[0])]);
			let t85: R<1> = R([vbicq_u32(live[0], x6[0])]);
			{
				t83 = R([vbslq_u32(t84[0], t0[0], t83[0])]);
			}
			{
				t83 = R([vbslq_u32(t85[0], t18[0], t83[0])]);
			}
			x19 = t83;
			let t86: R<1> = R([vaddq_u32(x8[0], x19[0])]);
			let t87: R<1> = R([vaddq_u32(t86[0], t18[0])]);
			let t88: R<1> = R([vmulq_u32(t5[0], t87[0])]);
			let t89: R<1> = R([vaddq_u32(t8[0], t88[0])]);
			let t90: R<1> = R([vaddq_u32(x9[0], x18[0])]);
			let t91: R<1> = R([vmulq_u32(t2[0], t90[0])]);
			let t92: R<1> = R([vaddq_u32(t89[0], t91[0])]);
			let t93 = words1(x3);
			stj_u32(live, t92, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
			let mut t94 = Z1;
			let t95: R<1> = R([vandq_u32(live[0], x6[0])]);
			let t96: R<1> = R([vbicq_u32(live[0], x6[0])]);
			{
				t94 = R([vbslq_u32(t95[0], t18[0], t94[0])]);
			}
			{
				let t97 = splat(2u32);
				let t98: R<1> = R([vaddq_u32(t97[0], x12[0])]);
				t94 = R([vbslq_u32(t96[0], t98[0], t94[0])]);
			}
			let t99: R<1> = R([vaddq_u32(x3[0], t2[0])]);
			let t100 = words1(t99);
			stj_u32(live, t94, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
			let t101: R<1> = R([vaddq_u32(x8[0], x19[0])]);
			let t102: R<1> = R([vshlq_u32(x10[0], vdupq_n_s32((16u32 & 31) as i32))]);
			let t103: R<1> = R([vorrq_u32(t101[0], t102[0])]);
			let t104: R<1> = R([vaddq_u32(x3[0], t5[0])]);
			let t105 = words1(t104);
			stj_u32(live, t103, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		}
	}
}

/// `wv_run_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eb1a01e9cab9cd0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<2>, x5: R<1>, mut x6: R<1>) -> R<1> {
	let [mut x7, mut x8, mut x11, mut x13, mut x14, mut x15] = [Z1; 6];
	let [mut x9, mut x10, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iadb7f030fcd238ef(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		res = R([vbslq_u32(t1[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t2 = Z1;
		x7 = t2;
		x8 = if88dc1b009b9fcc4(l, lid0, live, x0b, x0i, x1, x2, &mut x7);
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vceqq_u32(x8[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			res = R([vbslq_u32(t5[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			x9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 88);
			let t8 = addrs_w(x9, live);
			let t9 = ix_on(live, t6);
			let t10 = ld_u64(x0b as *const u8, t9, 88);
			let t11: R<2>;
			let t12 = bits(&live);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
				let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t15 = [0u32; 16];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t18 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
					let t19: u64 = t18 as usize as u64;
					t15[j] = t19 as u32;
					t15[8 + j] = (t19 >> 32) as u32;
				}
				t11 = core::mem::transmute::<[u32; 16], R<2>>(t15);
			} else {
				t11 = i102499986f683236(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x10 = t11;
			let t20 = addrs_w(x10, live);
			let t21: R<1>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8);
					t24[j] = t26;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				t21 = i6cd760f636978dbc(l, lid0, live, x10);
			}
			let t27 = splat(1u32);
			x11 = R([vsubq_u32(t21[0], t27[0])]);
			let t28 = ix_on(live, t6);
			let t29 = ld_u64(x0b as *const u8, t28, 88);
			let t30: R<2>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t29);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t30 = core::mem::transmute::<[u32; 16], R<2>>(t33);
			} else {
				t30 = i69fd804c4ed87f4a(l, lid0, live, t29);
			}
			x12 = t30;
			let t37 = addrs_w(x12, live);
			let t38: R<1> = R([x8[0]]);
			let t39 = x9 + cat_w(t38, Z1);
			x13 = lda_u32(t39, live);
			let mut t40 = live;
			loop {
				let t41: R<1> = R([vcneq_u32(x13[0], t2[0])]);
				t40 = R([vandq_u32(t40[0], t41[0])]);
				if !any(&t40) { break; }
				let mut t42 = Z1;
				x14 = R([vsubq_u32(x13[0], t27[0])]);
				x15 = i499977b79ee883d4(l, lid0, t40, x0b, x0i, x1, x10, x14);
				let t43: R<1> = R([vandq_u32(t40[0], x15[0])]);
				{
					i452c62fb3619d241(l, lid0, t43, x12, 1u32);
				}
				let t44: R<1>;
				let t45 = bits(&t40);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j]);
						t48[j] = t50 as u32;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					t44 = i1c16358baa90b734(l, lid0, t40, x10, x14);
				}
				let t51 = splat(0i32 as u32);
				let t52: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t44[0]), vreinterpretq_s32_u32(t51[0]))]);
				let t53: R<1> = R([vandq_u32(t40[0], t52[0])]);
				if any(&t53) {
					t42 = R([vorrq_u32(t42[0], t53[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t40[0], live[0]), t42[0])]);
				if any(&t54) {
					let t55: R<1>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let mut t57 = [0u32; 8];
						let mut t58 = t56;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t60 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), t59);
							t57[j] = if t60 { u32::MAX } else { 0 };
						}
						t55 = core::mem::transmute::<[u32; 8], R<1>>(t57);
					} else {
						t55 = i100cc1eab74b242c(l, lid0, t54, x0b.wrapping_add(40u64 as usize), x0i);
					}
					let t61: R<1> = R([vandq_u32(t54[0], t55[0])]);
					let mut t62: R<1> = t55;
					if any(&t61) {
						let t63: R<2>;
						let t64 = bits(&t61);
						if t64.count_ones() <= 2 {
							let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
							let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
							let mut t68 = [0u32; 16];
							let mut t69 = t64;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], t67[j]);
								let t71: u64 = t70 as u64;
								t68[j] = t71 as u32;
								t68[8 + j] = (t71 >> 32) as u32;
							}
							t63 = core::mem::transmute::<[u32; 16], R<2>>(t68);
						} else {
							t63 = ida10d64194e4ab8c(l, lid0, t61, x10, x14, x11);
						}
						let t72 = ix_on(t61, t6);
						let t73 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(40u64 as usize) as *const u8, t72, 88);
						let t74: R<1> = R([t73[0]]);
						let t75 = lt64s(cat_w(t74, Z1), t63);
						t62 = R([vbslq_u32(t61[0], t75[0], t62[0])]);
					}
					let t76: R<1> = R([vandq_u32(t54[0], t62[0])]);
					if any(&t76) {
						t42 = R([vorrq_u32(t42[0], t76[0])]);
					}
					let t77: R<1> = R([vbicq_u32(vandq_u32(t54[0], live[0]), t42[0])]);
					if any(&t77) {
						let t78 = i6c0961835667d811(l, lid0, t77, x0b, x0i, x1, x10, x14);
						let t79: R<1> = R([vmvnq_u32(t78[0])]);
						let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
						if any(&t80) {
							t42 = R([vorrq_u32(t42[0], t80[0])]);
						}
						let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t42[0])]);
						if any(&t81) {
							let t82 = splat(2147483648u32);
							let t83: R<1> = R([vorrq_u32(x14[0], t82[0])]);
							let t84: R<1>;
							let t85 = bits(&t81);
							if t85.count_ones() <= 2 {
								let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t87 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
								let t88 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
								let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
								let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t91 = [0u32; 8];
								let mut t92 = t85;
								while t92 != 0 {
									let j = t92.trailing_zeros() as usize;
									t92 &= t92 - 1;
									let t93 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t86[j], t87[j], 1i32, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], t90[j]);
									t91[j] = t93;
								}
								t84 = core::mem::transmute::<[u32; 8], R<1>>(t91);
							} else {
								let t94 = splat(1i32 as u32);
								t84 = i769826eddbef118a(l, lid0, t81, x0b, x0i, x1, t83, t94, x4, x5, x6);
							}
							x6 = R([vbslq_u32(t81[0], t84[0], x6[0])]);
							if x3 {
								res = R([vbslq_u32(t81[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t81[0])]);
							}
						}
					}
				}
				let t95: R<1> = R([vandq_u32(t40[0], live[0])]);
				if any(&t95) {
					let t96: R<1> = R([vsubq_u32(x13[0], t27[0])]);
					let t97 = splat(4u32);
					let t98: R<1> = R([vmulq_u32(t97[0], t96[0])]);
					let t99: R<1> = R([vaddq_u32(x7[0], t98[0])]);
					let t100: R<1> = R([t99[0]]);
					let t101 = x9 + cat_w(t100, Z1);
					let t102 = lda_u32(t101, t95);
					x13 = R([vbslq_u32(t95[0], t102[0], x13[0])]);
				}
				t40 = R([vandq_u32(t40[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `packed_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eed04bc3e56aedf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = ic9c37b461257cb30(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = iba4b1aab4d86ce52(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = ic9c37b461257cb30(l, lid0, live, x0, 0u32);
	x4 = iba4b1aab4d86ce52(l, lid0, live, t0, x1);
	x5 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `sk_sign`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ef947b75eb11bf3(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0: i32;
	if ((((x0) & (1u64))) == (0u64)) {
		t0 = 1i32;
	} else {
		t0 = -1i32;
	}
	res = t0;
	return res;
}

/// `row_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f4a00b5f101dfef(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	x5 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = ie6dfbb56dc12d7be(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i218fe4c6db533ea3(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ic_data`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f64ced9b7cb9384(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `fx_lo`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f7bdbe58f46332b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `text_ascii`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ff7f83863c5fd9d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i5a8e63d4f8652547(l, lid0, live, x1.wrapping_add(x3), x2);
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `sk_group_steps`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia01531419c4b9ef8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<1>, x5: u32, x6: u32, arg8: *const u8) -> R<1> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z1; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = Z1;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let mut t6: R<1>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z1;
				let t11 = words1(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x11 = t4;
		let t12: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vmvnq_u32(t12[0])]);
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = R([vbslq_u32(t12[0], t15[0], t13[0])]);
		}
		{
			t13 = R([vbslq_u32(t14[0], t0[0], t13[0])]);
		}
		let t16 = i3623d47dbc186c85(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18: R<1> = R([vcneq_u32(x12_0[0], t0[0])]);
		let mut t19 = Z1;
		let t20: R<1> = R([vmvnq_u32(t18[0])]);
		{
			let t21 = splat(1u32);
			let t22: R<1> = R([vsubq_u32(x12_0[0], t21[0])]);
			t19 = R([vbslq_u32(t18[0], t22[0], t19[0])]);
		}
		{
			t19 = R([vbslq_u32(t20[0], x8[0], t19[0])]);
		}
		x13 = t19;
		let t23: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vmvnq_u32(t23[0])]);
		if any(&t23) {
			let t26: R<1> = R([vsubq_u32(t1[0], x13[0])]);
			let t27: R<1>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				let t33 = cat_w(lo(t26), Z1);
				t27 = ibbee39a3eaa4acd2(l, lid0, t23, t33);
			}
			let t34: R<1>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = cat_w(lo(x11), Z1);
				t34 = ibbee39a3eaa4acd2(l, lid0, t23, t40);
			}
			let t41: R<1> = R([vaddq_u32(t27[0], t34[0])]);
			t24 = R([vbslq_u32(t23[0], t41[0], t24[0])]);
		}
		{
			t24 = R([vbslq_u32(t25[0], t0[0], t24[0])]);
		}
		let t42 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let t44: R<1> = R([vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[0])]);
		{
			let t45 = splat(x3);
			let t46: R<1> = R([vaddq_u32(t45[0], x4[0])]);
			let t47: R<1> = R([vaddq_u32(t46[0], x14_0[0])]);
			let t48: R<1> = R([vsubq_u32(t1[0], x13[0])]);
			let t49: R<1>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
				let mut t53 = [0u32; 8];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = core::mem::transmute::<[u32; 8], R<1>>(t53);
			} else {
				let t56 = cat_w(lo(t48), Z1);
				t49 = iea1ff49f07fdfdc2(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<1>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(t49);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				let t64 = cat_w(lo(x11), Z1);
				t57 = iea1ff49f07fdfdc2(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = R([vaddq_u32(x4[0], x14_4[0])]);
		let t65: R<1> = R([vcneq_u32(x12_4[0], t0[0])]);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = R([vsubq_u32(x12_4[0], t66[0])]);
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `enc_raw`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0335f3e23d43ac0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 32);
		let t8: R<1> = R([vaddq_u32(t7[0], x2[0])]);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t9, 32);
		let t11 = i7c8e829337d31e9c(l, lid0, t5, x0b, x0i, t8, t10);
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x1b as *const u8, t12, 32);
		let t14 = splat(1u32);
		let t15: R<1> = R([vceqq_u32(t13[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		if any(&t16) {
			let t17 = ix_on(t16, t0);
			let t18 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t17, 32);
			let t19: R<1>;
			let t20 = bits(&t16);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = idf0e54a19bd5efd7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t21[j], t22[j]);
					t23[j] = t25;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				t19 = i15d30632f339c270(l, lid0, t16, x0b, x0i, t18, x2);
			}
			let t26 = iota(x0i);
			let t27 = ix_on(t16, t26);
			let t28 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t27, 184);
			let t29 = ix_on(t16, t0);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 32);
			let t31: R<1>;
			let t32 = bits(&t16);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t28);
				let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
				let mut t35 = [0u32; 8];
				let mut t36 = t32;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j]);
					t35[j] = t37;
				}
				t31 = core::mem::transmute::<[u32; 8], R<1>>(t35);
			} else {
				t31 = i501176d0a0a78123(l, lid0, t16, t28, t30);
			}
			let t38 = i7c8e829337d31e9c(l, lid0, t16, x0b, x0i, t19, t31);
			res = R(core::array::from_fn(|r| vbslq_u32(t16[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		if any(&live) {
			let t39 = ix_on(live, t0);
			let t40 = ld_u32(x1b as *const u8, t39, 32);
			let t41 = splat(2u32);
			let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			if any(&t43) {
				let t44 = ix_on(t43, t0);
				let t45 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t44, 32);
				let t46: R<1>;
				let t47 = bits(&t43);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = idf0e54a19bd5efd7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t48[j], t49[j]);
						t50[j] = t52;
					}
					t46 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t46 = i15d30632f339c270(l, lid0, t43, x0b, x0i, t45, x2);
				}
				let t53 = cat_w(lo(t46), Z1);
				res = R(core::array::from_fn(|r| vbslq_u32(t43[0], t53[r], res[r])));
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t54 = ix_on(live, t0);
				let t55 = ld_u32(x1b as *const u8, t54, 32);
				let t56 = splat(3u32);
				let t57: R<1> = R([vceqq_u32(t55[0], t56[0])]);
				let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
				if any(&t58) {
					let t59 = iota(x0i);
					let t60 = ix_on(t58, t59);
					let t61 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t60, 184);
					let t62 = ix_on(t58, t59);
					let t63 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(56u64 as usize) as *const u8, t62, 184);
					let t64 = ix_on(t58, t0);
					let t65 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t64, 32);
					let t66 = ix_on(t58, t59);
					let t67 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t66, 184);
					let t68: R<1> = R([vmulq_u32(t65[0], t67[0])]);
					let t69: R<1> = R([vaddq_u32(t68[0], x2[0])]);
					let t70 = splat(8u32);
					let t71: R<1> = R([vmulq_u32(t70[0], t69[0])]);
					let t72: R<1> = R([vaddq_u32(t63[0], t71[0])]);
					let t73: R<1> = R([t72[0]]);
					let t74 = t61 + cat_w(t73, Z1);
					let t75 = lda_u64(t74, t58);
					res = R(core::array::from_fn(|r| vbslq_u32(t58[0], t75[r], res[r])));
					live = R([vbicq_u32(live[0], t58[0])]);
				}
				if any(&live) {
					let t76 = iota(x0i);
					let t77 = ix_on(live, t76);
					let t78 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t77, 184);
					let t79 = ix_on(live, t76);
					let t80 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(52u64 as usize) as *const u8, t79, 184);
					let t81 = ix_on(live, t0);
					let t82 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t81, 32);
					let t83 = ix_on(live, t76);
					let t84 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t83, 184);
					let t85: R<1> = R([vaddq_u32(t84[0], t14[0])]);
					let t86: R<1> = R([vmulq_u32(t82[0], t85[0])]);
					let t87: R<1> = R([vaddq_u32(t86[0], x2[0])]);
					let t88 = splat(4u32);
					let t89: R<1> = R([vmulq_u32(t88[0], t87[0])]);
					let t90: R<1> = R([vaddq_u32(t80[0], t89[0])]);
					let t91: R<1> = R([t90[0]]);
					let t92 = t78 + cat_w(t91, Z1);
					let t93 = lda_u32(t92, live);
					let t94 = cat_w(lo(t93), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t94[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `merge_sketch_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia07175662836e525(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}


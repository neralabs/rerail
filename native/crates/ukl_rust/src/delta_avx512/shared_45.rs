//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `member_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida9ad150f720ec3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let t5 = ix_on(live, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9 = i802454d4e888592b(l, lid0, live, t8);
		let t10: R<1> = R([vaddq_u32(t9[0], x2[0])]);
		let t11 = splat(1u32);
		let t12 = i2d573bf9f58babea(l, lid0, live, t6, t10, t11);
		res = R([t12[0]]);
		return res;
	}
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x1b as *const u8, t13, 80);
	let t15 = ia753b3d7000d7a5e(l, lid0, live, t14, x2);
	let t16: R<1> = R([vmvnq_u32(t15[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t16[0])]);
	let mut t18: R<1> = t16;
	if any(&t17) {
		let t19 = ix_on(t17, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 80);
		let t21: R<1>;
		let t22 = bits(&t17);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i25cb169f4e441ea2(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			t21 = ic058af8fee966a2d(l, lid0, t17, t20, x2);
		}
		let t28 = splat(0i32 as u32);
		let t29: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t21[0]), vreinterpretq_s32_u32(t28[0]))]);
		t18 = R([vbslq_u32(t17[0], t29[0], t18[0])]);
	}
	let t30: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t31 = splat(4294967295u32);
		res = R([vbslq_u32(t30[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], t30[0])]);
	}
	if any(&live) {
		let t32 = ix_on(live, t0);
		let t33 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t32, 80);
		let t34 = ix_on(live, t0);
		let t35 = ld_u64(x1b as *const u8, t34, 80);
		let t36 = ix_on(live, t0);
		let t37 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t36, 80);
		let t38 = i4edd2b09958ea7ad(l, lid0, live, x0, t33, t35, x2, t37);
		x4 = ic4212d2e419de5ad(l, lid0, live, t38.as_ptr() as *const u8, 0u32);
		let mut t39 = live;
		loop {
			let t40 = splat(4294967295u32);
			let t41: R<1> = R([vcneq_u32(x4[0], t40[0])]);
			t39 = R([vandq_u32(t39[0], t41[0])]);
			if !any(&t39) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t42 = t39;
			loop {
				let t43 = ix_on(t42, t0);
				let t44 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t43, 80);
				let t45 = splat(x6);
				let t46: R<1> = R([vcltq_u32(t45[0], t44[0])]);
				let t47: R<1> = R([vandq_u32(t46[0], x5[0])]);
				t42 = R([vandq_u32(t42[0], t47[0])]);
				if !any(&t42) { break; }
				let t48 = splat(x6);
				let t49 = ied96a5110da2f867(l, lid0, t42, (t38.as_ptr() as *const u8).wrapping_add(184u64 as usize), 0u32, x4, t48);
				let t50 = ix_on(t42, t0);
				let t51 = ld_u64(x1b as *const u8, t50, 80);
				let t52: R<2>;
				let t53 = bits(&t42);
				if t53.count_ones() <= 2 {
					let t54 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
					let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t56 = [0u32; 32];
					let mut t57 = t53;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t54[16 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], x6);
						let t59: u64 = t58 as u64;
						t56[j] = t59 as u32;
						t56[16 + j] = (t59 >> 32) as u32;
					}
					t52 = core::mem::transmute::<[u32; 32], R<2>>(t56);
				} else {
					let t60 = splat(x6);
					t52 = ida10d64194e4ab8c(l, lid0, t42, t51, x2, t60);
				}
				let t61 = eq64(t49, t52);
				x5 = R([vbslq_u32(t42[0], t61[0], x5[0])]);
				let t62: R<1> = R([vandq_u32(t42[0], live[0])]);
				let t63 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t64: R<1> = R([vandq_u32(t39[0], x5[0])]);
			{
				res = R([vbslq_u32(t64[0], x4[0], res[0])]);
				live = R([vbicq_u32(live[0], t64[0])]);
			}
			let t65: R<1> = R([vandq_u32(t39[0], live[0])]);
			x4 = ic4212d2e419de5ad(l, lid0, t65, t38.as_ptr() as *const u8, 0u32);
			t39 = R([vandq_u32(t39[0], live[0])]);
		}
		if any(&live) {
			let t66 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t66[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `blk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idab979f5ca3f61f0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 472);
	let t3 = i501d144acd223c19(l, lid0, live, t2, x1);
	let t4 = t3 + splat64(16u64);
	x2 = lda_u64(t4, live);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t5, 472);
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
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 472);
		let t17 = ix_on(t13, t0);
		let t18 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t17, 472);
		let t19 = t18 + splat64(1u64.wrapping_mul(4u64));
		let t20 = lda_u32(t19, t13);
		let t21: R<1> = R([t20[0]]);
		let t22 = t16 - cat_w(t21, Z1);
		t12 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t22[r], t12[r])));
	}
	if any(&t14) {
		let t23 = ix_on(t14, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t23, 472);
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
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t33, 472);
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
				let t44 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t43, 472);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t45, 472);
				let t47 = t46 + splat64(3u64.wrapping_mul(4u64));
				let t48 = lda_u32(t47, t41);
				let t49: R<1> = R([t48[0]]);
				let t50 = t44 - cat_w(t49, Z1);
				t40 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t50[r], t40[r])));
			}
			if any(&t42) {
				let t51 = ix_on(t42, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t51, 472);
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
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t60, 472);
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
						let t71 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t70, 472);
						let t72 = ix_on(t68, t0);
						let t73 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t72, 472);
						let t74 = t73 + splat64(5u64.wrapping_mul(4u64));
						let t75 = lda_u32(t74, t68);
						let t76: R<1> = R([t75[0]]);
						let t77 = t71 - cat_w(t76, Z1);
						t67 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t77[r], t67[r])));
					}
					if any(&t69) {
						let t78 = ix_on(t69, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t78, 472);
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
							let t88 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t87, 472);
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
								let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t97, 472);
								let t99 = ix_on(t95, t0);
								let t100 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t99, 472);
								let t101 = t100 + splat64(7u64.wrapping_mul(4u64));
								let t102 = lda_u32(t101, t95);
								let t103: R<1> = R([t102[0]]);
								let t104 = t98 - cat_w(t103, Z1);
								t94 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t104[r], t94[r])));
							}
							if any(&t96) {
								let t105 = ix_on(t96, t0);
								let t106 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t105, 472);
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
									let t115 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t114, 472);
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
										let t125 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t124, 472);
										let t126 = ix_on(t122, t0);
										let t127 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t126, 472);
										let t128 = t127 + splat64(9u64.wrapping_mul(4u64));
										let t129 = lda_u32(t128, t122);
										let t130: R<1> = R([t129[0]]);
										let t131 = t125 - cat_w(t130, Z1);
										t121 = R(core::array::from_fn(|r| vbslq_u32(t122[0], t131[r], t121[r])));
									}
									if any(&t123) {
										let t132 = ix_on(t123, t0);
										let t133 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t132, 472);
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
											let t142 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t141, 472);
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
												let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t151, 472);
												let t153 = ix_on(t149, t0);
												let t154 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t153, 472);
												let t155 = t154 + splat64(11u64.wrapping_mul(4u64));
												let t156 = lda_u32(t155, t149);
												let t157: R<1> = R([t156[0]]);
												let t158 = t152 - cat_w(t157, Z1);
												t148 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t158[r], t148[r])));
											}
											if any(&t150) {
												let t159 = ix_on(t150, t0);
												let t160 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t159, 472);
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
													let t169 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t168, 472);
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
														let t179 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t178, 472);
														let t180 = ix_on(t176, t0);
														let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t180, 472);
														let t182 = t181 + splat64(13u64.wrapping_mul(4u64));
														let t183 = lda_u32(t182, t176);
														let t184: R<1> = R([t183[0]]);
														let t185 = t179 - cat_w(t184, Z1);
														t175 = R(core::array::from_fn(|r| vbslq_u32(t176[0], t185[r], t175[r])));
													}
													if any(&t177) {
														let t186 = ix_on(t177, t0);
														let t187 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t186, 472);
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
															let t196 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t195, 472);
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
																let t206 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t205, 472);
																let t207 = ix_on(t203, t0);
																let t208 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t207, 472);
																let t209 = t208 + splat64(15u64.wrapping_mul(4u64));
																let t210 = lda_u32(t209, t203);
																let t211: R<1> = R([t210[0]]);
																let t212 = t206 - cat_w(t211, Z1);
																t202 = R(core::array::from_fn(|r| vbslq_u32(t203[0], t212[r], t202[r])));
															}
															if any(&t204) {
																let t213 = ix_on(t204, t0);
																let t214 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t213, 472);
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
																	let t223 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t222, 472);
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
																		let t233 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t232, 472);
																		let t234 = ix_on(t230, t0);
																		let t235 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t234, 472);
																		let t236 = t235 + splat64(17u64.wrapping_mul(4u64));
																		let t237 = lda_u32(t236, t230);
																		let t238: R<1> = R([t237[0]]);
																		let t239 = t233 - cat_w(t238, Z1);
																		t229 = R(core::array::from_fn(|r| vbslq_u32(t230[0], t239[r], t229[r])));
																	}
																	if any(&t231) {
																		let t240 = ix_on(t231, t0);
																		let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t240, 472);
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
																			let t250 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t249, 472);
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
																				let t260 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t259, 472);
																				let t261 = ix_on(t257, t0);
																				let t262 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t261, 472);
																				let t263 = t262 + splat64(19u64.wrapping_mul(4u64));
																				let t264 = lda_u32(t263, t257);
																				let t265: R<1> = R([t264[0]]);
																				let t266 = t260 - cat_w(t265, Z1);
																				t256 = R(core::array::from_fn(|r| vbslq_u32(t257[0], t266[r], t256[r])));
																			}
																			if any(&t258) {
																				let t267 = ix_on(t258, t0);
																				let t268 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t267, 472);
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
																					let t277 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t276, 472);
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
																						let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t286, 472);
																						let t288 = ix_on(t284, t0);
																						let t289 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t288, 472);
																						let t290 = t289 + splat64(21u64.wrapping_mul(4u64));
																						let t291 = lda_u32(t290, t284);
																						let t292: R<1> = R([t291[0]]);
																						let t293 = t287 - cat_w(t292, Z1);
																						t283 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t293[r], t283[r])));
																					}
																					if any(&t285) {
																						let t294 = ix_on(t285, t0);
																						let t295 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t294, 472);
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
																							let t304 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t303, 472);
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
																								let t314 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t313, 472);
																								let t315 = ix_on(t311, t0);
																								let t316 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t315, 472);
																								let t317 = t316 + splat64(23u64.wrapping_mul(4u64));
																								let t318 = lda_u32(t317, t311);
																								let t319: R<1> = R([t318[0]]);
																								let t320 = t314 - cat_w(t319, Z1);
																								t310 = R(core::array::from_fn(|r| vbslq_u32(t311[0], t320[r], t310[r])));
																							}
																							if any(&t312) {
																								let t321 = ix_on(t312, t0);
																								let t322 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t321, 472);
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
																									let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t330, 472);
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
																										let t341 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t340, 472);
																										let t342 = ix_on(t338, t0);
																										let t343 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t342, 472);
																										let t344 = t343 + splat64(25u64.wrapping_mul(4u64));
																										let t345 = lda_u32(t344, t338);
																										let t346: R<1> = R([t345[0]]);
																										let t347 = t341 - cat_w(t346, Z1);
																										t337 = R(core::array::from_fn(|r| vbslq_u32(t338[0], t347[r], t337[r])));
																									}
																									if any(&t339) {
																										let t348 = ix_on(t339, t0);
																										let t349 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t348, 472);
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
																											let t358 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t357, 472);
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
																												let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t367, 472);
																												let t369 = ix_on(t365, t0);
																												let t370 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t369, 472);
																												let t371 = t370 + splat64(27u64.wrapping_mul(4u64));
																												let t372 = lda_u32(t371, t365);
																												let t373: R<1> = R([t372[0]]);
																												let t374 = t368 - cat_w(t373, Z1);
																												t364 = R(core::array::from_fn(|r| vbslq_u32(t365[0], t374[r], t364[r])));
																											}
																											if any(&t366) {
																												let t375 = ix_on(t366, t0);
																												let t376 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t375, 472);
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
																													let t385 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t384, 472);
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
																														let t395 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t394, 472);
																														let t396 = ix_on(t392, t0);
																														let t397 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t396, 472);
																														let t398 = t397 + splat64(29u64.wrapping_mul(4u64));
																														let t399 = lda_u32(t398, t392);
																														let t400: R<1> = R([t399[0]]);
																														let t401 = t395 - cat_w(t400, Z1);
																														t391 = R(core::array::from_fn(|r| vbslq_u32(t392[0], t401[r], t391[r])));
																													}
																													if any(&t393) {
																														let t402 = ix_on(t393, t0);
																														let t403 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t402, 472);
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
																															let t412 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t411, 472);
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
																																let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t421, 472);
																																let t423 = ix_on(t419, t0);
																																let t424 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t423, 472);
																																let t425 = t424 + splat64(31u64.wrapping_mul(4u64));
																																let t426 = lda_u32(t425, t419);
																																let t427: R<1> = R([t426[0]]);
																																let t428 = t422 - cat_w(t427, Z1);
																																t418 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t428[r], t418[r])));
																															}
																															if any(&t420) {
																																let t429 = ix_on(t420, t0);
																																let t430 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t429, 472);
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
																																	let t439 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t438, 472);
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
																																		let t449 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t448, 472);
																																		let t450 = ix_on(t446, t0);
																																		let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t450, 472);
																																		let t452 = t451 + splat64(33u64.wrapping_mul(4u64));
																																		let t453 = lda_u32(t452, t446);
																																		let t454: R<1> = R([t453[0]]);
																																		let t455 = t449 - cat_w(t454, Z1);
																																		t445 = R(core::array::from_fn(|r| vbslq_u32(t446[0], t455[r], t445[r])));
																																	}
																																	if any(&t447) {
																																		let t456 = ix_on(t447, t0);
																																		let t457 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t456, 472);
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
																																			let t466 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t465, 472);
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
																																				let t476 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t475, 472);
																																				let t477 = ix_on(t473, t0);
																																				let t478 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t477, 472);
																																				let t479 = t478 + splat64(35u64.wrapping_mul(4u64));
																																				let t480 = lda_u32(t479, t473);
																																				let t481: R<1> = R([t480[0]]);
																																				let t482 = t476 - cat_w(t481, Z1);
																																				t472 = R(core::array::from_fn(|r| vbslq_u32(t473[0], t482[r], t472[r])));
																																			}
																																			if any(&t474) {
																																				let t483 = ix_on(t474, t0);
																																				let t484 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t483, 472);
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
																																					let t493 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t492, 472);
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
																																						let t503 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t502, 472);
																																						let t504 = ix_on(t500, t0);
																																						let t505 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t504, 472);
																																						let t506 = t505 + splat64(37u64.wrapping_mul(4u64));
																																						let t507 = lda_u32(t506, t500);
																																						let t508: R<1> = R([t507[0]]);
																																						let t509 = t503 - cat_w(t508, Z1);
																																						t499 = R(core::array::from_fn(|r| vbslq_u32(t500[0], t509[r], t499[r])));
																																					}
																																					if any(&t501) {
																																						let t510 = ix_on(t501, t0);
																																						let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t510, 472);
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
																																							let t520 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t519, 472);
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
																																								let t530 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t529, 472);
																																								let t531 = ix_on(t527, t0);
																																								let t532 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t531, 472);
																																								let t533 = t532 + splat64(39u64.wrapping_mul(4u64));
																																								let t534 = lda_u32(t533, t527);
																																								let t535: R<1> = R([t534[0]]);
																																								let t536 = t530 - cat_w(t535, Z1);
																																								t526 = R(core::array::from_fn(|r| vbslq_u32(t527[0], t536[r], t526[r])));
																																							}
																																							if any(&t528) {
																																								let t537 = ix_on(t528, t0);
																																								let t538 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t537, 472);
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

/// `consolidate_seal_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac8fccdbf569c77(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i930a9e575e9a5761(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i930a9e575e9a5761(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `shape_ix_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf11e0ce7804221(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(x1[0], t0[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	let t7 = x0 + cat_w(t6, Z1);
	res = lda_u32(t7, live);
	return res;
}

/// `consolidate_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idafa677c2bd07d5b(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i9037adf2596229ed(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i9037adf2596229ed(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `runs_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb16c44b2d552bb4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(336usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = x1;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `wv_px_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb18e8f67e48f0a9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 16];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x0, 520u32, x6);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 16], R<1>>(t4);
		} else {
			let t7 = if0fc942ef121545b(l, lid0, t0, x0, 520u32, x6);
			t2 = splat(t7);
		}
		let t8: R<1>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t2);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i8b008846a4031683(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(t8[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20: R<1> = R([vcltq_u32(t19[0], x7[0])]);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			t18 = R([vandq_u32(t18[0], t23[0])]);
			if !any(&t18) { break; }
			let t24: R<1>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 16];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i096ef74dacac9ace(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t26);
			} else {
				t24 = i096ef74dacac9ace(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29: R<1> = R([vceqq_u32(t24[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t18[0], t29[0])]);
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t33 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t34: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t35 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t36 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rl_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb3f071de5c96366(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i7c5854f00846a4b7(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x6[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = i1c165f4b51a4f777(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = i1c165f4b51a4f777(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t5[r], x7[t6][r])));
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t8 = i5fc9e3d704c246fd(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = i8ed2b64c32e43719(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x9[0]);
				let mut t22 = [0u32; 32];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t21[j]);
					let t25: u64 = t24 as usize as u64;
					t22[j] = t25 as u32;
					t22[16 + j] = (t25 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 32], R<2>>(t22);
			} else {
				t19 = iede743ebd9b24640(l, lid0, live, x0, x9[0]);
			}
			let t26 = splat(324u32);
			let t27: R<1> = R([vaddq_u32(x9[1][0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t19 + cat_w(t28, Z1);
			let t30 = lda_u32(t29, live);
			let t31 = cat_w(lo(t30), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `semi_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb8f9d23191a7549(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg2: *const u8, x2: bool, x3: R<1>, x4: &mut R<1>) -> R<1> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z1; 4];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iba981afb3b278e7a(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i4ecaf2ebb6448d25(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat(x5_0);
	x8 = idcf550366de98f15(l, lid0, live, x0, t2, x3);
	let t3 = splat(x5_4);
	x9 = idcf550366de98f15(l, lid0, live, x0, t3, x3);
	let t4: R<1> = R([vmvnq_u32(x9[0])]);
	let t5: R<1> = R([vandq_u32(x8[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t6[0], t7[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
		let mut t8 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t9 = splat(x5_0);
			let t10 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t11 = iaf3a50785aea83a3(l, lid0, t6, x0, t9, x3, t10);
			let t12 = i7f300b2a5bf9ee92(l, lid0, t6, x0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t11);
			let t13: R<1> = R([vshrq_n_u32::<31>(t12[0])]);
			let t14 = splat((x7 as i32) as u32);
			t8 = R([vcneq_u32(t13[0], t14[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t6[0], t8[0])]);
		let t17: R<1> = R([vbicq_u32(t6[0], t8[0])]);
		{
			let t18 = splat((-1i32) as u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		res = R([vbslq_u32(t6[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t20: R<1> = R([vmvnq_u32(x8[0])]);
		let t21: R<1> = R([vandq_u32(x9[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t22[0], t23[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t24 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t25 = splat(x5_4);
				let t26 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t27 = iaf3a50785aea83a3(l, lid0, t22, x0, t25, x3, t26);
				let t28 = i7f300b2a5bf9ee92(l, lid0, t22, x0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t27);
				let t29: R<1> = R([vshrq_n_u32::<31>(t28[0])]);
				let t30 = splat((x7 as i32) as u32);
				t24 = R([vcneq_u32(t29[0], t30[0])]);
			}
			let mut t31 = Z1;
			let t32: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t33: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				let t34 = splat(1i32 as u32);
				t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
			}
			{
				let t35 = splat(0i32 as u32);
				t31 = R([vbslq_u32(t33[0], t35[0], t31[0])]);
			}
			res = R([vbslq_u32(t22[0], t31[0], res[0])]);
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		if any(&live) {
			let t36: R<1> = R([vmvnq_u32(x8[0])]);
			let t37 = splat(if !x2 { u32::MAX } else { 0 });
			let t38: R<1> = R([vorrq_u32(t36[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
			{
				let t40 = splat(0i32 as u32);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			if any(&live) {
				let t41 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t41[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				let t42 = splat(x5_4);
				let t43 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = iaf3a50785aea83a3(l, lid0, live, x0, t42, x3, t43);
				x11 = i7f300b2a5bf9ee92(l, lid0, live, x0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = i7f300b2a5bf9ee92(l, lid0, live, x0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t44: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
				let t45: R<1> = R([vshrq_n_u32::<31>(x11[0])]);
				let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
				{
					let t48 = splat(0i32 as u32);
					res = R([vbslq_u32(t47[0], t48[0], res[0])]);
					live = R([vbicq_u32(live[0], t47[0])]);
				}
				if any(&live) {
					let t49: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
					let t50 = splat((x7 as i32) as u32);
					let t51: R<1> = R([vcneq_u32(t49[0], t50[0])]);
					let mut t52 = Z1;
					let t53: R<1> = R([vandq_u32(live[0], t51[0])]);
					let t54: R<1> = R([vbicq_u32(live[0], t51[0])]);
					{
						let t55 = splat(1i32 as u32);
						t52 = R([vbslq_u32(t53[0], t55[0], t52[0])]);
					}
					{
						let t56 = splat((-1i32) as u32);
						t52 = R([vbslq_u32(t54[0], t56[0], t52[0])]);
					}
					res = R([vbslq_u32(live[0], t52[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `merge_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idba80a4c43bf997a(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i89be07aa996786ff(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i89be07aa996786ff(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_f17_size`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbb4e1132ea209a5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = ifea8b917153f4d5e(l, lid0, live, x0, x1, x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	let t1: R<1> = R([t0[0]]);
	let t2: R<1> = R([x4[0]]);
	let t3 = i77d424e27ae27718(l, lid0, live, x0, x1, x2, t1, t2, 0u32, 1u32, x3);
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(1u32))));
	return res;
}

/// `span_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbd574e8f70b9cd0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x1 & (!x2.wrapping_sub(1u32))) as i64).wrapping_add(((x0.wrapping_add((x1 as u64) as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64)) as u32;
	return res;
}

/// `col_val`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc02e0ed499a2234(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `rr_sym_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc180c11ec9ead05(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8fda428490c5036f(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `delta_set_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc2664276807d1d5(l: &Launch, lid0: u32, x0: *const u8, ph: &PhaseP, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if ((ph.group) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(16u32).wrapping_sub(1u32).checked_div(16u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul(ph.k)) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul(ph.k)).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul(ph.k)).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc958b54fb389b62(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i87cf572f39f39ab4(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_52;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idceef26f5630f34b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 472);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t5, 472);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i97a11bd172af529e(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t20, 472);
			let t22 = i0068c9d4c6357383(l, lid0, t18, x0b, x0i, t21, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t22[r], t17[r])));
		}
		if any(&t19) {
			let t23 = i6f65989250b28feb(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t23[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcf550366de98f15(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i884d3bc3a82c4977(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i4cd8e68a7e862582(l, lid0, t2, x0, x3);
		let t5 = ib27712cf845d0c31(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `k0_pass_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0b919cee709383(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x33 = [[0u8; 200]; 16];
	let mut x37 = [[0u8; 136]; 16];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: *const u8 = core::ptr::null();
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x34, mut x35, mut x36, mut x38] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = splat(4294967295u32);
		x35 = t12;
		let t13 = t0.as_ptr();
		let t14 = x33.as_mut_ptr() as *const u8;
		x36 = ic434a43c36757c35(l, lid0, live, t13, arg1, arg2, t1, t14, 0u32, &mut x34);
		let t15 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t15[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t16 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t16[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t17 = Z1;
		let t18 = iota(0u32);
		let t19 = words1(t18);
		stj_u32(live, t17, |j| ((x37.as_mut_ptr() as *const u8) as *mut u8).add(t19[j] as usize * 136));
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t20[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t21 = words1(t18);
		stj_u32(live, t17, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t21[j] as usize * 136));
		let t22 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t22[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t23 = splat64(0u64);
		let t24 = words1(t18);
		stj_u64(live, t23, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t24[j] as usize * 136));
		let t25 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t26 = words1(t18);
		stj_u8(live, t25, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t26[j] as usize * 136));
		let t27 = splat(0i32 as u32);
		let t28 = words1(t18);
		stj_u32(live, t27, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t28[j] as usize * 136));
		let t29 = x33.as_mut_ptr() as *const u8;
		let t30 = x37.as_mut_ptr() as *const u8;
		x38 = if0144a7d95332c99(l, lid0, live, t29, 0u32, t30, 0u32, x36, &mut x35);
		x39 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x40 = id0760d95519e7ff2(l, lid0, live, t0.as_ptr(), arg2);
		x41 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x42 = iedeb8262966b3b5c(l, lid0, live, x40);
		x43 = 0u32;
		loop {
			if !(x43 < 8u32) { break; }
			let t31 = ix_on(live, t18);
			let t32 = ld_u32((x37.as_mut_ptr() as *const u8).wrapping_add((x43 as u64).wrapping_mul(4u64) as usize) as *const u8, t31, 136);
			let t33 = ifaeaa7447b81b56f(l, lid0, live, x42);
			let t34: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x43).wrapping_mul(4u32).wrapping_add(t33)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t35 = words1(t34);
			stj_u32(live, t32, |j| (x39 as *mut u8).add(t35[j] as usize * 1));
			let t36 = x43;
			x43 = x43.wrapping_add(1u32);
		}
		let t37: R<1> = R([vcneq_u32(x38[0], t12[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			let t39: R<1>;
			let t40 = bits(&t38);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 16];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x42);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				let t44 = ifaeaa7447b81b56f(l, lid0, t38, x42);
				t39 = splat(t44);
			}
			let t45: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t46: R<1> = R([vaddq_u32(t39[0], t45[0])]);
			let t47 = words1(t46);
			stj_u32(t38, t12, |j| (x39 as *mut u8).add(t47[j] as usize * 1));
		}
	}
}

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd2ff61227ebf8d9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd78f41517331159(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(336u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = words1(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `keys_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd89a2e4db34e5d8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 216] {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 216];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 216] = [0u8; 216];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = if564251c6af5ebfb(l, lid0, live, x0);
	x3 = (a0.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0i32 != 0;
	x5 = 0u32;
	't0: loop {
		if !(x5 < x3) { break; }
		't1: {
			let t2 = i369924d78e255c9f(l, lid0, live, a0, x5);
			if ((t2) != (8u32)) {
				break 't1;
			}
			let t3: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			x6 = i3b4fe6801cb6dab9(l, lid0, live, a0, x5, t3);
			x7 = x6 == x2;
			x8 = 0u32;
			loop {
				let mut t4: bool = x8 < x6;
				if t4 {
					t4 = x7;
				}
				if !t4 { break; }
				x7 = ((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x8;
				let t5 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let mut t6: bool = x4;
			if !t6 {
				t6 = x7;
			}
			x4 = t6;
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
			let t7 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t7 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
		}
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let mut t9: bool = x2 <= 8u32;
	if t9 {
		t9 = !x4;
	}
	if t9 {
		x9 = 0u32;
		loop {
			if !(x9 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x9);
			let t10 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
		let t11 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(4usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned());
	x10 = 0u32;
	't12: loop {
		if !(x10 < x3) { break; }
		't13: {
			x11 = i369924d78e255c9f(l, lid0, live, a0, x10);
			if ((((x11) & (1u32))) == (0u32)) {
				break 't13;
			}
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x11);
			let t14: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			let t15 = i3b4fe6801cb6dab9(l, lid0, live, a0, x10, t14);
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		}
		let t17 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(0u32);
	x12 = 0u32;
	loop {
		if !(x12 < x3) { break; }
		let mut t18: bool = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
		if t18 {
			let t19 = i369924d78e255c9f(l, lid0, live, a0, x12);
			t18 = t19 == 32u32;
		}
		let t20: u32;
		if t18 {
			t20 = 1u32;
		} else {
			t20 = 0u32;
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t20));
		let t21 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t22: u32;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (3u32)) {
		t22 = x2;
	} else {
		t22 = 0u32;
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t22));
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 216]).read_unaligned();
	return res;
}

/// `house_probe_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda8236103276653(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ib33e1f40b8e354ff(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ib33e1f40b8e354ff(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idddae1fd1fc42fb7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i084a5cb81d17f628(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i4c386a6251734ddd(l, lid0, live, x0b, x0i, t0);
	res = i6f65989250b28feb(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide152e2646c320f4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(32u64);
	let t5 = x0 + splat64(8u64);
	let t6 = lda_u64(t5, live);
	let t7 = ib9a1653ccc8106f5(l, lid0, live, t3, t4, t6, x1);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10 = splat(336u32);
	let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
	let t12: R<1> = R([t11[0]]);
	let t13 = t1 + cat_w(t12, Z1);
	res = lda_u32(t13, live);
	return res;
}

/// `enc_sample_wraps`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide7045beae85fe5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(240usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		x5 = x4.checked_div(128u32).unwrap_or(0);
		let mut t0 = live;
		loop {
			let t1: R<1>;
			let t2 = bits(&t0);
			if t2.count_ones() <= 2 {
				let mut t3 = [0u32; 16];
				let mut t4 = t2;
				while t4 != 0 {
					let j = t4.trailing_zeros() as usize;
					t4 &= t4 - 1;
					let t5 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), x4.wrapping_add(256u32), x2);
					t3[j] = t5;
				}
				t1 = core::mem::transmute::<[u32; 16], R<1>>(t3);
			} else {
				let t6 = if2bb1c37882e3a77(l, lid0, t0, x4.wrapping_add(256u32), x2);
				t1 = splat(t6);
			}
			let t7 = splat(x5.wrapping_mul(128u32));
			let t8: R<1> = R([vcltq_u32(t7[0], t1[0])]);
			t0 = R([vandq_u32(t0[0], t8[0])]);
			if !any(&t0) { break; }
			let t9: R<1> = R([vbicq_u32(t0[0], x3[0])]);
			let mut t10: R<1> = x3;
			if any(&t9) {
				let t11: R<1>;
				let t12 = bits(&t9);
				if t12.count_ones() <= 2 {
					let mut t13 = [0u32; 16];
					let mut t14 = t12;
					while t14 != 0 {
						let j = t14.trailing_zeros() as usize;
						t14 &= t14 - 1;
						let t15 = i4d3fc0f9a8c091bd(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x1, x5, 0u32);
						t13[j] = t15;
					}
					t11 = core::mem::transmute::<[u32; 16], R<1>>(t13);
				} else {
					let t16 = i4d3fc0f9a8c091bd(l, lid0, t9, x0.wrapping_add(240usize), x1, x5, 0u32);
					t11 = splat(t16);
				}
				let t17 = splat(56u32);
				let t18: R<1> = R([vaddq_u32(t11[0], t17[0])]);
				let t19 = ix_on(t9, t18);
				let t20 = ld_u32(a0 as *const u8, t19, 1);
				let t21: R<1> = R([vshlq_u32(t20[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
				let t22 = Z1;
				let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
				t10 = R([vbslq_u32(t9[0], t23[0], t10[0])]);
			}
			x3 = R([vbslq_u32(t0[0], t10[0], x3[0])]);
			let t24: R<1> = R([vandq_u32(t0[0], live[0])]);
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		x4 = x4.wrapping_add(2048u32);
	}
	res = x3;
	return res;
}

/// `layer_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide8bab033fdc3f4c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 80);
	x2 = i802454d4e888592b(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 80);
	x3 = i16e9f68971014f6e(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t5 = R([vandq_u32(t5[0], t6[0])]);
		if !any(&t5) { break; }
		let t7: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t7[0], vdupq_n_s32(-1))]);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 80);
		let t10: R<2>;
		let t11 = bits(&t5);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], 0u32);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			let t18 = Z1;
			t10 = i2d573bf9f58babea(l, lid0, t5, t9, x5, t18);
		}
		let t19 = lt64s(t10, x1);
		let t20: R<1> = R([vandq_u32(t5[0], t19[0])]);
		{
			let t21 = splat(1u32);
			let t22: R<1> = R([vaddq_u32(x5[0], t21[0])]);
			x2 = R([vbslq_u32(t20[0], t22[0], x2[0])]);
		}
		let t23: R<1> = R([vbicq_u32(t5[0], t19[0])]);
		{
			x3 = R([vbslq_u32(t23[0], x5[0], x3[0])]);
		}
	}
	let t24: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	let mut t26: R<1> = t24;
	if any(&t25) {
		let t27 = ix_on(t25, t0);
		let t28 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t27, 80);
		let t29: R<2>;
		let t30 = bits(&t25);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 32]>(t28);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t33 = [0u32; 32];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 0u32);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[16 + j] = (t36 >> 32) as u32;
			}
			t29 = core::mem::transmute::<[u32; 32], R<2>>(t33);
		} else {
			let t37 = Z1;
			t29 = i2d573bf9f58babea(l, lid0, t25, t28, x2, t37);
		}
		let t38 = eq64(t29, x1);
		t26 = R([vbslq_u32(t25[0], t38[0], t26[0])]);
	}
	let mut t39 = Z1;
	let t40: R<1> = R([vandq_u32(live[0], t26[0])]);
	let t41: R<1> = R([vbicq_u32(live[0], t26[0])]);
	{
		t39 = R([vbslq_u32(t40[0], x2[0], t39[0])]);
	}
	{
		let t42 = splat(4294967295u32);
		t39 = R([vbslq_u32(t41[0], t42[0], t39[0])]);
	}
	res = t39;
	return res;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `runs_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida10d64194e4ab8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(472u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7: R<1> = R([vaddq_u32(t6[0], x2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = Z1;
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let mut t13 = Z2;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		let t16: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x3 + cat_w(t17, Z1);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t20[r], t13[r])));
	}
	{
		let t21 = splat(4u32);
		let t22: R<1> = R([vmulq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([t22[0]]);
		let t24 = x3 + cat_w(t23, Z1);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t27[r], t13[r])));
	}
	res = t13;
	return res;
}

/// `blk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida4573057e0cc25a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize).wrapping_add(160usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize).wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(8usize).wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a7: *const u8 = (x0.wrapping_add(8usize).wrapping_add(40usize) as *const *const u8).read_unaligned();
    let a8: *const u8 = (x0.wrapping_add(8usize).wrapping_add(48usize) as *const *const u8).read_unaligned();
    let a9: *const u8 = (x0.wrapping_add(8usize).wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a10: *const u8 = (x0.wrapping_add(8usize).wrapping_add(64usize) as *const *const u8).read_unaligned();
    let a11: *const u8 = (x0.wrapping_add(8usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a12: *const u8 = (x0.wrapping_add(8usize).wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a13: *const u8 = (x0.wrapping_add(8usize).wrapping_add(88usize) as *const *const u8).read_unaligned();
    let a14: *const u8 = (x0.wrapping_add(8usize).wrapping_add(96usize) as *const *const u8).read_unaligned();
    let a15: *const u8 = (x0.wrapping_add(8usize).wrapping_add(104usize) as *const *const u8).read_unaligned();
    let a16: *const u8 = (x0.wrapping_add(8usize).wrapping_add(112usize) as *const *const u8).read_unaligned();
    let a17: *const u8 = (x0.wrapping_add(8usize).wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a18: *const u8 = (x0.wrapping_add(8usize).wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a19: *const u8 = (x0.wrapping_add(8usize).wrapping_add(136usize) as *const *const u8).read_unaligned();
    let a20: *const u8 = (x0.wrapping_add(8usize).wrapping_add(144usize) as *const *const u8).read_unaligned();
    let a21: *const u8 = (x0.wrapping_add(8usize).wrapping_add(152usize) as *const *const u8).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = i02e5ae8359211b98(l, lid0, live, t0, x1);
	let t2 = t1 + splat64(16u64);
	x2 = lda_u64(t2, live);
	let t3 = shr64(x2, 32u64 as u32);
	let t4: R<1> = R([t3[0]]);
	let t5 = splat((a1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6: R<1> = R([vceqq_u32(t5[0], t4[0])]);
	let mut t7 = Z2;
	let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
	{
		let t10 = splat64(((a2 as usize).wrapping_sub((((a1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
		t7 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t10[r], t7[r])));
	}
	{
		let t11: *const u8;
		if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
			t11 = 0u64 as u64 as usize as *const u8;
		} else {
			let t12 = shr64(x2, 32u64 as u32);
			let t13: R<1> = R([t12[0]]);
			let t14 = splat((a1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15: R<1> = R([vceqq_u32(t14[0], t13[0])]);
			let mut t16 = Z2;
			let t17: R<1> = R([vandq_u32(t9[0], t15[0])]);
			let t18: R<1> = R([vbicq_u32(t9[0], t15[0])]);
			{
				let t19 = splat64(((a3 as usize).wrapping_sub((((a1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
				t16 = R(core::array::from_fn(|r| vbslq_u32(t17[0], t19[r], t16[r])));
			}
			{
				let t20: *const u8;
				if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					t20 = 0u64 as u64 as usize as *const u8;
				} else {
					let t21 = shr64(x2, 32u64 as u32);
					let t22: R<1> = R([t21[0]]);
					let t23 = splat((a1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t24: R<1> = R([vceqq_u32(t23[0], t22[0])]);
					let mut t25 = Z2;
					let t26: R<1> = R([vandq_u32(t18[0], t24[0])]);
					let t27: R<1> = R([vbicq_u32(t18[0], t24[0])]);
					{
						let t28 = splat64(((a4 as usize).wrapping_sub((((a1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
						t25 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t28[r], t25[r])));
					}
					{
						let t29: *const u8;
						if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
							t29 = 0u64 as u64 as usize as *const u8;
						} else {
							let t30 = shr64(x2, 32u64 as u32);
							let t31: R<1> = R([t30[0]]);
							let t32 = splat((a1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t33: R<1> = R([vceqq_u32(t32[0], t31[0])]);
							let mut t34 = Z2;
							let t35: R<1> = R([vandq_u32(t27[0], t33[0])]);
							let t36: R<1> = R([vbicq_u32(t27[0], t33[0])]);
							{
								let t37 = splat64(((a5 as usize).wrapping_sub((((a1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
								t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
							}
							{
								let t38: *const u8;
								if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
									t38 = 0u64 as u64 as usize as *const u8;
								} else {
									let t39 = shr64(x2, 32u64 as u32);
									let t40: R<1> = R([t39[0]]);
									let t41 = splat((a1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t42: R<1> = R([vceqq_u32(t41[0], t40[0])]);
									let mut t43 = Z2;
									let t44: R<1> = R([vandq_u32(t36[0], t42[0])]);
									let t45: R<1> = R([vbicq_u32(t36[0], t42[0])]);
									{
										let t46 = splat64(((a6 as usize).wrapping_sub((((a1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
										t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], t43[r])));
									}
									{
										let t47: *const u8;
										if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
											t47 = 0u64 as u64 as usize as *const u8;
										} else {
											let t48 = shr64(x2, 32u64 as u32);
											let t49: R<1> = R([t48[0]]);
											let t50 = splat((a1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											let t51: R<1> = R([vceqq_u32(t50[0], t49[0])]);
											let mut t52 = Z2;
											let t53: R<1> = R([vandq_u32(t45[0], t51[0])]);
											let t54: R<1> = R([vbicq_u32(t45[0], t51[0])]);
											{
												let t55 = splat64(((a7 as usize).wrapping_sub((((a1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
												t52 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t55[r], t52[r])));
											}
											{
												let t56: *const u8;
												if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
													t56 = 0u64 as u64 as usize as *const u8;
												} else {
													let t57 = shr64(x2, 32u64 as u32);
													let t58: R<1> = R([t57[0]]);
													let t59 = splat((a1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
													let t60: R<1> = R([vceqq_u32(t59[0], t58[0])]);
													let mut t61 = Z2;
													let t62: R<1> = R([vandq_u32(t54[0], t60[0])]);
													let t63: R<1> = R([vbicq_u32(t54[0], t60[0])]);
													{
														let t64 = splat64(((a8 as usize).wrapping_sub((((a1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
														t61 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t64[r], t61[r])));
													}
													{
														let t65: *const u8;
														if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
															t65 = 0u64 as u64 as usize as *const u8;
														} else {
															let t66 = shr64(x2, 32u64 as u32);
															let t67: R<1> = R([t66[0]]);
															let t68 = splat((a1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
															let t69: R<1> = R([vceqq_u32(t68[0], t67[0])]);
															let mut t70 = Z2;
															let t71: R<1> = R([vandq_u32(t63[0], t69[0])]);
															let t72: R<1> = R([vbicq_u32(t63[0], t69[0])]);
															{
																let t73 = splat64(((a9 as usize).wrapping_sub((((a1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																t70 = R(core::array::from_fn(|r| vbslq_u32(t71[0], t73[r], t70[r])));
															}
															{
																let t74: *const u8;
																if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																	t74 = 0u64 as u64 as usize as *const u8;
																} else {
																	let t75 = shr64(x2, 32u64 as u32);
																	let t76: R<1> = R([t75[0]]);
																	let t77 = splat((a1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																	let t78: R<1> = R([vceqq_u32(t77[0], t76[0])]);
																	let mut t79 = Z2;
																	let t80: R<1> = R([vandq_u32(t72[0], t78[0])]);
																	let t81: R<1> = R([vbicq_u32(t72[0], t78[0])]);
																	{
																		let t82 = splat64(((a10 as usize).wrapping_sub((((a1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																		t79 = R(core::array::from_fn(|r| vbslq_u32(t80[0], t82[r], t79[r])));
																	}
																	{
																		let t83: *const u8;
																		if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																			t83 = 0u64 as u64 as usize as *const u8;
																		} else {
																			let t84 = shr64(x2, 32u64 as u32);
																			let t85: R<1> = R([t84[0]]);
																			let t86 = splat((a1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																			let t87: R<1> = R([vceqq_u32(t86[0], t85[0])]);
																			let mut t88 = Z2;
																			let t89: R<1> = R([vandq_u32(t81[0], t87[0])]);
																			let t90: R<1> = R([vbicq_u32(t81[0], t87[0])]);
																			{
																				let t91 = splat64(((a11 as usize).wrapping_sub((((a1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																				t88 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t91[r], t88[r])));
																			}
																			{
																				let t92: *const u8;
																				if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																					t92 = 0u64 as u64 as usize as *const u8;
																				} else {
																					let t93 = shr64(x2, 32u64 as u32);
																					let t94: R<1> = R([t93[0]]);
																					let t95 = splat((a1.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																					let t96: R<1> = R([vceqq_u32(t95[0], t94[0])]);
																					let mut t97 = Z2;
																					let t98: R<1> = R([vandq_u32(t90[0], t96[0])]);
																					let t99: R<1> = R([vbicq_u32(t90[0], t96[0])]);
																					{
																						let t100 = splat64(((a12 as usize).wrapping_sub((((a1.wrapping_add(21u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																						t97 = R(core::array::from_fn(|r| vbslq_u32(t98[0], t100[r], t97[r])));
																					}
																					{
																						let t101: *const u8;
																						if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																							t101 = 0u64 as u64 as usize as *const u8;
																						} else {
																							let t102 = shr64(x2, 32u64 as u32);
																							let t103: R<1> = R([t102[0]]);
																							let t104 = splat((a1.wrapping_add(22u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																							let t105: R<1> = R([vceqq_u32(t104[0], t103[0])]);
																							let mut t106 = Z2;
																							let t107: R<1> = R([vandq_u32(t99[0], t105[0])]);
																							let t108: R<1> = R([vbicq_u32(t99[0], t105[0])]);
																							{
																								let t109 = splat64(((a13 as usize).wrapping_sub((((a1.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																								t106 = R(core::array::from_fn(|r| vbslq_u32(t107[0], t109[r], t106[r])));
																							}
																							{
																								let t110: *const u8;
																								if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																									t110 = 0u64 as u64 as usize as *const u8;
																								} else {
																									let t111 = shr64(x2, 32u64 as u32);
																									let t112: R<1> = R([t111[0]]);
																									let t113 = splat((a1.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																									let t114: R<1> = R([vceqq_u32(t113[0], t112[0])]);
																									let mut t115 = Z2;
																									let t116: R<1> = R([vandq_u32(t108[0], t114[0])]);
																									let t117: R<1> = R([vbicq_u32(t108[0], t114[0])]);
																									{
																										let t118 = splat64(((a14 as usize).wrapping_sub((((a1.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																										t115 = R(core::array::from_fn(|r| vbslq_u32(t116[0], t118[r], t115[r])));
																									}
																									{
																										let t119: *const u8;
																										if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																											t119 = 0u64 as u64 as usize as *const u8;
																										} else {
																											let t120 = shr64(x2, 32u64 as u32);
																											let t121: R<1> = R([t120[0]]);
																											let t122 = splat((a1.wrapping_add(26u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																											let t123: R<1> = R([vceqq_u32(t122[0], t121[0])]);
																											let mut t124 = Z2;
																											let t125: R<1> = R([vandq_u32(t117[0], t123[0])]);
																											let t126: R<1> = R([vbicq_u32(t117[0], t123[0])]);
																											{
																												let t127 = splat64(((a15 as usize).wrapping_sub((((a1.wrapping_add(27u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																												t124 = R(core::array::from_fn(|r| vbslq_u32(t125[0], t127[r], t124[r])));
																											}
																											{
																												let t128: *const u8;
																												if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																													t128 = 0u64 as u64 as usize as *const u8;
																												} else {
																													let t129 = shr64(x2, 32u64 as u32);
																													let t130: R<1> = R([t129[0]]);
																													let t131 = splat((a1.wrapping_add(28u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																													let t132: R<1> = R([vceqq_u32(t131[0], t130[0])]);
																													let mut t133 = Z2;
																													let t134: R<1> = R([vandq_u32(t126[0], t132[0])]);
																													let t135: R<1> = R([vbicq_u32(t126[0], t132[0])]);
																													{
																														let t136 = splat64(((a16 as usize).wrapping_sub((((a1.wrapping_add(29u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																														t133 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t136[r], t133[r])));
																													}
																													{
																														let t137: *const u8;
																														if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																															t137 = 0u64 as u64 as usize as *const u8;
																														} else {
																															let t138 = shr64(x2, 32u64 as u32);
																															let t139: R<1> = R([t138[0]]);
																															let t140 = splat((a1.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																															let t141: R<1> = R([vceqq_u32(t140[0], t139[0])]);
																															let mut t142 = Z2;
																															let t143: R<1> = R([vandq_u32(t135[0], t141[0])]);
																															let t144: R<1> = R([vbicq_u32(t135[0], t141[0])]);
																															{
																																let t145 = splat64(((a17 as usize).wrapping_sub((((a1.wrapping_add(31u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																t142 = R(core::array::from_fn(|r| vbslq_u32(t143[0], t145[r], t142[r])));
																															}
																															{
																																let t146: *const u8;
																																if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																	t146 = 0u64 as u64 as usize as *const u8;
																																} else {
																																	let t147 = shr64(x2, 32u64 as u32);
																																	let t148: R<1> = R([t147[0]]);
																																	let t149 = splat((a1.wrapping_add(32u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																	let t150: R<1> = R([vceqq_u32(t149[0], t148[0])]);
																																	let mut t151 = Z2;
																																	let t152: R<1> = R([vandq_u32(t144[0], t150[0])]);
																																	let t153: R<1> = R([vbicq_u32(t144[0], t150[0])]);
																																	{
																																		let t154 = splat64(((a18 as usize).wrapping_sub((((a1.wrapping_add(33u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																		t151 = R(core::array::from_fn(|r| vbslq_u32(t152[0], t154[r], t151[r])));
																																	}
																																	{
																																		let t155: *const u8;
																																		if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																			t155 = 0u64 as u64 as usize as *const u8;
																																		} else {
																																			let t156 = shr64(x2, 32u64 as u32);
																																			let t157: R<1> = R([t156[0]]);
																																			let t158 = splat((a1.wrapping_add(34u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																			let t159: R<1> = R([vceqq_u32(t158[0], t157[0])]);
																																			let mut t160 = Z2;
																																			let t161: R<1> = R([vandq_u32(t153[0], t159[0])]);
																																			let t162: R<1> = R([vbicq_u32(t153[0], t159[0])]);
																																			{
																																				let t163 = splat64(((a19 as usize).wrapping_sub((((a1.wrapping_add(35u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																				t160 = R(core::array::from_fn(|r| vbslq_u32(t161[0], t163[r], t160[r])));
																																			}
																																			{
																																				let t164: *const u8;
																																				if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																					t164 = 0u64 as u64 as usize as *const u8;
																																				} else {
																																					let t165 = shr64(x2, 32u64 as u32);
																																					let t166: R<1> = R([t165[0]]);
																																					let t167 = splat((a1.wrapping_add(36u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																					let t168: R<1> = R([vceqq_u32(t167[0], t166[0])]);
																																					let mut t169 = Z2;
																																					let t170: R<1> = R([vandq_u32(t162[0], t168[0])]);
																																					let t171: R<1> = R([vbicq_u32(t162[0], t168[0])]);
																																					{
																																						let t172 = splat64(((a20 as usize).wrapping_sub((((a1.wrapping_add(37u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																						t169 = R(core::array::from_fn(|r| vbslq_u32(t170[0], t172[r], t169[r])));
																																					}
																																					{
																																						let t173: *const u8;
																																						if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																							t173 = 0u64 as u64 as usize as *const u8;
																																						} else {
																																							let t174 = shr64(x2, 32u64 as u32);
																																							let t175: R<1> = R([t174[0]]);
																																							let t176 = splat((a1.wrapping_add(38u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																							let t177: R<1> = R([vceqq_u32(t176[0], t175[0])]);
																																							let mut t178 = Z2;
																																							let t179: R<1> = R([vandq_u32(t171[0], t177[0])]);
																																							let t180: R<1> = R([vbicq_u32(t171[0], t177[0])]);
																																							{
																																								let t181 = splat64(((a21 as usize).wrapping_sub((((a1.wrapping_add(39u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																								t178 = R(core::array::from_fn(|r| vbslq_u32(t179[0], t181[r], t178[r])));
																																							}
																																							{
																																								let t182: *const u8;
																																								if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																									t182 = 0u64 as u64 as usize as *const u8;
																																								} else {
																																									t182 = 0u64 as u64 as usize as *const u8;
																																								}
																																								let t183 = splat64(t182 as usize as u64);
																																								t178 = R(core::array::from_fn(|r| vbslq_u32(t180[0], t183[r], t178[r])));
																																							}
																																							let t184 = (bits(&t171).trailing_zeros() as usize).min(15);
																																							let t185 = core::mem::transmute::<R<2>, [u32; 32]>(t178);
																																							t173 = { let j = t184; (((t185[16 + j] as u64) << 32 | t185[j] as u64) as usize as *const u8) };
																																						}
																																						let t186 = splat64(t173 as usize as u64);
																																						t169 = R(core::array::from_fn(|r| vbslq_u32(t171[0], t186[r], t169[r])));
																																					}
																																					let t187 = (bits(&t162).trailing_zeros() as usize).min(15);
																																					let t188 = core::mem::transmute::<R<2>, [u32; 32]>(t169);
																																					t164 = { let j = t187; (((t188[16 + j] as u64) << 32 | t188[j] as u64) as usize as *const u8) };
																																				}
																																				let t189 = splat64(t164 as usize as u64);
																																				t160 = R(core::array::from_fn(|r| vbslq_u32(t162[0], t189[r], t160[r])));
																																			}
																																			let t190 = (bits(&t153).trailing_zeros() as usize).min(15);
																																			let t191 = core::mem::transmute::<R<2>, [u32; 32]>(t160);
																																			t155 = { let j = t190; (((t191[16 + j] as u64) << 32 | t191[j] as u64) as usize as *const u8) };
																																		}
																																		let t192 = splat64(t155 as usize as u64);
																																		t151 = R(core::array::from_fn(|r| vbslq_u32(t153[0], t192[r], t151[r])));
																																	}
																																	let t193 = (bits(&t144).trailing_zeros() as usize).min(15);
																																	let t194 = core::mem::transmute::<R<2>, [u32; 32]>(t151);
																																	t146 = { let j = t193; (((t194[16 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8) };
																																}
																																let t195 = splat64(t146 as usize as u64);
																																t142 = R(core::array::from_fn(|r| vbslq_u32(t144[0], t195[r], t142[r])));
																															}
																															let t196 = (bits(&t135).trailing_zeros() as usize).min(15);
																															let t197 = core::mem::transmute::<R<2>, [u32; 32]>(t142);
																															t137 = { let j = t196; (((t197[16 + j] as u64) << 32 | t197[j] as u64) as usize as *const u8) };
																														}
																														let t198 = splat64(t137 as usize as u64);
																														t133 = R(core::array::from_fn(|r| vbslq_u32(t135[0], t198[r], t133[r])));
																													}
																													let t199 = (bits(&t126).trailing_zeros() as usize).min(15);
																													let t200 = core::mem::transmute::<R<2>, [u32; 32]>(t133);
																													t128 = { let j = t199; (((t200[16 + j] as u64) << 32 | t200[j] as u64) as usize as *const u8) };
																												}
																												let t201 = splat64(t128 as usize as u64);
																												t124 = R(core::array::from_fn(|r| vbslq_u32(t126[0], t201[r], t124[r])));
																											}
																											let t202 = (bits(&t117).trailing_zeros() as usize).min(15);
																											let t203 = core::mem::transmute::<R<2>, [u32; 32]>(t124);
																											t119 = { let j = t202; (((t203[16 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8) };
																										}
																										let t204 = splat64(t119 as usize as u64);
																										t115 = R(core::array::from_fn(|r| vbslq_u32(t117[0], t204[r], t115[r])));
																									}
																									let t205 = (bits(&t108).trailing_zeros() as usize).min(15);
																									let t206 = core::mem::transmute::<R<2>, [u32; 32]>(t115);
																									t110 = { let j = t205; (((t206[16 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8) };
																								}
																								let t207 = splat64(t110 as usize as u64);
																								t106 = R(core::array::from_fn(|r| vbslq_u32(t108[0], t207[r], t106[r])));
																							}
																							let t208 = (bits(&t99).trailing_zeros() as usize).min(15);
																							let t209 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
																							t101 = { let j = t208; (((t209[16 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8) };
																						}
																						let t210 = splat64(t101 as usize as u64);
																						t97 = R(core::array::from_fn(|r| vbslq_u32(t99[0], t210[r], t97[r])));
																					}
																					let t211 = (bits(&t90).trailing_zeros() as usize).min(15);
																					let t212 = core::mem::transmute::<R<2>, [u32; 32]>(t97);
																					t92 = { let j = t211; (((t212[16 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8) };
																				}
																				let t213 = splat64(t92 as usize as u64);
																				t88 = R(core::array::from_fn(|r| vbslq_u32(t90[0], t213[r], t88[r])));
																			}
																			let t214 = (bits(&t81).trailing_zeros() as usize).min(15);
																			let t215 = core::mem::transmute::<R<2>, [u32; 32]>(t88);
																			t83 = { let j = t214; (((t215[16 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8) };
																		}
																		let t216 = splat64(t83 as usize as u64);
																		t79 = R(core::array::from_fn(|r| vbslq_u32(t81[0], t216[r], t79[r])));
																	}
																	let t217 = (bits(&t72).trailing_zeros() as usize).min(15);
																	let t218 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
																	t74 = { let j = t217; (((t218[16 + j] as u64) << 32 | t218[j] as u64) as usize as *const u8) };
																}
																let t219 = splat64(t74 as usize as u64);
																t70 = R(core::array::from_fn(|r| vbslq_u32(t72[0], t219[r], t70[r])));
															}
															let t220 = (bits(&t63).trailing_zeros() as usize).min(15);
															let t221 = core::mem::transmute::<R<2>, [u32; 32]>(t70);
															t65 = { let j = t220; (((t221[16 + j] as u64) << 32 | t221[j] as u64) as usize as *const u8) };
														}
														let t222 = splat64(t65 as usize as u64);
														t61 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t222[r], t61[r])));
													}
													let t223 = (bits(&t54).trailing_zeros() as usize).min(15);
													let t224 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
													t56 = { let j = t223; (((t224[16 + j] as u64) << 32 | t224[j] as u64) as usize as *const u8) };
												}
												let t225 = splat64(t56 as usize as u64);
												t52 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t225[r], t52[r])));
											}
											let t226 = (bits(&t45).trailing_zeros() as usize).min(15);
											let t227 = core::mem::transmute::<R<2>, [u32; 32]>(t52);
											t47 = { let j = t226; (((t227[16 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8) };
										}
										let t228 = splat64(t47 as usize as u64);
										t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t228[r], t43[r])));
									}
									let t229 = (bits(&t36).trailing_zeros() as usize).min(15);
									let t230 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
									t38 = { let j = t229; (((t230[16 + j] as u64) << 32 | t230[j] as u64) as usize as *const u8) };
								}
								let t231 = splat64(t38 as usize as u64);
								t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t231[r], t34[r])));
							}
							let t232 = (bits(&t27).trailing_zeros() as usize).min(15);
							let t233 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
							t29 = { let j = t232; (((t233[16 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8) };
						}
						let t234 = splat64(t29 as usize as u64);
						t25 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t234[r], t25[r])));
					}
					let t235 = (bits(&t18).trailing_zeros() as usize).min(15);
					let t236 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
					t20 = { let j = t235; (((t236[16 + j] as u64) << 32 | t236[j] as u64) as usize as *const u8) };
				}
				let t237 = splat64(t20 as usize as u64);
				t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t237[r], t16[r])));
			}
			let t238 = (bits(&t9).trailing_zeros() as usize).min(15);
			let t239 = core::mem::transmute::<R<2>, [u32; 32]>(t16);
			t11 = { let j = t238; (((t239[16 + j] as u64) << 32 | t239[j] as u64) as usize as *const u8) };
		}
		let t240 = splat64(t11 as usize as u64);
		t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t240[r], t7[r])));
	}
	let t241: R<1> = R([x2[0]]);
	let t242: R<1> = R([t241[0]]);
	res = t7 + cat_w(t242, Z1);
	return res;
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

/// `src_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc2f1f3dc34b1485(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = ic25cdbfcf2bfdee1(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x3[0]), vreinterpretq_s32_u32(t0[0]))]);
	let t2: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t3: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	res = R([vorrq_u32(t1[0], t4[0])]);
	return res;
}

/// `merge_segments_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc384b2d1b5bdd95(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = ib9cf6635cc776d49(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i10ec81a4ee76e698(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		if23054bbd028026a(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
	}
}

/// `ord_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc471a9b55a63f03(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4 = splat(x1);
	let t5: R<1> = R([vcltq_u32(t3[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		let t10 = splat(x1);
		t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
	}
	x4 = t6;
	x5 = x3;
	x6 = x3;
	let mut t11 = live;
	loop {
		let t12: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t11 = R([vandq_u32(t11[0], t12[0])]);
		if !any(&t11) { break; }
		let t13: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t14: R<1> = R([vandq_u32(t11[0], t13[0])]);
		let mut t15: R<1> = t13;
		if any(&t14) {
			let t16 = i144a035f9fec01e9(l, lid0, t14, x0, x6, x2);
			t15 = R([vbslq_u32(t14[0], t16[0], t15[0])]);
		}
		let mut t17 = Z1;
		let t18: R<1> = R([vandq_u32(t11[0], t15[0])]);
		let t19: R<1> = R([vbicq_u32(t11[0], t15[0])]);
		{
			let t20 = splat(1u32);
			t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
		}
		{
			let t21 = Z1;
			t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
		}
		let t22: R<1> = R([vaddq_u32(x5[0], t17[0])]);
		x5 = R([vbslq_u32(t11[0], t22[0], x5[0])]);
		let t23: R<1> = R([vandq_u32(t11[0], live[0])]);
		let t24 = splat(1u32);
		let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		let t26 = x6;
		x6 = t25;
	}
	res = x5;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd61cace1099cfac(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i67d9b3e87141d867(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i982338b32e8ba912(l, lid0, live, x0b, x0i, t0);
	res = i0cd2a3c1831bd686(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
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

/// `intern_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd9b34232affccc4(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: *const u8 = core::ptr::null();
	let mut x49: *const u8 = core::ptr::null();
	let mut x50: u32 = 0;
	let mut x51: u64 = 0;
	let mut x58: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let [mut x42, mut x43, mut x52, mut x55, mut x56, mut x57, mut x59, mut x60, mut x63, mut x64, mut x65, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x75, mut x76, mut x53_0, mut x61_0, mut x62_0, mut x53_4, mut x53_8, mut x53_12, mut x53_16, mut x53_20, mut x53_24, mut x53_25, mut x53_26, mut x53_28] = [Z1; 31];
	let mut x54 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i25c40bb3719e985a(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t17);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i45693f05a5128d5e(l, lid0, (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	let t19 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x40.wrapping_sub(1u32));
	let t20 = icaf357dcd0558c60(l, lid0, splat(u32::MAX), t19.as_ptr());
	let t21 = i40ed4a7178e9d3be(l, lid0, splat(u32::MAX), t18.as_ptr(), t19.as_ptr(), t20);
	let t22 = splat(4294967295u32);
	let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
	let mut t24 = Z1;
	let t25: R<1> = R([vmvnq_u32(t23[0])]);
	{
		let t26 = splat(x40);
		t24 = R([vbslq_u32(t23[0], t26[0], t24[0])]);
	}
	{
		let t27 = Z1;
		t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
	}
	x42 = t24;
	let t28 = splat(2u32);
	let t29: R<1> = R([vaddq_u32(x42[0], t28[0])]);
	let t30 = ibcbfef696fbc0c02(l, lid0, splat(u32::MAX), x39);
	let t31 = splat(2u32.wrapping_mul(t30));
	x43 = R([vaddq_u32(t29[0], t31[0])]);
	x44 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 0u32);
	x45 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 16u32);
	x46 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 24u32);
	let t32 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 48u32);
	x47 = t32.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x48 = shared_x28.wrapping_add((2u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x49 = shared_x28.wrapping_add((3u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x50 = 0u32;
	let mut t33 = live;
	loop {
		let t34 = splat(x50);
		let t35: R<1> = R([vcltq_u32(t34[0], x43[0])]);
		t33 = R([vandq_u32(t33[0], t35[0])]);
		if !any(&t33) { break; }
		x51 = i3e1a8dfd7d066f17(l, lid0, t33, t16.as_ptr(), x39, x42, x43, x50, x49, x30, x31, shared);
		x50 = x51.wrapping_shr(32u64 as u32) as u32;
		let t36 = iota(x30);
		let t37 = splat(x51 as u32);
		let t38: R<1> = R([vcltq_u32(t36[0], t37[0])]);
		let mut t39 = Z1;
		let t40: R<1> = R([vandq_u32(t33[0], t38[0])]);
		let t41: R<1> = R([vbicq_u32(t33[0], t38[0])]);
		if any(&t40) {
			let mut t42: R<1>;
			if all(&t40) {
				let t43 = (x49 as *const u32).add(x30 as usize);
				t42 = R([vld1q_u32(t43.add(0))]);
			} else {
				let t44 = ix_on(t40, t36);
				let t45 = x49 as *const u32;
				let mut t46 = Z1;
				let t47 = words1(t44);
				t46 = ldj_u32(|j| t45.add(t47[j] as usize) as *const u8);
				t42 = t46;
			}
			t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
		}
		{
			t39 = R([vbslq_u32(t41[0], t22[0], t39[0])]);
		}
		x52 = t39;
		x53_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x53_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x53_28 = t22;
		let t48: R<1> = R([vcneq_u32(x52[0], t22[0])]);
		let t49: R<1> = R([vandq_u32(t33[0], t48[0])]);
		if any(&t49) {
			let t50 = i0b464cd4edc9d42a(l, lid0, t49, t16.as_ptr(), x39, x42, x52);
			let t51 = iota(0u32);
			let t52 = ix_on(t49, t51);
			let t53 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t52, 32);
			x53_0 = R([vbslq_u32(t49[0], t53[0], x53_0[0])]);
			let t54 = ix_on(t49, t51);
			let t55 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 32);
			x53_4 = R([vbslq_u32(t49[0], t55[0], x53_4[0])]);
			let t56 = ix_on(t49, t51);
			let t57 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(8) as *const u8, t56, 32);
			x53_8 = R([vbslq_u32(t49[0], t57[0], x53_8[0])]);
			let t58 = ix_on(t49, t51);
			let t59 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(12) as *const u8, t58, 32);
			x53_12 = R([vbslq_u32(t49[0], t59[0], x53_12[0])]);
			let t60 = ix_on(t49, t51);
			let t61 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(16) as *const u8, t60, 32);
			x53_16 = R([vbslq_u32(t49[0], t61[0], x53_16[0])]);
			let t62 = ix_on(t49, t51);
			let t63 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(20) as *const u8, t62, 32);
			x53_20 = R([vbslq_u32(t49[0], t63[0], x53_20[0])]);
			let t64 = ix_on(t49, t51);
			let t65 = ld_u8((t50.as_ptr() as *const u8).wrapping_add(24) as *const u8, t64, 32);
			let t66: R<1> = R([vtstq_u32(t65[0], t65[0])]);
			x53_24 = R([vbslq_u32(t49[0], t66[0], x53_24[0])]);
			let t67 = ix_on(t49, t51);
			let t68 = ld_u8((t50.as_ptr() as *const u8).wrapping_add(25) as *const u8, t67, 32);
			let t69: R<1> = R([vtstq_u32(t68[0], t68[0])]);
			x53_25 = R([vbslq_u32(t49[0], t69[0], x53_25[0])]);
			let t70 = ix_on(t49, t51);
			let t71 = ld_u16((t50.as_ptr() as *const u8).wrapping_add(26) as *const u8, t70, 32);
			x53_26 = R([vbslq_u32(t49[0], t71[0], x53_26[0])]);
			let t72 = ix_on(t49, t51);
			let t73 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(28) as *const u8, t72, 32);
			x53_28 = R([vbslq_u32(t49[0], t73[0], x53_28[0])]);
		}
		let mut t74 = Z2;
		let t75: R<1> = R([vandq_u32(t33[0], x53_24[0])]);
		let t76: R<1> = R([vbicq_u32(t33[0], x53_24[0])]);
		if any(&t75) {
			let mut t77 = [[0u8; 32]; 16];
			let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
			let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
			let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
			let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
			let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
			let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
			let t84 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
			let t85 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
			let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
			let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
			for j in 0..16 { (t77[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t78[j]); (t77[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t79[j]); (t77[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t80[j]); (t77[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t81[j]); (t77[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t82[j]); (t77[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t83[j]); (t77[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t84[j] != 0); (t77[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t85[j] != 0); (t77[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t86[j] as u16); (t77[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t87[j]); }
			let t88: R<2>;
			let t89 = bits(&t75);
			if t89.count_ones() <= 2 {
				let mut t90 = [0u32; 32];
				let mut t91 = t89;
				while t91 != 0 {
					let j = t91.trailing_zeros() as usize;
					t91 &= t91 - 1;
					let t92: *const u8 = ((t77.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t93 = icaf357dcd0558c60(l, lid0, splat(u32::MAX), t92);
					t90[j] = vgetq_lane_u32::<0>(t93[0]);
					t90[16 + j] = vgetq_lane_u32::<0>(t93[1]);
				}
				t88 = core::mem::transmute::<[u32; 32], R<2>>(t90);
			} else {
				t88 = i62db8b2130be2607(l, lid0, t75, t77.as_ptr() as *const u8, 0u32);
			}
			t74 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t88[r], t74[r])));
		}
		{
			let t94 = splat64(0u64);
			t74 = R(core::array::from_fn(|r| vbslq_u32(t76[0], t94[r], t74[r])));
		}
		x54 = t74;
		let mut t95 = Z1;
		let t96: R<1> = R([vandq_u32(t33[0], x53_24[0])]);
		let t97: R<1> = R([vbicq_u32(t33[0], x53_24[0])]);
		if any(&t96) {
			let mut t98 = [[0u8; 32]; 16];
			let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
			let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
			let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
			let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
			let t103 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
			let t104 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
			let t105 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
			let t106 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
			let t107 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
			let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
			for j in 0..16 { (t98[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t99[j]); (t98[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t100[j]); (t98[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t101[j]); (t98[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t102[j]); (t98[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t103[j]); (t98[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t104[j]); (t98[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t105[j] != 0); (t98[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t106[j] != 0); (t98[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t107[j] as u16); (t98[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t108[j]); }
			let t109: R<1>;
			let t110 = bits(&t96);
			if t110.count_ones() <= 2 {
				let t111 = core::mem::transmute::<R<2>, [u32; 32]>(x54);
				let mut t112 = [0u32; 16];
				let mut t113 = t110;
				while t113 != 0 {
					let j = t113.trailing_zeros() as usize;
					t113 &= t113 - 1;
					let t114: *const u8 = ((t98.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t115 = ib172f6812a015a7c(l, lid0, splat(u32::MAX), t18.as_ptr(), t114, (t111[16 + j] as u64) << 32 | t111[j] as u64);
					t112[j] = vgetq_lane_u32::<0>(t115[0]);
				}
				t109 = core::mem::transmute::<[u32; 16], R<1>>(t112);
			} else {
				t109 = iae6b1dc824336e7a(l, lid0, t96, t18.as_ptr(), t98.as_ptr() as *const u8, 0u32, x54);
			}
			t95 = R([vbslq_u32(t96[0], t109[0], t95[0])]);
		}
		{
			t95 = R([vbslq_u32(t97[0], t22[0], t95[0])]);
		}
		x55 = t95;
		let t116: R<1> = R([vandq_u32(x53_24[0], x53_25[0])]);
		let t117: R<1> = R([vceqq_u32(x55[0], t22[0])]);
		x56 = R([vandq_u32(t116[0], t117[0])]);
		let mut t118 = Z1;
		let t119: R<1> = R([vandq_u32(t33[0], x56[0])]);
		let t120: R<1> = R([vbicq_u32(t33[0], x56[0])]);
		{
			t118 = R([vbslq_u32(t119[0], x52[0], t118[0])]);
		}
		{
			t118 = R([vbslq_u32(t120[0], t22[0], t118[0])]);
		}
		if ((x30.wrapping_mul(2u32)) as u64) + 15 * ((2u32) as u64) <= u32::MAX as u64 {
			let t121 = (shared_x28 as *mut u32).add(x30.wrapping_mul(2u32) as usize);
			let t122 = 2u32 as usize;
			stj_u32(t33, t118, |j| t121.add(j * t122) as *mut u8);
		} else {
			let t123: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t124 = words1(t123);
			stj_u32(t33, t118, |j| (shared_x28 as *mut u32).add(t124[j] as usize) as *mut u8);
		}
		let t125: R<1> = R([x54[0]]);
		if ((x30.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 15 * ((2u32) as u64) <= u32::MAX as u64 {
			let t126 = (shared_x28 as *mut u32).add(x30.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t127 = 2u32 as usize;
			stj_u32(t33, t125, |j| t126.add(j * t127) as *mut u8);
		} else {
			let t128: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t129 = words1(t128);
			stj_u32(t33, t125, |j| (shared_x28 as *mut u32).add(t129[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t33);
		x57 = t22;
		x58 = 0u32;
		let mut t130 = t33;
		loop {
			let t131 = splat(x58);
			let t132: R<1> = R([vcgtq_u32(t36[0], t131[0])]);
			let t133: R<1> = R([vandq_u32(x56[0], t132[0])]);
			let t134: R<1> = R([vceqq_u32(x57[0], t22[0])]);
			let t135: R<1> = R([vandq_u32(t133[0], t134[0])]);
			t130 = R([vandq_u32(t130[0], t135[0])]);
			if !any(&t130) { break; }
			let mut t136 = splat(if (shared_x28.wrapping_add((2u32.wrapping_mul(x58) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((shared_x28.wrapping_add(((((2u32).wrapping_mul(x58)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t137: R<1> = R([x54[0]]);
				let t138 = splat((shared_x28.wrapping_add((2u32.wrapping_mul(x58).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t136 = R([vceqq_u32(t138[0], t137[0])]);
			}
			let t139: R<1> = R([vandq_u32(t130[0], t136[0])]);
			let mut t140: R<1> = t136;
			if any(&t139) {
				let t141: u32 = (shared_x28.wrapping_add((2u32.wrapping_mul(x58) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t142 = splat(t141);
				let t143 = i0b464cd4edc9d42a(l, lid0, t139, t16.as_ptr(), x39, x42, t142);
				let mut t144 = [[0u8; 32]; 16];
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
				let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
				let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
				let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
				let t149 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
				let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
				let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
				let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
				let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
				let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
				for j in 0..16 { (t144[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t145[j]); (t144[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t146[j]); (t144[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t147[j]); (t144[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t148[j]); (t144[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t149[j]); (t144[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t150[j]); (t144[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t151[j] != 0); (t144[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t152[j] != 0); (t144[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t153[j] as u16); (t144[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t154[j]); }
				let t155: R<1>;
				let t156 = bits(&t139);
				if t156.count_ones() <= 2 {
					let mut t157 = [0u32; 16];
					let mut t158 = t156;
					while t158 != 0 {
						let j = t158.trailing_zeros() as usize;
						t158 &= t158 - 1;
						let t159: *const u8 = ((t143.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t160: *const u8 = ((t144.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t161 = i0aec1779968e2312(l, lid0, splat(u32::MAX), t159, t160);
						t157[j] = if t161 { u32::MAX } else { 0 };
					}
					t155 = core::mem::transmute::<[u32; 16], R<1>>(t157);
				} else {
					t155 = i2d88f8831793ed18(l, lid0, t139, t143.as_ptr() as *const u8, 0u32, t144.as_ptr() as *const u8, 0u32);
				}
				t140 = R([vbslq_u32(t139[0], t155[0], t140[0])]);
			}
			let t162: R<1> = R([vandq_u32(t130[0], t140[0])]);
			{
				let t163 = splat(x58);
				x57 = R([vbslq_u32(t162[0], t163[0], x57[0])]);
			}
			let t164: R<1> = R([vandq_u32(t130[0], live[0])]);
			let t165 = x58;
			x58 = x58.wrapping_add(1u32);
		}
		let t166: R<1> = R([vceqq_u32(x57[0], t22[0])]);
		x59 = R([vandq_u32(x56[0], t166[0])]);
		let mut t167 = Z1;
		let t168: R<1> = R([vandq_u32(t33[0], x59[0])]);
		let t169: R<1> = R([vbicq_u32(t33[0], x59[0])]);
		if any(&t168) {
			let mut t170 = [[0u8; 32]; 16];
			let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
			let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
			let t173 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
			let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
			let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
			let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
			let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
			let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
			let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
			let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
			for j in 0..16 { (t170[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t171[j]); (t170[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t172[j]); (t170[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t173[j]); (t170[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t174[j]); (t170[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t175[j]); (t170[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t176[j]); (t170[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t177[j] != 0); (t170[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t178[j] != 0); (t170[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t179[j] as u16); (t170[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t180[j]); }
			let t181: R<1>;
			let t182 = bits(&t168);
			if t182.count_ones() <= 2 {
				let mut t183 = [0u32; 16];
				let mut t184 = t182;
				while t184 != 0 {
					let j = t184.trailing_zeros() as usize;
					t184 &= t184 - 1;
					let t185: *const u8 = ((t170.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t186 = if0cad793ce9031bb(l, lid0, t185);
					t183[j] = vgetq_lane_u32::<0>(t186[0]);
				}
				t181 = core::mem::transmute::<[u32; 16], R<1>>(t183);
			} else {
				t181 = ibe082ffd7838c05b(l, lid0, t168, t170.as_ptr() as *const u8, 0u32);
			}
			t167 = R([vbslq_u32(t168[0], t181[0], t167[0])]);
		}
		{
			let t187 = Z1;
			t167 = R([vbslq_u32(t169[0], t187[0], t167[0])]);
		}
		x60 = t167;
		let mut t188 = Z1;
		let t189: R<1> = R([vandq_u32(t33[0], x59[0])]);
		let t190: R<1> = R([vbicq_u32(t33[0], x59[0])]);
		{
			let t191 = splat(1u32);
			t188 = R([vbslq_u32(t189[0], t191[0], t188[0])]);
		}
		{
			let t192 = Z1;
			t188 = R([vbslq_u32(t190[0], t192[0], t188[0])]);
		}
		let t193 = id8f6ecd9da71ea73(l, lid0, t33, t188, x30, x31, shared);
		let t194 = iota(0u32);
		let t195 = ix_on(t33, t194);
		x61_0 = ld_u32((t193.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196 = id8f6ecd9da71ea73(l, lid0, t33, x60, x30, x31, shared);
		let t197 = ix_on(t33, t194);
		x62_0 = ld_u32((t196.as_ptr() as *const u8) as *const u8, t197, 8);
		let t198: R<1>;
		let t199 = bits(&t33);
		if t199.count_ones() <= 2 {
			let mut t200 = [0u32; 16];
			let mut t201 = t199;
			while t201 != 0 {
				let j = t201.trailing_zeros() as usize;
				t201 &= t201 - 1;
				let t202 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 32u32);
				t200[j] = t202;
			}
			t198 = core::mem::transmute::<[u32; 16], R<1>>(t200);
		} else {
			let t203 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 32u32);
			t198 = splat(t203);
		}
		x63 = t198;
		let t204: R<1>;
		let t205 = bits(&t33);
		if t205.count_ones() <= 2 {
			let mut t206 = [0u32; 16];
			let mut t207 = t205;
			while t207 != 0 {
				let j = t207.trailing_zeros() as usize;
				t207 &= t207 - 1;
				let t208 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 40u32);
				t206[j] = t208;
			}
			t204 = core::mem::transmute::<[u32; 16], R<1>>(t206);
		} else {
			let t209 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 40u32);
			t204 = splat(t209);
		}
		x64 = t204;
		let t210: R<1>;
		let t211 = bits(&t33);
		if t211.count_ones() <= 2 {
			let mut t212 = [0u32; 16];
			let mut t213 = t211;
			while t213 != 0 {
				let j = t213.trailing_zeros() as usize;
				t213 &= t213 - 1;
				let t214 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 56u32);
				t212[j] = t214;
			}
			t210 = core::mem::transmute::<[u32; 16], R<1>>(t212);
		} else {
			let t215 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 56u32);
			t210 = splat(t215);
		}
		x65 = t210;
		let t216: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
		let t217 = splat(x45);
		let t218: R<1> = R([vcltq_u32(t216[0], t217[0])]);
		let t219: R<1> = R([vandq_u32(x59[0], t218[0])]);
		let t220: R<1> = R([vaddq_u32(x64[0], x62_0[0])]);
		let t221: R<1> = R([vaddq_u32(t220[0], x60[0])]);
		let t222 = splat(x46);
		let t223: R<1> = R([vcleq_u32(t221[0], t222[0])]);
		let t224: R<1> = R([vandq_u32(t219[0], t223[0])]);
		let t225: R<1> = R([vaddq_u32(x65[0], x61_0[0])]);
		let t226 = splat(x47);
		let t227: R<1> = R([vcltq_u32(t225[0], t226[0])]);
		x66 = R([vandq_u32(t224[0], t227[0])]);
		x67 = t22;
		let t228: R<1> = R([vandq_u32(t33[0], x66[0])]);
		if any(&t228) {
			let t229: R<1>;
			let t230 = bits(&t228);
			if t230.count_ones() <= 2 {
				let mut t231 = [0u32; 16];
				let mut t232 = t230;
				while t232 != 0 {
					let j = t232.trailing_zeros() as usize;
					t232 &= t232 - 1;
					let t233 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 88u32, 1u32);
					t231[j] = t233;
				}
				t229 = core::mem::transmute::<[u32; 16], R<1>>(t231);
			} else {
				let t234 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 88u32, 1u32);
				t229 = splat(t234);
			}
			let t235: R<1> = R([vaddq_u32(t229[0], x64[0])]);
			x68 = R([vaddq_u32(t235[0], x62_0[0])]);
			x69 = x53_8;
			let mut t236 = t228;
			loop {
				let mut t237 = [[0u8; 32]; 16];
				let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
				let t239 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
				let t240 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
				let t241 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
				let t242 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
				let t243 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
				let t244 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
				let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
				let t246 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
				let t247 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
				for j in 0..16 { (t237[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t238[j]); (t237[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t239[j]); (t237[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t240[j]); (t237[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t241[j]); (t237[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t242[j]); (t237[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t243[j]); (t237[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t244[j] != 0); (t237[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t245[j] != 0); (t237[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t246[j] as u16); (t237[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t247[j]); }
				let t248 = t237.as_ptr() as *const u8;
				let t249 = i76bfe2cf3a42919c(l, lid0, t236, t248, 0u32, &mut x69, &mut x70);
				x71 = R([vbslq_u32(t236[0], t249[0], x71[0])]);
				let t250 = Z1;
				let t251: R<1> = R([vcneq_u32(t249[0], t250[0])]);
				let t252: R<1> = R([vcneq_u32(x71[0], t22[0])]);
				let t253: R<1> = R([vandq_u32(t251[0], t252[0])]);
				t236 = R([vandq_u32(t236[0], t253[0])]);
				if !any(&t236) { break; }
				x72 = 0u32;
				let mut t254 = t236;
				loop {
					let t255 = splat(x72);
					let t256: R<1> = R([vcltq_u32(t255[0], x71[0])]);
					t254 = R([vandq_u32(t254[0], t256[0])]);
					if !any(&t254) { break; }
					let t257: R<1> = R([vshlq_u32(x70[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x72) & 31) as i32)))]);
					let t258: R<1> = R([vandq_u32(t257[0], vdupq_n_u32(255))]);
					let t259 = x68;
					x68 = R([vsubq_u32(x68[0], t254[0])]);
					let t260 = words1(t259);
					stj_u8(t254, t258, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t260[j] as usize * 1));
					let t261: R<1> = R([vandq_u32(t254[0], live[0])]);
					let t262 = x72;
					x72 = x72.wrapping_add(1u32);
				}
			}
			let t263: R<1> = R([vaddq_u32(x64[0], x62_0[0])]);
			let t264: R<1> = R([vaddq_u32(t263[0], x60[0])]);
			let t265: R<1>;
			let t266 = bits(&t228);
			if t266.count_ones() <= 2 {
				let mut t267 = [0u32; 16];
				let mut t268 = t266;
				while t268 != 0 {
					let j = t268.trailing_zeros() as usize;
					t268 &= t268 - 1;
					let t269 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 64u32, 8u32);
					t267[j] = t269;
				}
				t265 = core::mem::transmute::<[u32; 16], R<1>>(t267);
			} else {
				let t270 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 64u32, 8u32);
				t265 = splat(t270);
			}
			let t271: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
			let t272 = splat(8u32);
			let t273: R<1> = R([vmulq_u32(t272[0], t271[0])]);
			let t274: R<1> = R([vaddq_u32(t265[0], t273[0])]);
			let t275 = cat_w(lo(t264), Z1);
			let t276 = words1(t274);
			stj_u64(t228, t275, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t276[j] as usize * 1));
			let t277: R<1>;
			let t278 = bits(&t228);
			if t278.count_ones() <= 2 {
				let mut t279 = [0u32; 16];
				let mut t280 = t278;
				while t280 != 0 {
					let j = t280.trailing_zeros() as usize;
					t280 &= t280 - 1;
					let t281 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 72u32, 8u32);
					t279[j] = t281;
				}
				t277 = core::mem::transmute::<[u32; 16], R<1>>(t279);
			} else {
				let t282 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 72u32, 8u32);
				t277 = splat(t282);
			}
			let t283: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
			let t284: R<1> = R([vmulq_u32(t272[0], t283[0])]);
			let t285: R<1> = R([vaddq_u32(t277[0], t284[0])]);
			let t286 = words1(t285);
			stj_u64(t228, x54, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t286[j] as usize * 1));
			let t287 = splat(x44);
			let t288: R<1> = R([vaddq_u32(t287[0], x63[0])]);
			let t289: R<1> = R([vaddq_u32(t288[0], x61_0[0])]);
			x67 = R([vbslq_u32(t228[0], t289[0], x67[0])]);
		}
		let t290 = (x48 as *mut u32).add(x30 as usize);
		if all(&t33) {
			vst1q_u32(t290.add(0), x67[0]);
		} else {
			stj_u32(t33, x67, |j| t290.add(j) as *mut u8);
		}
		let mut t291 = Z1;
		let t292: R<1> = R([vandq_u32(t33[0], x66[0])]);
		let t293: R<1> = R([vbicq_u32(t33[0], x66[0])]);
		{
			let t294 = splat(1u32);
			t291 = R([vbslq_u32(t292[0], t294[0], t291[0])]);
		}
		{
			let t295 = Z1;
			t291 = R([vbslq_u32(t293[0], t295[0], t291[0])]);
		}
		x73 = i7c10261a91c95018(l, lid0, t33, t291, x30, x31, shared);
		let mut t296 = Z1;
		let t297: R<1> = R([vandq_u32(t33[0], x66[0])]);
		let t298: R<1> = R([vbicq_u32(t33[0], x66[0])]);
		{
			t296 = R([vbslq_u32(t297[0], x60[0], t296[0])]);
		}
		{
			let t299 = Z1;
			t296 = R([vbslq_u32(t298[0], t299[0], t296[0])]);
		}
		x74 = i7c10261a91c95018(l, lid0, t33, t296, x30, x31, shared);
		i1524a186ede64168(l, lid0, t33);
		let t300 = Z1;
		let t301: R<1> = R([vceqq_u32(t36[0], t300[0])]);
		let t302: R<1> = R([vandq_u32(t33[0], t301[0])]);
		{
			let t303 = bits(&t302);
			let t304 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
			let t305 = core::mem::transmute::<R<1>, [u32; 16]>(x65);
			let t306 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
			let mut t307 = t303;
			while t307 != 0 {
				let j = t307.trailing_zeros() as usize;
				t307 &= t307 - 1;
				i3246a152ca54efa6(l, lid0, t18.as_ptr(), x44, t304[j], x73, t305[j], t306[j], x74);
			}
		}
		i1524a186ede64168(l, lid0, t33);
		let t308: R<1> = R([vcneq_u32(x53_28[0], t22[0])]);
		let t309: R<1> = R([vandq_u32(x53_24[0], t308[0])]);
		let t310: R<1> = R([vandq_u32(t33[0], t309[0])]);
		if any(&t310) {
			x75 = x55;
			let t311: R<1> = R([vmvnq_u32(x53_25[0])]);
			let t312: R<1> = R([vceqq_u32(x55[0], t22[0])]);
			let t313: R<1> = R([vandq_u32(t311[0], t312[0])]);
			let t314: R<1> = R([vandq_u32(t310[0], t313[0])]);
			if any(&t314) {
				let mut t315 = [[0u8; 32]; 16];
				let t316 = core::mem::transmute::<R<1>, [u32; 16]>(x53_0);
				let t317 = core::mem::transmute::<R<1>, [u32; 16]>(x53_4);
				let t318 = core::mem::transmute::<R<1>, [u32; 16]>(x53_8);
				let t319 = core::mem::transmute::<R<1>, [u32; 16]>(x53_12);
				let t320 = core::mem::transmute::<R<1>, [u32; 16]>(x53_16);
				let t321 = core::mem::transmute::<R<1>, [u32; 16]>(x53_20);
				let t322 = core::mem::transmute::<R<1>, [u32; 16]>(x53_24);
				let t323 = core::mem::transmute::<R<1>, [u32; 16]>(x53_25);
				let t324 = core::mem::transmute::<R<1>, [u32; 16]>(x53_26);
				let t325 = core::mem::transmute::<R<1>, [u32; 16]>(x53_28);
				for j in 0..16 { (t315[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t316[j]); (t315[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t317[j]); (t315[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t318[j]); (t315[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t319[j]); (t315[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t320[j]); (t315[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t321[j]); (t315[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t322[j] != 0); (t315[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t323[j] != 0); (t315[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t324[j] as u16); (t315[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t325[j]); }
				let t326: R<1>;
				let t327 = bits(&t314);
				if t327.count_ones() <= 2 {
					let t328 = core::mem::transmute::<R<2>, [u32; 32]>(x54);
					let mut t329 = [0u32; 16];
					let mut t330 = t327;
					while t330 != 0 {
						let j = t330.trailing_zeros() as usize;
						t330 &= t330 - 1;
						let t331: *const u8 = ((t315.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t332 = ib172f6812a015a7c(l, lid0, splat(u32::MAX), t18.as_ptr(), t331, (t328[16 + j] as u64) << 32 | t328[j] as u64);
						t329[j] = vgetq_lane_u32::<0>(t332[0]);
					}
					t326 = core::mem::transmute::<[u32; 16], R<1>>(t329);
				} else {
					t326 = iae6b1dc824336e7a(l, lid0, t314, t18.as_ptr(), t315.as_ptr() as *const u8, 0u32, x54);
				}
				x76 = t326;
				let t333: R<1> = R([vcneq_u32(x76[0], t22[0])]);
				let t334 = splat(x44);
				let t335: R<1> = R([vaddq_u32(t334[0], x63[0])]);
				let t336: R<1> = R([vaddq_u32(t335[0], x61_0[0])]);
				let t337: R<1> = R([vcltq_u32(x76[0], t336[0])]);
				let t338: R<1> = R([vandq_u32(t333[0], t337[0])]);
				let mut t339 = Z1;
				let t340: R<1> = R([vandq_u32(t314[0], t338[0])]);
				let t341: R<1> = R([vbicq_u32(t314[0], t338[0])]);
				{
					t339 = R([vbslq_u32(t340[0], x76[0], t339[0])]);
				}
				{
					t339 = R([vbslq_u32(t341[0], t300[0], t339[0])]);
				}
				x75 = R([vbslq_u32(t314[0], t339[0], x75[0])]);
			}
			let t342: R<1> = R([vbicq_u32(t310[0], t313[0])]);
			if any(&t342) {
				let t343: R<1> = R([vandq_u32(t342[0], x59[0])]);
				{
					x75 = R([vbslq_u32(t343[0], x67[0], x75[0])]);
				}
				let t344: R<1> = R([vbicq_u32(t342[0], x59[0])]);
				if any(&t344) {
					let t345: R<1> = R([vandq_u32(t344[0], x56[0])]);
					if any(&t345) {
						let t346 = ix_on(t345, x57);
						let t347 = x48 as *const u32;
						let mut t348 = Z1;
						let t349 = words1(t346);
						t348 = ldj_u32(|j| t347.add(t349[j] as usize) as *const u8);
						x75 = R([vbslq_u32(t345[0], t348[0], x75[0])]);
					}
				}
			}
			let t350 = words1(x53_28);
			stj_u32(t310, x75, |j| (x39 as *mut u8).add(t350[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t33);
		let t351: R<1> = R([vandq_u32(t33[0], live[0])]);
	}
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda4d72611322189(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i725ecab5b6fcc449(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `due_to_merge`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddfd646a184fd8e5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = 1u32;
	x5 = x1;
	't0: loop {
		if !(x5 != 4294967295u32) { break; }
		x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, x5);
		x7 = (x6.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_add((x6.wrapping_add(364usize) as *const u32).read_unaligned());
		if ((x3) <= ((x7).checked_div(2u32).unwrap_or(0))) {
			break 't0;
		}
		x3 = x3.wrapping_add(x7);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
		let t2 = i4ae5160894f9d0c6(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
	}
	res = x4;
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

/// `keys_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf15d465efeb3803(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 184] {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 184];
	let mut x2: u32 = 0;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: [u8; 184] = [0u8; 184];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = if564251c6af5ebfb(l, lid0, live, x0);
	x3 = 0i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
		x5 = i3b4fe6801cb6dab9(l, lid0, live, a0, x4, t0);
		x6 = x5 == x2;
		x7 = 0u32;
		loop {
			let mut t1: bool = x7 < x5;
			if t1 {
				t1 = x6;
			}
			if !t1 { break; }
			x6 = ((x1.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x7;
			let t2 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let mut t3: bool = x3;
		if !t3 {
			t3 = x6;
		}
		x3 = t3;
		let t4 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(4usize).wrapping_add((t4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x5);
		let t5 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t6: bool = x2 <= 8u32;
	if t6 {
		t6 = !x3;
	}
	if t6 {
		x8 = 0u32;
		loop {
			if !(x8 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x8);
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(4usize).wrapping_add((t8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 184]).read_unaligned();
	return res;
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfd86ade5b283bab(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			x29 = 0u32;
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t7 = t8;
					}
					let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							idc2664276807d1d5(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<1>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 16];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = i7bd9a5348e8ba054(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					x32 = t16;
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t27: R<1> = R([vbicq_u32(live[0], x32[0])]);
					{
						let t28 = splat(1u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						t25 = R([vbslq_u32(t27[0], t2[0], t25[0])]);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t25)[j]);
					}
					let t30: R<1> = R([vandq_u32(x32[0], live[0])]);
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z1;
					let t32: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t33: R<1> = R([vbicq_u32(live[0], x32[0])]);
					if any(&t32) {
						let t34: R<1>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 16];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i4fd2d5e24407182c(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i4fd2d5e24407182c(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
					}
					{
						t31 = R([vbslq_u32(t33[0], t2[0], t31[0])]);
					}
					let t48 = bits(&live);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						idc2664276807d1d5(l, lid0, x30, ph, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `k0_relation`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie02aec823c176032(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = ic3c26158f8217b46(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t3[0], x1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t4 = splat(3u32);
			res = R([vbslq_u32(t3[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
			t3 = R([vandq_u32(t3[0], live[0])]);
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = R([vandq_u32(t3[0], t5[0])]);
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = idda4d72611322189(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t6[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `docs_seal`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0cbc76e7f5bb6b6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>, x4: R<1>, x5: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x3)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x4)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x5))));
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie14584c07bfa1e46(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i813a623bcc97a3af(l, lid0, live, x0, x1, x2, x3);
	let t1: u32;
	if ((t0) > (1u32)) {
		t1 = x3.wrapping_add(1u32);
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1a1279b2472db22(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ibc0f83fbf40f588c(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = i802454d4e888592b(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[16 + j] = (t22 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t23 = splat(5u32);
			t15 = i2d573bf9f58babea(l, lid0, live, t14, x3, t23);
		}
		let t24: R<1> = R([t15[0]]);
		x4 = R([vaddq_u32(t7[0], t24[0])]);
		let t25 = ix_on(live, t4);
		let t26 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 64);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t31 = [0u32; 32];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], 3u32);
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[16 + j] = (t34 >> 32) as u32;
			}
			t27 = core::mem::transmute::<[u32; 32], R<2>>(t31);
		} else {
			let t35 = splat(3u32);
			t27 = i2d573bf9f58babea(l, lid0, live, t26, x3, t35);
		}
		x5 = R([t27[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t36 = live;
		loop {
			let t37: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t36 = R([vandq_u32(t36[0], t37[0])]);
			if !any(&t36) { break; }
			let t38: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t38[0], vdupq_n_s32(-1))]);
			let t39 = ix_on(t36, t4);
			let t40 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t39, 64);
			i47a8718c68ee52dc(l, lid0, t36, t40, 1u32);
			let t41 = ix_on(t36, t4);
			let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 64);
			let t43: R<2>;
			let t44 = bits(&t36);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
				let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t47 = [0u32; 32];
				let mut t48 = t44;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t45[16 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, t46[j], 1u32);
					let t50: u64 = t49 as u64;
					t47[j] = t50 as u32;
					t47[16 + j] = (t50 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 32], R<2>>(t47);
			} else {
				let t51 = splat(1u32);
				t43 = i2d573bf9f58babea(l, lid0, t36, t42, x8, t51);
			}
			let t52: R<1> = R([t43[0]]);
			let t53: R<1> = R([vcltq_u32(t52[0], x2[0])]);
			let t54: R<1> = R([vandq_u32(t36[0], t53[0])]);
			{
				let t55 = splat(1u32);
				let t56: R<1> = R([vaddq_u32(x8[0], t55[0])]);
				x6 = R([vbslq_u32(t54[0], t56[0], x6[0])]);
			}
			let t57: R<1> = R([vbicq_u32(t36[0], t53[0])]);
			{
				x7 = R([vbslq_u32(t57[0], x8[0], x7[0])]);
			}
		}
		let t58: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t59: R<1> = R([vcltq_u32(x6[0], t58[0])]);
		let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
		let mut t61: R<1> = t59;
		if any(&t60) {
			let t62 = ix_on(t60, t4);
			let t63 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t62, 64);
			let t64: R<2>;
			let t65 = bits(&t60);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t63);
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t68 = [0u32; 32];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 1u32);
					let t71: u64 = t70 as u64;
					t68[j] = t71 as u32;
					t68[16 + j] = (t71 >> 32) as u32;
				}
				t64 = core::mem::transmute::<[u32; 32], R<2>>(t68);
			} else {
				let t72 = splat(1u32);
				t64 = i2d573bf9f58babea(l, lid0, t60, t63, x6, t72);
			}
			let t73: R<1> = R([t64[0]]);
			let t74: R<1> = R([vceqq_u32(t73[0], x2[0])]);
			t61 = R([vbslq_u32(t60[0], t74[0], t61[0])]);
		}
		res = R([vbslq_u32(live[0], t61[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_seal_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1bc4f68dccf4edd(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = iee400b70c567fe29(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i0aa8d24318f1973d(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = if9cb0dc09e4ef856(l, lid0, live, t14.as_ptr());
		if !(t15) {
			ic851767aa300618c(l, lid0, live, t12.as_ptr(), x35);
		}
		i65b7b51d23de6e0f(l, lid0, live, t12.as_ptr(), t14.as_ptr(), x35, 0u64 as u64 as usize as *const u8);
		let t16 = if9cb0dc09e4ef856(l, lid0, live, t14.as_ptr());
		if t16 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t14.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie25c15c8f4d8ca93(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i5802e7b0d3e1ca53(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `consolidate_sort_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie26579edbc598bf6(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x34_16 = Z1;
	let mut x34_0 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = ib9cf6635cc776d49(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i10ec81a4ee76e698(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t14);
		let t22 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t21, 208);
		let t23 = i73efc3a774693fb5(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t22, x32);
		let t24 = splat(4u32);
		let t25: R<1> = R([vmulq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vaddq_u32(x34_16[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = x34_0 + cat_w(t27, Z1);
		sta_u32(t28, live, t1);
	}
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ce9d5c0b08a4d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2fe55cbdacebfad(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i4f2d2268e0a6da64(l, lid0, live, x0, &mut (*x1), x2, 0u32, x3);
	return res;
}

/// `phase_ixmarks`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ff8216660745e1(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a4: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0).unwrap_or(0);
	x6 = x4.checked_rem(a0).unwrap_or(0);
	x7 = ib3d2cb72f158fd81(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = icee69bb5ece9cecd(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	x9 = (a1.wrapping_add((a2.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u64).read_unaligned();
	let t1 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	x10 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul((x9 as u32) & a3.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	x11 = (x9.wrapping_shr(32u64 as u32) as u32) & (!1u32);
	x12 = x6;
	't2: loop {
		let mut t3: bool = x12 > x10;
		if t3 {
			t3 = x12.wrapping_add(8u32) > x6;
		}
		if !t3 { break; }
		't4: {
			x13 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a0).wrapping_add(x12).wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
			if ((((((((a1.wrapping_add((((a2).wrapping_add((8u32).wrapping_mul(x13))) as u64) as usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32)) & (!(1u32)))) != (x11)) {
				break 't4;
			}
			let t5: u32 = (x2.wrapping_add(4usize).wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t6 = i669f8654ee9ee0bf(l, lid0, splat(u32::MAX), x0, a4, x13.checked_rem(a0).unwrap_or(0), x8.checked_rem(a0).unwrap_or(0), x2.wrapping_add(24usize).wrapping_add((x5 as u64).wrapping_mul(32u64) as usize), t5);
			if t6 {
				let t7 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(48u32), 4u32);
				(x0.wrapping_add((t7.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((t7.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned() | 1u32);
			}
			break 't2;
		}
		let t8 = x12;
		x12 = x12.wrapping_sub(1u32);
	}
}


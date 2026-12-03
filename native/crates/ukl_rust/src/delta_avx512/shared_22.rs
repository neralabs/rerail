//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `blk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifefda53e15e689ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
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
	let t1 = i4980fabf12b12467(l, lid0, live, t0, x1);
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
		let t11: R<2>;
		if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
			t11 = splat64(0u64);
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
				let t20: R<2>;
				if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					t20 = splat64(0u64);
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
						let t29: R<2>;
						if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
							t29 = splat64(0u64);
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
								let t38: R<2>;
								if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
									t38 = splat64(0u64);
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
										let t47: R<2>;
										if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
											t47 = splat64(0u64);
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
												let t56: R<2>;
												if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
													t56 = splat64(0u64);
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
														let t65: R<2>;
														if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
															t65 = splat64(0u64);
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
																let t74: R<2>;
																if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																	t74 = splat64(0u64);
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
																		let t83: R<2>;
																		if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																			t83 = splat64(0u64);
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
																				let t92: R<2>;
																				if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																					t92 = splat64(0u64);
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
																						let t101: R<2>;
																						if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																							t101 = splat64(0u64);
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
																								let t110: R<2>;
																								if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																									t110 = splat64(0u64);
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
																										let t119: R<2>;
																										if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																											t119 = splat64(0u64);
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
																												let t128: R<2>;
																												if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																													t128 = splat64(0u64);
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
																														let t137: R<2>;
																														if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																															t137 = splat64(0u64);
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
																																let t146: R<2>;
																																if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																	t146 = splat64(0u64);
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
																																		let t155: R<2>;
																																		if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																			t155 = splat64(0u64);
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
																																				let t164: R<2>;
																																				if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																					t164 = splat64(0u64);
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
																																						let t173: R<2>;
																																						if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																							t173 = splat64(0u64);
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
																																							t173 = t178;
																																						}
																																						t169 = R(core::array::from_fn(|r| vbslq_u32(t171[0], t173[r], t169[r])));
																																					}
																																					t164 = t169;
																																				}
																																				t160 = R(core::array::from_fn(|r| vbslq_u32(t162[0], t164[r], t160[r])));
																																			}
																																			t155 = t160;
																																		}
																																		t151 = R(core::array::from_fn(|r| vbslq_u32(t153[0], t155[r], t151[r])));
																																	}
																																	t146 = t151;
																																}
																																t142 = R(core::array::from_fn(|r| vbslq_u32(t144[0], t146[r], t142[r])));
																															}
																															t137 = t142;
																														}
																														t133 = R(core::array::from_fn(|r| vbslq_u32(t135[0], t137[r], t133[r])));
																													}
																													t128 = t133;
																												}
																												t124 = R(core::array::from_fn(|r| vbslq_u32(t126[0], t128[r], t124[r])));
																											}
																											t119 = t124;
																										}
																										t115 = R(core::array::from_fn(|r| vbslq_u32(t117[0], t119[r], t115[r])));
																									}
																									t110 = t115;
																								}
																								t106 = R(core::array::from_fn(|r| vbslq_u32(t108[0], t110[r], t106[r])));
																							}
																							t101 = t106;
																						}
																						t97 = R(core::array::from_fn(|r| vbslq_u32(t99[0], t101[r], t97[r])));
																					}
																					t92 = t97;
																				}
																				t88 = R(core::array::from_fn(|r| vbslq_u32(t90[0], t92[r], t88[r])));
																			}
																			t83 = t88;
																		}
																		t79 = R(core::array::from_fn(|r| vbslq_u32(t81[0], t83[r], t79[r])));
																	}
																	t74 = t79;
																}
																t70 = R(core::array::from_fn(|r| vbslq_u32(t72[0], t74[r], t70[r])));
															}
															t65 = t70;
														}
														t61 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t65[r], t61[r])));
													}
													t56 = t61;
												}
												t52 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t56[r], t52[r])));
											}
											t47 = t52;
										}
										t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t47[r], t43[r])));
									}
									t38 = t43;
								}
								t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
							}
							t29 = t34;
						}
						t25 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t29[r], t25[r])));
					}
					t20 = t25;
				}
				t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t20[r], t16[r])));
			}
			t11 = t16;
		}
		t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t7[r])));
	}
	let t184: R<1> = R([x2[0]]);
	let t185: R<1> = R([t184[0]]);
	res = t7 + cat_w(t185, Z1);
	return res;
}

/// `src_place_pass`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff3faa25481d5491(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t1: R<1> = R([vaddq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x3 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = i6e8660c6bbb14cc9(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `sk_label_slot`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff4c754c44077276(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t1: R<1> = R([t0[0]]);
	let t2 = splat(x2);
	x3 = R([vandq_u32(t1[0], t2[0])]);
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut x1_j: i64 = ((t6[16 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words1(x3);
				t9[j] = x3_j as u32;
				x3 = regs1(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13 = ix_on(t3, x3);
		let t14 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t13, 16);
		let t15 = ne64(t14, x1);
		let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
		t3 = R([vandq_u32(t3[0], t16[0])]);
		if !any(&t3) { break; }
		let t17 = splat(1u32);
		let t18: R<1> = R([vaddq_u32(x3[0], t17[0])]);
		let t19 = splat(x2);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		x3 = R([vbslq_u32(t3[0], t20[0], x3[0])]);
	}
	res = x3;
	return res;
}

/// `stat_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff5b739eb61316d8(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 24u32.wrapping_mul(x0.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32));
	return res;
}

/// `ukl_mask64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff8cac079a8055fb(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd37ad917144a38(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: *const u8 = core::ptr::null();
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: bool = false;
	let mut x56: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let [mut x41, mut x50, mut x51, mut x57, mut x58, mut x61, mut x62, mut x63, mut x64, mut x67, mut x70, mut x71, mut x72, mut x65_0, mut x66_0, mut x65_4, mut x66_4] = [Z1; 17];
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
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
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x37.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x38 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x42 = 0u32;
		't16: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t17 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = id0760d95519e7ff2(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
		x44 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x43);
		x45 = i6874341529fc457a(l, lid0, splat(u32::MAX), x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t18 = iota(x49);
			let t19 = splat(x44);
			let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
			let mut t21: R<1> = t20;
			if any(&t20) {
				let t22: R<2>;
				let t23 = bits(&t20);
				if t23.count_ones() <= 2 {
					let mut t24 = [0u32; 32];
					let mut t25 = t23;
					while t25 != 0 {
						let j = t25.trailing_zeros() as usize;
						t25 &= t25 - 1;
						let t26 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t27: u64 = t26 as u64;
						t24[j] = t27 as u32;
						t24[16 + j] = (t27 >> 32) as u32;
					}
					t22 = core::mem::transmute::<[u32; 32], R<2>>(t24);
				} else {
					t22 = iad27f547e8f12d89(l, lid0, t20, x43, t18);
				}
				let t28: R<1> = R([t22[0]]);
				let t29: R<1>;
				let t30 = bits(&t20);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t31[j]);
						t32[j] = t34;
					}
					t29 = core::mem::transmute::<[u32; 16], R<1>>(t32);
				} else {
					t29 = ie753be31fd6aa15a(l, lid0, t20, x38, t28);
				}
				let t35 = splat(4294967295u32);
				let t36: R<1> = R([vceqq_u32(t29[0], t35[0])]);
				t21 = R([vbslq_u32(t20[0], t36[0], t21[0])]);
			}
			x50 = t21;
			let mut t37 = Z1;
			let t38: R<1> = R([vmvnq_u32(x50[0])]);
			{
				let t39 = splat(1u32);
				t37 = R([vbslq_u32(x50[0], t39[0], t37[0])]);
			}
			{
				let t40 = Z1;
				t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
			}
			let t41 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), t37, x30, x31, arg29);
			x47 = x47.wrapping_add(t41);
			x48 = x48.wrapping_add(x31);
		}
		let t42 = splat(x47);
		x47 = i746938c2b4126d0b(l, lid0, splat(u32::MAX), t42, x30, arg29);
		let t43 = Z1;
		x51 = t43;
		if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		} else {
			let t44 = iota(x30);
			let t45: R<1> = R([vceqq_u32(t44[0], t43[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			{
				let t47: R<1>;
				let t48 = bits(&t46);
				let mut t49 = [0u32; 16];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = if4a789fdf7d52a3e(l, lid0, x38, x47);
					t49[j] = t51;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t49);
				x51 = R([vbslq_u32(t46[0], t47[0], x51[0])]);
			}
		}
		x52 = i746938c2b4126d0b(l, lid0, splat(u32::MAX), x51, x30, arg29);
		x53 = i882a268fddb8d7ab(l, lid0, splat(u32::MAX), x38, x47);
		let t52 = icdebbcf750390b4c(l, lid0, splat(u32::MAX), x38);
		let t53: u32;
		if ((x53) != (t52)) {
			t53 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t53 = 0u32;
		}
		x54 = t53;
		let t54: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = i13d2d51d43a9d28e(l, lid0, splat(u32::MAX), arg5, 12u32, t54);
		let t55: u32;
		if x55 {
			t55 = 1u32;
		} else {
			t55 = 0u32;
		}
		let t56 = splat(t55);
		let t57 = i6a5b022cd7a27031(l, lid0, splat(u32::MAX), t56, x30, x31, arg29);
		let t58 = splat(t57);
		let t59 = i746938c2b4126d0b(l, lid0, splat(u32::MAX), t58, x30, arg29);
		if ((t59) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			iaeacf93e43525826(l, lid0, splat(u32::MAX), x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t43;
		x58 = t43;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t43;
			let t60 = splat(4294967295u32);
			x62 = t60;
			x63 = t43;
			if (((x60) as u64 + 15) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 15) < ((x44) as u64) {
				let t61 = iota(x60);
				let t62 = iad27f547e8f12d89(l, lid0, splat(u32::MAX), x43, t61);
				x61 = R([t62[0]]);
				x62 = ie753be31fd6aa15a(l, lid0, splat(u32::MAX), x38, x61);
				let t63: R<1>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
					let t64 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t63 = R(core::array::from_fn(|r| vld1q_u32((t64 as *const u32).add(16 * r))));
				} else {
					let mut t65 = Z1;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
						let t66 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t67 = (4u32 as usize) * 1;
						t65 = ldj_u32(|j| t66.add(j * t67) as *const u8);
					} else {
						let t68: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						t65 = ld_u32(x37 as *const u8, t68, 1);
					}
					t63 = t65;
				}
				x63 = t63;
			} else {
				let t69 = iota(x60);
				let t70 = splat(x44);
				let t71: R<1> = R([vcltq_u32(t69[0], t70[0])]);
				let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
				if any(&t72) {
					let t73: R<2>;
					let t74 = bits(&t72);
					if t74.count_ones() <= 2 {
						let mut t75 = [0u32; 32];
						let mut t76 = t74;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[16 + j] = (t78 >> 32) as u32;
						}
						t73 = core::mem::transmute::<[u32; 32], R<2>>(t75);
					} else {
						t73 = iad27f547e8f12d89(l, lid0, t72, x43, t69);
					}
					let t79: R<1> = R([t73[0]]);
					x61 = R([vbslq_u32(t72[0], t79[0], x61[0])]);
					let t80: R<1>;
					let t81 = bits(&t72);
					if t81.count_ones() <= 2 {
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
						let mut t83 = [0u32; 16];
						let mut t84 = t81;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t82[j]);
							t83[j] = t85;
						}
						t80 = core::mem::transmute::<[u32; 16], R<1>>(t83);
					} else {
						t80 = ie753be31fd6aa15a(l, lid0, t72, x38, x61);
					}
					x62 = R([vbslq_u32(t72[0], t80[0], x62[0])]);
					let t86: R<1>;
					if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
						let t87 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						t86 = R(core::array::from_fn(|r| vld1q_u32((t87 as *const u32).add(16 * r))));
					} else {
						let mut t88 = Z1;
						if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
							let t89 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
							let t90 = (4u32 as usize) * 1;
							t88 = ldj_u32(|j| t89.add(j * t90) as *const u8);
						} else {
							let t91: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
							let t92 = ix_on(t72, t91);
							t88 = ld_u32(x37 as *const u8, t92, 1);
						}
						t86 = t88;
					}
					x63 = R([vbslq_u32(t72[0], t86[0], x63[0])]);
				}
			}
			let t93: R<1> = R([vceqq_u32(x62[0], t60[0])]);
			let t94 = iota(x60);
			let t95 = splat(x44);
			let t96: R<1> = R([vcltq_u32(t94[0], t95[0])]);
			x64 = R([vandq_u32(t96[0], t93[0])]);
			let mut t97 = Z1;
			let t98: R<1> = R([vmvnq_u32(x64[0])]);
			{
				let t99 = splat(1u32);
				t97 = R([vbslq_u32(x64[0], t99[0], t97[0])]);
			}
			{
				t97 = R([vbslq_u32(t98[0], t43[0], t97[0])]);
			}
			let t100 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), t97, x30, x31, arg29);
			let t101 = iota(0u32);
			x65_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t101, 8);
			x65_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t102 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), x63, x30, x31, arg29);
			x66_0 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t101, 8);
			x66_4 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t103 = splat(x52);
			let t104: R<1> = R([vcltq_u32(x58[0], t103[0])]);
			let mut t105 = Z1;
			let t106: R<1> = R([vmvnq_u32(t104[0])]);
			{
				let t107 = splat(x52);
				let t108: R<1> = R([vsubq_u32(t107[0], x58[0])]);
				let t109: R<1> = R([vcltq_u32(t108[0], x65_4[0])]);
				let mut t110 = Z1;
				let t111: R<1> = R([vandq_u32(t104[0], t109[0])]);
				let t112: R<1> = R([vbicq_u32(t104[0], t109[0])]);
				{
					let t113 = splat(x52);
					let t114: R<1> = R([vsubq_u32(t113[0], x58[0])]);
					t110 = R([vbslq_u32(t111[0], t114[0], t110[0])]);
				}
				{
					t110 = R([vbslq_u32(t112[0], x65_4[0], t110[0])]);
				}
				t105 = R([vbslq_u32(t104[0], t110[0], t105[0])]);
			}
			{
				t105 = R([vbslq_u32(t106[0], t43[0], t105[0])]);
			}
			x67 = t105;
			if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
			} else {
				let t115 = iota(x30);
				let t116: R<1> = R([vceqq_u32(t115[0], t43[0])]);
				let t117: R<1> = R([vandq_u32(live[0], t116[0])]);
				{
					x68 = 0u32;
					let mut t118 = t117;
					loop {
						let t119 = splat(x68);
						let t120: R<1> = R([vcltq_u32(t119[0], x67[0])]);
						t118 = R([vandq_u32(t118[0], t120[0])]);
						if !any(&t118) { break; }
						x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t118) { (arg29_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
						if any(&t118) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t121: R<1> = R([vandq_u32(t118[0], live[0])]);
						let t122 = x68;
						x68 = x68.wrapping_add(1u32);
					}
				}
			}
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			if (((x60) as u64 + 15) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 15) < ((x44) as u64) {
				x70 = R([vaddq_u32(x58[0], x65_0[0])]);
				let t123: R<1> = R([vcneq_u32(x62[0], t60[0])]);
				let mut t124 = Z1;
				let t125: R<1> = R([vmvnq_u32(t123[0])]);
				{
					t124 = R([vbslq_u32(t123[0], x62[0], t124[0])]);
				}
				if any(&t125) {
					let t126 = splat(x52);
					let t127: R<1> = R([vcltq_u32(x70[0], t126[0])]);
					let mut t128 = Z1;
					let t129: R<1> = R([vandq_u32(t125[0], t127[0])]);
					let t130: R<1> = R([vbicq_u32(t125[0], t127[0])]);
					if any(&t129) {
						let t131 = splat(1u32);
						let t132: R<1> = R([vaddq_u32(t131[0], x65_0[0])]);
						let t133 = ix_on(t129, t132);
						let t134 = arg29_x28 as *const u32;
						let mut t135 = Z1;
						let t136 = words1(t133);
						t135 = ldj_u32(|j| t134.add(t136[j] as usize) as *const u8);
						t128 = R([vbslq_u32(t129[0], t135[0], t128[0])]);
					}
					{
						let t137 = splat(x52);
						let t138: R<1> = R([vsubq_u32(x70[0], t137[0])]);
						let t139 = splat(x46);
						let t140: R<1> = R([vmulq_u32(t138[0], t139[0])]);
						let t141 = splat(x56);
						let t142: R<1> = R([vaddq_u32(t141[0], t140[0])]);
						t128 = R([vbslq_u32(t130[0], t142[0], t128[0])]);
					}
					t124 = R([vbslq_u32(t125[0], t128[0], t124[0])]);
				}
				x71 = t124;
				x72 = R([vaddq_u32(x57[0], x66_0[0])]);
				let t143 = splat(4u32);
				let t144: R<1> = R([vaddq_u32(x71[0], t143[0])]);
				let t145 = words1(t144);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t145[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t146 = splat(0u16 as u32);
					let t147 = words1(x71);
					stjf_u16(t146, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t147[j] as usize * 1));
					let t148 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t149 = splat(24u32);
				let t150: R<1> = R([vaddq_u32(x71[0], t149[0])]);
				let t151 = splat(8u32);
				let t152 = words1(t150);
				stjf_u32(t151, |j| (x38 as *mut u8).add(t152[j] as usize * 1));
				let t153 = splat(28u32);
				let t154: R<1> = R([vaddq_u32(x71[0], t153[0])]);
				let t155 = words1(t154);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t155[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t156: R<1> = R([vaddq_u32(x72[0], x63[0])]);
					let t157 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x37, x44, x45, t156, x74);
					let t158 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x37, x44, x45, x72, x74);
					let t159: R<1> = R([vsubq_u32(t157[0], t158[0])]);
					let t160 = splat(32u32);
					let t161: R<1> = R([vaddq_u32(x71[0], t160[0])]);
					let t162 = splat(4u32.wrapping_mul(x74));
					let t163: R<1> = R([vaddq_u32(t161[0], t162[0])]);
					let t164 = words1(t163);
					stjf_u32(t159, |j| (x38 as *mut u8).add(t164[j] as usize * 1));
					let t165 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t166 = words1(x71);
				stjf_u32(x61, |j| (x38 as *mut u8).add(t166[j] as usize * 1));
				if any(&x64) {
					i05da7e2a2e2a47e3(l, lid0, x64, x38, x71);
				}
			} else {
				let t167 = splat(x44);
				let t168: R<1> = R([vcltq_u32(t94[0], t167[0])]);
				let t169: R<1> = R([vandq_u32(live[0], t168[0])]);
				if any(&t169) {
					x70 = R([vaddq_u32(x58[0], x65_0[0])]);
					let t170: R<1> = R([vcneq_u32(x62[0], t60[0])]);
					let mut t171 = Z1;
					let t172: R<1> = R([vandq_u32(t169[0], t170[0])]);
					let t173: R<1> = R([vbicq_u32(t169[0], t170[0])]);
					{
						t171 = R([vbslq_u32(t172[0], x62[0], t171[0])]);
					}
					if any(&t173) {
						let t174 = splat(x52);
						let t175: R<1> = R([vcltq_u32(x70[0], t174[0])]);
						let mut t176 = Z1;
						let t177: R<1> = R([vandq_u32(t173[0], t175[0])]);
						let t178: R<1> = R([vbicq_u32(t173[0], t175[0])]);
						if any(&t177) {
							let t179 = splat(1u32);
							let t180: R<1> = R([vaddq_u32(t179[0], x65_0[0])]);
							let t181 = ix_on(t177, t180);
							let t182 = arg29_x28 as *const u32;
							let mut t183 = Z1;
							let t184 = words1(t181);
							t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
							t176 = R([vbslq_u32(t177[0], t183[0], t176[0])]);
						}
						{
							let t185 = splat(x52);
							let t186: R<1> = R([vsubq_u32(x70[0], t185[0])]);
							let t187 = splat(x46);
							let t188: R<1> = R([vmulq_u32(t186[0], t187[0])]);
							let t189 = splat(x56);
							let t190: R<1> = R([vaddq_u32(t189[0], t188[0])]);
							t176 = R([vbslq_u32(t178[0], t190[0], t176[0])]);
						}
						t171 = R([vbslq_u32(t173[0], t176[0], t171[0])]);
					}
					x71 = t171;
					x72 = R([vaddq_u32(x57[0], x66_0[0])]);
					let t191 = splat(4u32);
					let t192: R<1> = R([vaddq_u32(x71[0], t191[0])]);
					let t193 = words1(t192);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t193[j] as usize * 1));
					x73 = 0u32;
					loop {
						if !(x73 < 4u32) { break; }
						let t194 = splat(0u16 as u32);
						let t195 = words1(x71);
						stj_u16(t169, t194, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t195[j] as usize * 1));
						let t196 = x73;
						x73 = x73.wrapping_add(1u32);
					}
					let t197 = splat(24u32);
					let t198: R<1> = R([vaddq_u32(x71[0], t197[0])]);
					let t199 = splat(8u32);
					let t200 = words1(t198);
					stj_u32(t169, t199, |j| (x38 as *mut u8).add(t200[j] as usize * 1));
					let t201 = splat(28u32);
					let t202: R<1> = R([vaddq_u32(x71[0], t201[0])]);
					let t203 = words1(t202);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t203[j] as usize * 1));
					x74 = 0u32;
					loop {
						if !(x74 < 8u32) { break; }
						let t204: R<1> = R([vaddq_u32(x72[0], x63[0])]);
						let t205: R<1>;
						let t206 = bits(&t169);
						if t206.count_ones() <= 2 {
							let t207 = core::mem::transmute::<R<1>, [u32; 16]>(t204);
							let mut t208 = [0u32; 16];
							let mut t209 = t206;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t207[j], x74);
								t208[j] = t210;
							}
							t205 = core::mem::transmute::<[u32; 16], R<1>>(t208);
						} else {
							t205 = i62bb23e3987d8d8f(l, lid0, t169, x37, x44, x45, t204, x74);
						}
						let t211: R<1>;
						let t212 = bits(&t169);
						if t212.count_ones() <= 2 {
							let t213 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
							let mut t214 = [0u32; 16];
							let mut t215 = t212;
							while t215 != 0 {
								let j = t215.trailing_zeros() as usize;
								t215 &= t215 - 1;
								let t216 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t213[j], x74);
								t214[j] = t216;
							}
							t211 = core::mem::transmute::<[u32; 16], R<1>>(t214);
						} else {
							t211 = i62bb23e3987d8d8f(l, lid0, t169, x37, x44, x45, x72, x74);
						}
						let t217: R<1> = R([vsubq_u32(t205[0], t211[0])]);
						let t218 = splat(32u32);
						let t219: R<1> = R([vaddq_u32(x71[0], t218[0])]);
						let t220 = splat(4u32.wrapping_mul(x74));
						let t221: R<1> = R([vaddq_u32(t219[0], t220[0])]);
						let t222 = words1(t221);
						stj_u32(t169, t217, |j| (x38 as *mut u8).add(t222[j] as usize * 1));
						let t223 = x74;
						x74 = x74.wrapping_add(1u32);
					}
					let t224 = words1(x71);
					stj_u32(t169, x61, |j| (x38 as *mut u8).add(t224[j] as usize * 1));
					let t225: R<1> = R([vandq_u32(t169[0], x64[0])]);
					if any(&t225) {
						i05da7e2a2e2a47e3(l, lid0, t225, x38, x71);
					}
				}
			}
			x58 = R([vaddq_u32(x58[0], x65_4[0])]);
			x57 = R([vaddq_u32(x57[0], x66_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x59 = x59.wrapping_add(x31);
		}
		if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		} else {
			let t226 = iota(x30);
			let t227: R<1> = R([vceqq_u32(t226[0], t43[0])]);
			let t228: R<1> = R([vandq_u32(live[0], t227[0])]);
			{
				if any(&t228) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
				if ((x47) > (x52)) {
					if any(&t228) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t229 = iota(x30);
		let t230 = Z1;
		let t231: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t232: R<1> = R([vandq_u32(live[0], t231[0])]);
		if any(&t232) {
			x40 = 0u32;
			let mut t233 = t232;
			loop {
				let t234: R<1>;
				let t235 = bits(&t233);
				let mut t236 = [0u32; 16];
				let mut t237 = t235;
				while t237 != 0 {
					let j = t237.trailing_zeros() as usize;
					t237 &= t237 - 1;
					let t238 = i2f8ba3661375c634(l, lid0, x39);
					t236[j] = t238;
				}
				t234 = core::mem::transmute::<[u32; 16], R<1>>(t236);
				let t239 = splat(x40);
				let t240: R<1> = R([vcltq_u32(t239[0], t234[0])]);
				t233 = R([vandq_u32(t233[0], t240[0])]);
				if !any(&t233) { break; }
				let mut t241 = Z1;
				let t242: R<2>;
				let t243 = bits(&t233);
				let mut t244 = [0u32; 32];
				let mut t245 = t243;
				while t245 != 0 {
					let j = t245.trailing_zeros() as usize;
					t245 &= t245 - 1;
					let t246 = ic7474d6b40a5db1b(l, lid0, x39, x40);
					let t247: u64 = t246 as u64;
					t244[j] = t247 as u32;
					t244[16 + j] = (t247 >> 32) as u32;
				}
				t242 = core::mem::transmute::<[u32; 32], R<2>>(t244);
				let t248: R<1> = R([t242[0]]);
				let t249: R<1>;
				let t250 = bits(&t233);
				let t251 = core::mem::transmute::<R<1>, [u32; 16]>(t248);
				let mut t252 = [0u32; 16];
				let mut t253 = t250;
				while t253 != 0 {
					let j = t253.trailing_zeros() as usize;
					t253 &= t253 - 1;
					let t254 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x38, t251[j]);
					t252[j] = t254;
				}
				t249 = core::mem::transmute::<[u32; 16], R<1>>(t252);
				x41 = t249;
				let t255 = splat(4294967295u32);
				let t256: R<1> = R([vceqq_u32(x41[0], t255[0])]);
				let t257: R<1> = R([vandq_u32(t233[0], t256[0])]);
				if any(&t257) {
					t241 = R([vorrq_u32(t241[0], t257[0])]);
				}
				let t258: R<1> = R([vbicq_u32(vandq_u32(t233[0], live[0]), t241[0])]);
				if any(&t258) {
					let t259 = words1(x41);
					stj_u32(t258, t255, |j| (x38 as *mut u8).add(t259[j] as usize * 1));
					let t260 = splat(8u32);
					let t261: R<1> = R([vaddq_u32(x41[0], t260[0])]);
					let t262 = splat((x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t263 = words1(t261);
					stj_u32(t258, t262, |j| (x38 as *mut u8).add(t263[j] as usize * 1));
					let t264 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
					let t265 = bits(&t258);
					if t265 != 0 { let j = 31 - t265.leading_zeros() as usize; (x38.wrapping_add(376usize) as *mut u64).write_unaligned((t264[j] as usize).wrapping_mul(1) as u64); }
				}
				let t266: R<1> = R([vandq_u32(t233[0], live[0])]);
				let t267 = x40;
				x40 = x40.wrapping_add(1u32);
			}
		}
		i1524a186ede64168(l, lid0, live);
		x42 = 0u32;
		't268: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t269 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = id0760d95519e7ff2(l, lid0, live, t0.as_ptr(), arg2);
		x44 = iedeb8262966b3b5c(l, lid0, live, x43);
		x45 = i6874341529fc457a(l, lid0, live, x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t270 = iota(x49);
			let t271 = splat(x44);
			let t272: R<1> = R([vcltq_u32(t270[0], t271[0])]);
			let t273: R<1> = R([vandq_u32(live[0], t272[0])]);
			let mut t274: R<1> = t272;
			if any(&t273) {
				let t275: R<2>;
				let t276 = bits(&t273);
				if t276.count_ones() <= 2 {
					let mut t277 = [0u32; 32];
					let mut t278 = t276;
					while t278 != 0 {
						let j = t278.trailing_zeros() as usize;
						t278 &= t278 - 1;
						let t279 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t280: u64 = t279 as u64;
						t277[j] = t280 as u32;
						t277[16 + j] = (t280 >> 32) as u32;
					}
					t275 = core::mem::transmute::<[u32; 32], R<2>>(t277);
				} else {
					t275 = iad27f547e8f12d89(l, lid0, t273, x43, t270);
				}
				let t281: R<1> = R([t275[0]]);
				let t282: R<1>;
				let t283 = bits(&t273);
				if t283.count_ones() <= 2 {
					let t284 = core::mem::transmute::<R<1>, [u32; 16]>(t281);
					let mut t285 = [0u32; 16];
					let mut t286 = t283;
					while t286 != 0 {
						let j = t286.trailing_zeros() as usize;
						t286 &= t286 - 1;
						let t287 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t284[j]);
						t285[j] = t287;
					}
					t282 = core::mem::transmute::<[u32; 16], R<1>>(t285);
				} else {
					t282 = ie753be31fd6aa15a(l, lid0, t273, x38, t281);
				}
				let t288 = splat(4294967295u32);
				let t289: R<1> = R([vceqq_u32(t282[0], t288[0])]);
				t274 = R([vbslq_u32(t273[0], t289[0], t274[0])]);
			}
			x50 = t274;
			let mut t290 = Z1;
			let t291: R<1> = R([vandq_u32(live[0], x50[0])]);
			let t292: R<1> = R([vbicq_u32(live[0], x50[0])]);
			{
				let t293 = splat(1u32);
				t290 = R([vbslq_u32(t291[0], t293[0], t290[0])]);
			}
			{
				t290 = R([vbslq_u32(t292[0], t230[0], t290[0])]);
			}
			let t294 = ic3ce0412218a82a2(l, lid0, live, t290, x30, x31, arg29);
			x47 = x47.wrapping_add(t294);
			x48 = x48.wrapping_add(x31);
		}
		let t295 = splat(x47);
		x47 = i746938c2b4126d0b(l, lid0, live, t295, x30, arg29);
		x51 = t230;
		let t296: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t297: R<1> = R([vandq_u32(live[0], t296[0])]);
		{
			let t298: R<1>;
			let t299 = bits(&t297);
			let mut t300 = [0u32; 16];
			let mut t301 = t299;
			while t301 != 0 {
				let j = t301.trailing_zeros() as usize;
				t301 &= t301 - 1;
				let t302 = if4a789fdf7d52a3e(l, lid0, x38, x47);
				t300[j] = t302;
			}
			t298 = core::mem::transmute::<[u32; 16], R<1>>(t300);
			x51 = R([vbslq_u32(t297[0], t298[0], x51[0])]);
		}
		x52 = i746938c2b4126d0b(l, lid0, live, x51, x30, arg29);
		x53 = i882a268fddb8d7ab(l, lid0, live, x38, x47);
		let t303 = icdebbcf750390b4c(l, lid0, live, x38);
		let t304: u32;
		if ((x53) != (t303)) {
			t304 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t304 = 0u32;
		}
		x54 = t304;
		let t305: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = i13d2d51d43a9d28e(l, lid0, live, arg5, 12u32, t305);
		let t306: u32;
		if x55 {
			t306 = 1u32;
		} else {
			t306 = 0u32;
		}
		let t307 = splat(t306);
		let t308 = i6a5b022cd7a27031(l, lid0, live, t307, x30, x31, arg29);
		let t309 = splat(t308);
		let t310 = i746938c2b4126d0b(l, lid0, live, t309, x30, arg29);
		if ((t310) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			iaeacf93e43525826(l, lid0, live, x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t230;
		x58 = t230;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t230;
			let t311 = splat(4294967295u32);
			x62 = t311;
			x63 = t230;
			let t312 = iota(x60);
			let t313 = splat(x44);
			let t314: R<1> = R([vcltq_u32(t312[0], t313[0])]);
			let t315: R<1> = R([vandq_u32(live[0], t314[0])]);
			if any(&t315) {
				let t316: R<2>;
				let t317 = bits(&t315);
				if t317.count_ones() <= 2 {
					let mut t318 = [0u32; 32];
					let mut t319 = t317;
					while t319 != 0 {
						let j = t319.trailing_zeros() as usize;
						t319 &= t319 - 1;
						let t320 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
						let t321: u64 = t320 as u64;
						t318[j] = t321 as u32;
						t318[16 + j] = (t321 >> 32) as u32;
					}
					t316 = core::mem::transmute::<[u32; 32], R<2>>(t318);
				} else {
					t316 = iad27f547e8f12d89(l, lid0, t315, x43, t312);
				}
				let t322: R<1> = R([t316[0]]);
				x61 = R([vbslq_u32(t315[0], t322[0], x61[0])]);
				let t323: R<1>;
				let t324 = bits(&t315);
				if t324.count_ones() <= 2 {
					let t325 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
					let mut t326 = [0u32; 16];
					let mut t327 = t324;
					while t327 != 0 {
						let j = t327.trailing_zeros() as usize;
						t327 &= t327 - 1;
						let t328 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t325[j]);
						t326[j] = t328;
					}
					t323 = core::mem::transmute::<[u32; 16], R<1>>(t326);
				} else {
					t323 = ie753be31fd6aa15a(l, lid0, t315, x38, x61);
				}
				x62 = R([vbslq_u32(t315[0], t323[0], x62[0])]);
				let t329: R<1>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
					let t330 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t329 = R(core::array::from_fn(|r| vld1q_u32((t330 as *const u32).add(16 * r))));
				} else {
					let mut t331 = Z1;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
						let t332 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t333 = (4u32 as usize) * 1;
						t331 = ldj_u32(|j| t332.add(j * t333) as *const u8);
					} else {
						let t334: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						let t335 = ix_on(t315, t334);
						t331 = ld_u32(x37 as *const u8, t335, 1);
					}
					t329 = t331;
				}
				x63 = R([vbslq_u32(t315[0], t329[0], x63[0])]);
			}
			let t336: R<1> = R([vceqq_u32(x62[0], t311[0])]);
			let t337 = splat(x44);
			let t338: R<1> = R([vcltq_u32(t312[0], t337[0])]);
			x64 = R([vandq_u32(t338[0], t336[0])]);
			let mut t339 = Z1;
			let t340: R<1> = R([vandq_u32(live[0], x64[0])]);
			let t341: R<1> = R([vbicq_u32(live[0], x64[0])]);
			{
				let t342 = splat(1u32);
				t339 = R([vbslq_u32(t340[0], t342[0], t339[0])]);
			}
			{
				t339 = R([vbslq_u32(t341[0], t230[0], t339[0])]);
			}
			let t343 = i5f9cdb7de8d76d07(l, lid0, live, t339, x30, x31, arg29);
			let t344 = iota(0u32);
			let t345 = ix_on(live, t344);
			x65_0 = ld_u32((t343.as_ptr() as *const u8) as *const u8, t345, 8);
			let t346 = ix_on(live, t344);
			x65_4 = ld_u32((t343.as_ptr() as *const u8).wrapping_add(4) as *const u8, t346, 8);
			let t347 = i5f9cdb7de8d76d07(l, lid0, live, x63, x30, x31, arg29);
			let t348 = ix_on(live, t344);
			x66_0 = ld_u32((t347.as_ptr() as *const u8) as *const u8, t348, 8);
			let t349 = ix_on(live, t344);
			x66_4 = ld_u32((t347.as_ptr() as *const u8).wrapping_add(4) as *const u8, t349, 8);
			let t350 = splat(x52);
			let t351: R<1> = R([vcltq_u32(x58[0], t350[0])]);
			let mut t352 = Z1;
			let t353: R<1> = R([vandq_u32(live[0], t351[0])]);
			let t354: R<1> = R([vbicq_u32(live[0], t351[0])]);
			{
				let t355 = splat(x52);
				let t356: R<1> = R([vsubq_u32(t355[0], x58[0])]);
				let t357: R<1> = R([vcltq_u32(t356[0], x65_4[0])]);
				let mut t358 = Z1;
				let t359: R<1> = R([vandq_u32(t353[0], t357[0])]);
				let t360: R<1> = R([vbicq_u32(t353[0], t357[0])]);
				{
					let t361 = splat(x52);
					let t362: R<1> = R([vsubq_u32(t361[0], x58[0])]);
					t358 = R([vbslq_u32(t359[0], t362[0], t358[0])]);
				}
				{
					t358 = R([vbslq_u32(t360[0], x65_4[0], t358[0])]);
				}
				t352 = R([vbslq_u32(t353[0], t358[0], t352[0])]);
			}
			{
				t352 = R([vbslq_u32(t354[0], t230[0], t352[0])]);
			}
			x67 = t352;
			let t363: R<1> = R([vceqq_u32(t229[0], t230[0])]);
			let t364: R<1> = R([vandq_u32(live[0], t363[0])]);
			{
				x68 = 0u32;
				let mut t365 = t364;
				loop {
					let t366 = splat(x68);
					let t367: R<1> = R([vcltq_u32(t366[0], x67[0])]);
					t365 = R([vandq_u32(t365[0], t367[0])]);
					if !any(&t365) { break; }
					x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t365) { (arg29_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
					if any(&t365) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t368: R<1> = R([vandq_u32(t365[0], live[0])]);
					let t369 = x68;
					x68 = x68.wrapping_add(1u32);
				}
			}
			i1524a186ede64168(l, lid0, live);
			let t370 = splat(x44);
			let t371: R<1> = R([vcltq_u32(t312[0], t370[0])]);
			let t372: R<1> = R([vandq_u32(live[0], t371[0])]);
			if any(&t372) {
				x70 = R([vaddq_u32(x58[0], x65_0[0])]);
				let t373: R<1> = R([vcneq_u32(x62[0], t311[0])]);
				let mut t374 = Z1;
				let t375: R<1> = R([vandq_u32(t372[0], t373[0])]);
				let t376: R<1> = R([vbicq_u32(t372[0], t373[0])]);
				{
					t374 = R([vbslq_u32(t375[0], x62[0], t374[0])]);
				}
				if any(&t376) {
					let t377 = splat(x52);
					let t378: R<1> = R([vcltq_u32(x70[0], t377[0])]);
					let mut t379 = Z1;
					let t380: R<1> = R([vandq_u32(t376[0], t378[0])]);
					let t381: R<1> = R([vbicq_u32(t376[0], t378[0])]);
					if any(&t380) {
						let t382 = splat(1u32);
						let t383: R<1> = R([vaddq_u32(t382[0], x65_0[0])]);
						let t384 = ix_on(t380, t383);
						let t385 = arg29_x28 as *const u32;
						let mut t386 = Z1;
						let t387 = words1(t384);
						t386 = ldj_u32(|j| t385.add(t387[j] as usize) as *const u8);
						t379 = R([vbslq_u32(t380[0], t386[0], t379[0])]);
					}
					{
						let t388 = splat(x52);
						let t389: R<1> = R([vsubq_u32(x70[0], t388[0])]);
						let t390 = splat(x46);
						let t391: R<1> = R([vmulq_u32(t389[0], t390[0])]);
						let t392 = splat(x56);
						let t393: R<1> = R([vaddq_u32(t392[0], t391[0])]);
						t379 = R([vbslq_u32(t381[0], t393[0], t379[0])]);
					}
					t374 = R([vbslq_u32(t376[0], t379[0], t374[0])]);
				}
				x71 = t374;
				x72 = R([vaddq_u32(x57[0], x66_0[0])]);
				let t394 = splat(4u32);
				let t395: R<1> = R([vaddq_u32(x71[0], t394[0])]);
				let t396 = words1(t395);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t396[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t397 = splat(0u16 as u32);
					let t398 = words1(x71);
					stj_u16(t372, t397, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t398[j] as usize * 1));
					let t399 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t400 = splat(24u32);
				let t401: R<1> = R([vaddq_u32(x71[0], t400[0])]);
				let t402 = splat(8u32);
				let t403 = words1(t401);
				stj_u32(t372, t402, |j| (x38 as *mut u8).add(t403[j] as usize * 1));
				let t404 = splat(28u32);
				let t405: R<1> = R([vaddq_u32(x71[0], t404[0])]);
				let t406 = words1(t405);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t406[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t407: R<1> = R([vaddq_u32(x72[0], x63[0])]);
					let t408: R<1>;
					let t409 = bits(&t372);
					if t409.count_ones() <= 2 {
						let t410 = core::mem::transmute::<R<1>, [u32; 16]>(t407);
						let mut t411 = [0u32; 16];
						let mut t412 = t409;
						while t412 != 0 {
							let j = t412.trailing_zeros() as usize;
							t412 &= t412 - 1;
							let t413 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t410[j], x74);
							t411[j] = t413;
						}
						t408 = core::mem::transmute::<[u32; 16], R<1>>(t411);
					} else {
						t408 = i62bb23e3987d8d8f(l, lid0, t372, x37, x44, x45, t407, x74);
					}
					let t414: R<1>;
					let t415 = bits(&t372);
					if t415.count_ones() <= 2 {
						let t416 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
						let mut t417 = [0u32; 16];
						let mut t418 = t415;
						while t418 != 0 {
							let j = t418.trailing_zeros() as usize;
							t418 &= t418 - 1;
							let t419 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t416[j], x74);
							t417[j] = t419;
						}
						t414 = core::mem::transmute::<[u32; 16], R<1>>(t417);
					} else {
						t414 = i62bb23e3987d8d8f(l, lid0, t372, x37, x44, x45, x72, x74);
					}
					let t420: R<1> = R([vsubq_u32(t408[0], t414[0])]);
					let t421 = splat(32u32);
					let t422: R<1> = R([vaddq_u32(x71[0], t421[0])]);
					let t423 = splat(4u32.wrapping_mul(x74));
					let t424: R<1> = R([vaddq_u32(t422[0], t423[0])]);
					let t425 = words1(t424);
					stj_u32(t372, t420, |j| (x38 as *mut u8).add(t425[j] as usize * 1));
					let t426 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t427 = words1(x71);
				stj_u32(t372, x61, |j| (x38 as *mut u8).add(t427[j] as usize * 1));
				let t428: R<1> = R([vandq_u32(t372[0], x64[0])]);
				if any(&t428) {
					i05da7e2a2e2a47e3(l, lid0, t428, x38, x71);
				}
			}
			x58 = R([vaddq_u32(x58[0], x65_4[0])]);
			x57 = R([vaddq_u32(x57[0], x66_4[0])]);
			i1524a186ede64168(l, lid0, live);
			x59 = x59.wrapping_add(x31);
		}
		let t429: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t430: R<1> = R([vandq_u32(live[0], t429[0])]);
		{
			if any(&t430) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
			if ((x47) > (x52)) {
				if any(&t430) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd6f69c934f0972(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words1(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7: R<1> = R([vcltq_u32(x0[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t10 = splat(192u32);
			let t11: R<1> = R([vorrq_u32(t10[0], t9[0])]);
			let t12 = splat(63u32);
			let t13: R<1> = R([vandq_u32(x0[0], t12[0])]);
			let t14: R<1> = R([vorrq_u32(t0[0], t13[0])]);
			let t15: R<1> = R([vshlq_u32(t14[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t16: R<1> = R([vorrq_u32(t11[0], t15[0])]);
			let t17 = iota(x1i);
			let t18 = words1(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = R([vbslq_u32(t8[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21: R<1> = R([vcltq_u32(x0[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			if any(&t22) {
				let t23: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t24 = splat(224u32);
				let t25: R<1> = R([vorrq_u32(t24[0], t23[0])]);
				let t26: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t27 = splat(63u32);
				let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t25[0], t30[0])]);
				let t32: R<1> = R([vandq_u32(x0[0], t27[0])]);
				let t33: R<1> = R([vorrq_u32(t0[0], t32[0])]);
				let t34: R<1> = R([vshlq_u32(t33[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t35: R<1> = R([vorrq_u32(t31[0], t34[0])]);
				let t36 = iota(x1i);
				let t37 = words1(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = R([vbslq_u32(t22[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t40 = splat(240u32);
				let t41: R<1> = R([vorrq_u32(t40[0], t39[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t43 = splat(63u32);
				let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
				let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
				let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t47: R<1> = R([vorrq_u32(t41[0], t46[0])]);
				let t48: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t49: R<1> = R([vandq_u32(t48[0], t43[0])]);
				let t50: R<1> = R([vorrq_u32(t0[0], t49[0])]);
				let t51: R<1> = R([vshlq_u32(t50[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t52: R<1> = R([vorrq_u32(t47[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(x0[0], t43[0])]);
				let t54: R<1> = R([vorrq_u32(t0[0], t53[0])]);
				let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t56: R<1> = R([vorrq_u32(t52[0], t55[0])]);
				let t57 = iota(x1i);
				let t58 = words1(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = R([vbslq_u32(live[0], t59[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `consolidate_place_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffdeca2bfcf7834a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i219b64a821183566(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffdf703ca1662bd8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6ca7dd0fc115e9dd(l, lid0, live, x0, x1, x2, x3);
	let t1 = ia09802e6cbc1d576(l, lid0, live, x0, x1, x2, x3);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffed7118840c767b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = ibe5c24d1961b9d0e(l, lid0, live, x0, x1, x2, x3);
	let t0 = iffdf703ca1662bd8(l, lid0, live, x0, x1, x2, x3);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x4);
	let t2: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t3 = splat(t2);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `runs_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifffd04008e69d207(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], x2[0], t3[0])]);
	}
	res = t3;
	return res;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rx_feed`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7956eb64b5ff7882(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2b: *const u8, x2i: u32) {
	let mut x3 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 64);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				i6a0881c79fbede19(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t6[j]);
			}
		} else {
			i8cad07a7111cfa37(l, lid0, t4, x0b, x0i, x1);
		}
	}
	let t8: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t8) {
		let t9 = splat(1u32);
		let t10: R<1> = R([vceqq_u32(x3[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t8[0], t10[0])]);
		if any(&t11) {
			let t12 = ix_on(t11, t0);
			let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
			let t14 = splat(48u32);
			let t15: R<1> = R([vcgeq_u32(x1[0], t14[0])]);
			let t16 = splat(57u32);
			let t17: R<1> = R([vcleq_u32(x1[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
			let t19: R<1> = R([vshrq_n_u32::<31>(t18[0])]);
			let t20: R<1> = R([vorrq_u32(t13[0], t19[0])]);
			let t21 = words1(t0);
			stj_u32(t11, t20, |j| (x0b.wrapping_add(56u64 as usize) as *mut u8).add(t21[j] as usize * 64));
			let t22 = words1(t0);
			stj_u32(t11, t2, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t22[j] as usize * 64));
		}
		let t23: R<1> = R([vbicq_u32(t8[0], t10[0])]);
		if any(&t23) {
			let t24 = splat(2u32);
			let t25: R<1> = R([vceqq_u32(x3[0], t24[0])]);
			let t26 = splat(63u32);
			let t27: R<1> = R([vceqq_u32(x1[0], t26[0])]);
			let t28: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
			{
				let t30 = splat(3u32);
				let t31 = words1(t0);
				stj_u32(t29, t30, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t31[j] as usize * 64));
			}
			let t32: R<1> = R([vbicq_u32(t23[0], t28[0])]);
			if any(&t32) {
				let t33 = splat(3u32);
				let t34: R<1> = R([vceqq_u32(x3[0], t33[0])]);
				let t35 = splat(80u32);
				let t36: R<1> = R([vceqq_u32(x1[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				let t38: R<1> = R([vandq_u32(t32[0], t37[0])]);
				{
					let t39 = splat(4u32);
					let t40 = words1(t0);
					stj_u32(t38, t39, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t40[j] as usize * 64));
				}
				let t41: R<1> = R([vbicq_u32(t32[0], t37[0])]);
				if any(&t41) {
					let t42: R<1> = R([vceqq_u32(x3[0], t33[0])]);
					let t43 = splat(4u32);
					let t44: R<1> = R([vceqq_u32(x3[0], t43[0])]);
					let t45: R<1> = R([vorrq_u32(t42[0], t44[0])]);
					let t46 = splat(60u32);
					let t47: R<1> = R([vceqq_u32(x1[0], t46[0])]);
					let t48: R<1> = R([vandq_u32(t45[0], t47[0])]);
					let t49: R<1> = R([vandq_u32(t41[0], t48[0])]);
					{
						let t50 = splat(5u32);
						let t51 = words1(t0);
						stj_u32(t49, t50, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t51[j] as usize * 64));
					}
					let t52: R<1> = R([vbicq_u32(t41[0], t48[0])]);
					if any(&t52) {
						let t53: R<1> = R([vceqq_u32(x3[0], t24[0])]);
						let t54: R<1> = R([vceqq_u32(x3[0], t33[0])]);
						let t55: R<1> = R([vorrq_u32(t53[0], t54[0])]);
						let t56: R<1> = R([vceqq_u32(x3[0], t43[0])]);
						let t57: R<1> = R([vorrq_u32(t55[0], t56[0])]);
						let t58: R<1> = R([vandq_u32(t52[0], t57[0])]);
						{
							let t59 = bits(&t58);
							if t59.count_ones() <= 2 {
								let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let mut t61 = t59;
								while t61 != 0 {
									let j = t61.trailing_zeros() as usize;
									t61 &= t61 - 1;
									i6a0881c79fbede19(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t60[j]);
								}
							} else {
								i8cad07a7111cfa37(l, lid0, t58, x0b, x0i, x1);
							}
						}
						let t62: R<1> = R([vbicq_u32(t52[0], t57[0])]);
						if any(&t62) {
							let t63 = splat(5u32);
							let t64: R<1> = R([vceqq_u32(x3[0], t63[0])]);
							let t65 = splat(61u32);
							let t66: R<1> = R([vceqq_u32(x1[0], t65[0])]);
							let t67 = splat(33u32);
							let t68: R<1> = R([vceqq_u32(x1[0], t67[0])]);
							let t69: R<1> = R([vorrq_u32(t66[0], t68[0])]);
							let t70 = splat(62u32);
							let t71: R<1> = R([vceqq_u32(x1[0], t70[0])]);
							let t72: R<1> = R([vorrq_u32(t69[0], t71[0])]);
							let t73: R<1> = R([vandq_u32(t64[0], t72[0])]);
							let t74: R<1> = R([vandq_u32(t62[0], t73[0])]);
							{
								let t75 = words1(t0);
								stj_u32(t74, t2, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t75[j] as usize * 64));
							}
							let t76: R<1> = R([vbicq_u32(t62[0], t73[0])]);
							if any(&t76) {
								let t77: R<1> = R([vceqq_u32(x3[0], t63[0])]);
								let t78: R<1> = R([vandq_u32(t76[0], t77[0])]);
								if any(&t78) {
									let t79 = splat(6u32);
									let t80 = words1(t0);
									stj_u32(t78, t79, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t80[j] as usize * 64));
									let t81 = ice90d4f33d2062ed(l, lid0, t78, x2b, x2i);
									let t82 = core::mem::transmute::<R<1>, [u32; 8]>(t78);
									for j in 0..8 { if t82[j] != 0 { core::ptr::copy(((t81.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 40); } }
									let t83 = words1(t0);
									stj_u32(t78, t9, |j| (x0b.wrapping_add(60u64 as usize) as *mut u8).add(t83[j] as usize * 64));
									let t84 = bits(&t78);
									if t84.count_ones() <= 2 {
										let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let mut t86 = t84;
										while t86 != 0 {
											let j = t86.trailing_zeros() as usize;
											t86 &= t86 - 1;
											iad4b15b7b1419271(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t85[j]);
										}
									} else {
										i1b33f729c510a071(l, lid0, t78, x0b, x0i, x1);
									}
								}
								let t87: R<1> = R([vbicq_u32(t76[0], t77[0])]);
								if any(&t87) {
									let t88 = splat(6u32);
									let t89: R<1> = R([vceqq_u32(x3[0], t88[0])]);
									let t90: R<1> = R([vceqq_u32(x1[0], t70[0])]);
									let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
									let t92: R<1> = R([vandq_u32(t87[0], t91[0])]);
									if any(&t92) {
										let t93 = ix_on(t92, t0);
										let t94 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t93, 64);
										let t95: R<1> = R([vcneq_u32(t94[0], t2[0])]);
										let t96: R<1> = R([vandq_u32(t92[0], t95[0])]);
										let mut t97: R<1> = t95;
										if any(&t96) {
											let t98: R<1>;
											let t99 = bits(&t96);
											if t99.count_ones() <= 2 {
												let mut t100 = [0u32; 8];
												let mut t101 = t99;
												while t101 != 0 {
													let j = t101.trailing_zeros() as usize;
													t101 &= t101 - 1;
													let t102 = i3d2e7eeda0beb197(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
													t100[j] = t102 as u32;
												}
												t98 = core::mem::transmute::<[u32; 8], R<1>>(t100);
											} else {
												let t103: R<1> = R([vshlq_n_u32::<6>(t0[0])]);
												let t104: R<1> = R([vshrq_n_u32::<26>(t0[0])]);
												let t105 = cat_w(t103, t104);
												let t106 = splat64(x0b as usize as u64) + t105;
												let t107 = cat_w(lo(t106), hi(t106));
												t98 = i1b547d04eb2a2a8d(l, lid0, t96, t107);
											}
											let t108 = splat((-1i32) as u32);
											let t109: R<1> = R([vceqq_u32(t98[0], t108[0])]);
											t97 = R([vbslq_u32(t96[0], t109[0], t97[0])]);
										}
										let t110: R<1> = R([vandq_u32(t92[0], t97[0])]);
										let mut t111: R<1> = t97;
										if any(&t110) {
											let t112 = ix_on(t110, t0);
											let t113 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t112, 64);
											let t114 = splat(4294967295u32);
											let t115: R<1> = R([vceqq_u32(t113[0], t114[0])]);
											t111 = R([vbslq_u32(t110[0], t115[0], t111[0])]);
										}
										let t116: R<1> = R([vandq_u32(t92[0], t111[0])]);
										if any(&t116) {
											let t117 = ix_on(t116, t0);
											let t118 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t117, 64);
											let t119 = words1(t0);
											stj_u32(t116, t118, |j| (x0b.wrapping_add(52u64 as usize) as *mut u8).add(t119[j] as usize * 64));
										}
										let t120 = ix_on(t92, t0);
										let t121 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t120, 64);
										let t122 = t121;
										let t123: R<1> = R([vaddq_u32(t121[0], t9[0])]);
										let t124 = words1(t0);
										stj_u32(t92, t123, |j| (x0b.wrapping_add(48u64 as usize) as *mut u8).add(t124[j] as usize * 64));
										let t125 = words1(t0);
										stj_u32(t92, t2, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t125[j] as usize * 64));
									}
									let t126: R<1> = R([vbicq_u32(t87[0], t91[0])]);
									if any(&t126) {
										let t127: R<1> = R([vceqq_u32(x3[0], t88[0])]);
										let t128: R<1> = R([vandq_u32(t126[0], t127[0])]);
										if any(&t128) {
											let t129 = bits(&t128);
											if t129.count_ones() <= 2 {
												let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
												let mut t131 = t129;
												while t131 != 0 {
													let j = t131.trailing_zeros() as usize;
													t131 &= t131 - 1;
													iad4b15b7b1419271(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t130[j]);
												}
											} else {
												i1b33f729c510a071(l, lid0, t128, x0b, x0i, x1);
											}
										}
										let t132: R<1> = R([vbicq_u32(t126[0], t127[0])]);
										if any(&t132) {
											let t133 = splat(7u32);
											let t134: R<1> = R([vceqq_u32(x3[0], t133[0])]);
											let t135 = splat(94u32);
											let t136: R<1> = R([vceqq_u32(x1[0], t135[0])]);
											let t137: R<1> = R([vandq_u32(t134[0], t136[0])]);
											let t138: R<1> = R([vandq_u32(t132[0], t137[0])]);
											{
												let t139 = splat(8u32);
												let t140 = words1(t0);
												stj_u32(t138, t139, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t140[j] as usize * 64));
											}
											let t141: R<1> = R([vbicq_u32(t132[0], t137[0])]);
											if any(&t141) {
												let t142: R<1> = R([vceqq_u32(x3[0], t133[0])]);
												let t143 = splat(8u32);
												let t144: R<1> = R([vceqq_u32(x3[0], t143[0])]);
												let t145: R<1> = R([vorrq_u32(t142[0], t144[0])]);
												let t146 = splat(93u32);
												let t147: R<1> = R([vceqq_u32(x1[0], t146[0])]);
												let t148: R<1> = R([vandq_u32(t145[0], t147[0])]);
												let t149: R<1> = R([vandq_u32(t141[0], t148[0])]);
												{
													let t150 = splat(9u32);
													let t151 = words1(t0);
													stj_u32(t149, t150, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t151[j] as usize * 64));
												}
												let t152: R<1> = R([vbicq_u32(t141[0], t148[0])]);
												if any(&t152) {
													let t153 = splat(10u32);
													let t154: R<1> = R([vceqq_u32(x3[0], t153[0])]);
													let t155: R<1> = R([vandq_u32(t152[0], t154[0])]);
													if any(&t155) {
														let t156 = ix_on(t155, t0);
														let t157 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t156, 64);
														let t158 = splat(48u32);
														let t159: R<1> = R([vcgeq_u32(x1[0], t158[0])]);
														let t160 = splat(57u32);
														let t161: R<1> = R([vcleq_u32(x1[0], t160[0])]);
														let t162: R<1> = R([vandq_u32(t159[0], t161[0])]);
														let t163: R<1> = R([vshrq_n_u32::<31>(t162[0])]);
														let t164: R<1> = R([vorrq_u32(t157[0], t163[0])]);
														let t165 = words1(t0);
														stj_u32(t155, t164, |j| (x0b.wrapping_add(56u64 as usize) as *mut u8).add(t165[j] as usize * 64));
														let t166 = splat(9u32);
														let t167 = words1(t0);
														stj_u32(t155, t166, |j| (x0b.wrapping_add(40u64 as usize) as *mut u8).add(t167[j] as usize * 64));
													}
													let t168: R<1> = R([vbicq_u32(t152[0], t154[0])]);
													if any(&t168) {
														let t169 = bits(&t168);
														if t169.count_ones() <= 2 {
															let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
															let mut t171 = t169;
															while t171 != 0 {
																let j = t171.trailing_zeros() as usize;
																t171 &= t171 - 1;
																i2b3e70f01b67af6f(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)), t170[j]);
															}
														} else {
															iadc59b9be19bd09d(l, lid0, t168, x0b, x0i, x1);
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
				}
			}
		}
	}
}

/// `runs_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i796fff9e652aac03(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x3 = 0u32;
	x4 = i26a8d1968575724a(l, lid0, live, x0);
	't0: loop {
		if !(x3 < x4) { break; }
		let t1 = i4f183bad7316eb74(l, lid0, live, x0, x1, x3);
		let t2 = i4f183bad7316eb74(l, lid0, live, x0, x2, x3);
		if ((t1) != (t2)) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `wv_of_stratum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i797dc91b32de96ef(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0: bool = x3 == 4294967295u32;
	if !t0 {
		let t1 = ib46858e26e0899ab(l, lid0, live, x0, x2);
		t0 = (x0.wrapping_add((t1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == x3;
	}
	res = t0;
	return res;
}

/// `consolidate_enckeys_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i798e8dcc9d78efcc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i56621dd61f351bb8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i56621dd61f351bb8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_ranks_begin`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i799eab891560be4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		(x0.wrapping_add(51536usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `delta_unfold`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79a4f6a8f7e73c5f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia580efaaa6ebae1e(l, lid0, live, x0.wrapping_add(2u64.wrapping_mul(4u64) as usize), x1);
	}
}

/// `state_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79a67b89af92e6ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = iccf92246b536d40a(l, lid0, live, x0, x1);
		t0 = (t1.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `replace_rows_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79cd15829eec79ae(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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

/// `text_char`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79dee5d0bcb56b80(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < 55296u32;
	if !t0 {
		let mut t1: bool = x0 >= 57344u32;
		if t1 {
			t1 = x0 <= 1114111u32;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `merge_rowsout_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a17146fc8f39fac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ifbbe90139f8bcd0b(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i981b380adfb6b970(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i6ebe608ed4835f56(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = id5ea74a56baa53b1(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			i381bb61aabbf2dc4(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = idb0608be361c9111(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i5bed1daace9e24c3(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = id5ea74a56baa53b1(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i88dabee63633c43e(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `rr_lang_name`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a65648a5ac5d0ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 24] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: u32 = 0;
	let mut x6_12: u32 = 0;
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	x6_8 = 0u32;
	x6_12 = 0u32;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t0: u32;
	if ((x1) > (0u32)) {
		t0 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	x6_8 = x5.wrapping_add(t0);
	x6_12 = x5.wrapping_add((x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned());
	x6_16 = 0i32 != 0;
	let mut t1 = [0u8; 24];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x6_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x6_12);
	(t1.as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16);
	(t1.as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17);
	(t1.as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20);
	res = (t1.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `rel_own`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a883994139c7412(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = ibda38fae827ca1ee(l, lid0, live, x0, x1.wrapping_add(40u32), x2, x3);
	return res;
}

/// `wv_rhead`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a9abf01ebb4155a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = i5fc9e3d704c246fd(l, lid0, live, t2, x1, 4u32);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 120);
		let t9: R<1>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 2u32);
				t13[j] = t15;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = i5fc9e3d704c246fd(l, lid0, t6, t8, x1, 2u32);
		}
		res = R([vbslq_u32(t6[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t21 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t20);
				t18[j] = if t21 { u32::MAX } else { 0 };
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			t16 = iaa3ef0401bca74b0(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
		}
		let t22: R<1> = R([vmvnq_u32(t16[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 120);
			let t26: R<1>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
					t30[j] = t32;
				}
				t26 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				t26 = i5fc9e3d704c246fd(l, lid0, t23, t25, x1, 3u32);
			}
			res = R([vbslq_u32(t23[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t33 = ix_on(live, t0);
			let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 120);
			let t35: R<1>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
				let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t41 = [0u32; 8];
				let mut t42 = t36;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i470b51067f3ebedb(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], t39[j], t40[j] as i32);
					t41[j] = t43;
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				t35 = i6f8c143ff36b8025(l, lid0, live, t34, x1, x2, x3);
			}
			res = R([vbslq_u32(live[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `probe_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7aa0b079c2ec8d87(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z1; 3];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i6822bfd85dc4834e(l, lid0, t0, t3, x5);
		let t5: R<1> = R([x2[0]]);
		let t6 = splat(15u32);
		x7 = R([vandq_u32(t5[0], t6[0])]);
		let t7 = iota(0u32);
		let t8 = ix_on(t0, t7);
		let t9 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vtstq_u32(t9[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(t0[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(t0[0], t10[0])]);
		if any(&t12) {
			let t14 = Z1;
			let t15: R<1> = R([vcgtq_u32(x3[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
			let mut t17: R<1> = t15;
			if any(&t16) {
				let t18 = ix_on(t16, t7);
				let t19 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t18, 80);
				let t20 = splat(8u32);
				let t21: R<1> = R([vmulq_u32(t20[0], x7[0])]);
				let t22 = splat(648u32);
				let t23: R<1> = R([vaddq_u32(t22[0], t21[0])]);
				let t24: R<1> = R([t23[0]]);
				let t25 = t19 + cat_w(t24, Z1);
				let t26 = lda_u64(t25, t16);
				let t27 = ne64(t26, splat64(0u64));
				t17 = R([vbslq_u32(t16[0], t27[0], t17[0])]);
			}
			let t28: R<1> = R([vshrq_n_u32::<31>(t17[0])]);
			t11 = R([vbslq_u32(t12[0], t28[0], t11[0])]);
		}
		if any(&t13) {
			let t29: R<1>;
			let t30 = bits(&t13);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t33 = [0u32; 8];
				let mut t34 = t30;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t36 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t35, (t31[8 + j] as u64) << 32 | t31[j] as u64, t32[j]);
					t33[j] = if t36 { u32::MAX } else { 0 };
				}
				t29 = core::mem::transmute::<[u32; 8], R<1>>(t33);
			} else {
				t29 = i3773c3d27f293441(l, lid0, t13, t4.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t37: R<1> = R([vshrq_n_u32::<31>(t29[0])]);
			t11 = R([vbslq_u32(t13[0], t37[0], t11[0])]);
		}
		x8 = R([vtstq_u32(t11[0], t11[0])]);
		let mut t38 = Z2;
		let t39: R<1> = R([vandq_u32(t0[0], x8[0])]);
		let t40: R<1> = R([vbicq_u32(t0[0], x8[0])]);
		{
			let t41 = splat64(1u64);
			t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t41[r], t38[r])));
		}
		if any(&t40) {
			let t42 = ix_on(t40, t7);
			let t43 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t42, 80);
			let t44 = ix_on(t40, t7);
			let t45 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t44, 80);
			let t46: R<1> = R([vsubq_u32(t43[0], t45[0])]);
			let t47 = cat_w(lo(t46), Z1);
			t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t38[r])));
		}
		let t48 = x4 + t38;
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t48[r], x4[r])));
		let t49 = ix_on(t0, t7);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t49, 80);
		let t50: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x4;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7aa4476a2aa4c88f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 24);
	let mut t15 = live;
	loop {
		let t16 = id538a1a8bf564a08(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25: R<1> = R([vbicq_u32(t21[0], t24[0])]);
			let mut t26: R<1> = t24;
			if any(&t25) {
				let t27 = splat(x3);
				let t28: R<1> = R([vaddq_u32(t27[0], x4[0])]);
				let t29 = ix_on(t25, t28);
				let t30 = ld_u8(a0 as *const u8, t29, 1);
				let t31: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t32 = splat(255u32);
				let t33: R<1> = R([vandq_u32(t31[0], t32[0])]);
				let t34: R<1> = R([vcneq_u32(t30[0], t33[0])]);
				t26 = R([vbslq_u32(t25[0], t34[0], t26[0])]);
			}
			let t35: R<1> = R([vandq_u32(t21[0], t26[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t38 = x9;
			x9 = x9.wrapping_add(1u32);
			let t39 = x4;
			x4 = R([vsubq_u32(x4[0], t37[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t40: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t41: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ae94c7bfb39b0eb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 32], x2: R<1>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x3 = i4ddf1d0b29509232(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x4 = i96485fd35a9b4ee0(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = i7de911ca8cf700d8(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = i021962cfc8765814(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b06c93143a69309(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = i794954fa85863b28(l, lid0, live, x9);
	let t1 = ib1eeaabb4e1a2d3f(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(36u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i515757c1c9c4257e(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(296)) as *mut u8, 176); } }
	let t14 = splat64(x7 as usize as u64);
	let t15 = i075147a08bfd61a8(l, lid0, live, t14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t16 = iota(x4i);
	let t17 = words1(t16);
	stj_u64(live, t15, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t17[j] as usize * 296));
	let t18 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t19 = words1(t16);
	stj_u64(live, t18, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t19[j] as usize * 296));
	let t20 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t21 = words1(t16);
	stj_u64(live, t20, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t21[j] as usize * 296));
	let t22 = splat64(((x6.wrapping_add(396usize) as *const u32).read_unaligned() as i64) as u64);
	let t23 = words1(t16);
	stj_u64(live, t22, |j| (x4b.wrapping_add(200u64 as usize) as *mut u8).add(t23[j] as usize * 296));
	let t24 = splat64(((x6.wrapping_add(412usize) as *const u32).read_unaligned() as i64) as u64);
	let t25 = words1(t16);
	stj_u64(live, t24, |j| (x4b.wrapping_add(208u64 as usize) as *mut u8).add(t25[j] as usize * 296));
	let t26 = splat64(((x6.wrapping_add(416usize) as *const u32).read_unaligned() as i64) as u64);
	let t27 = words1(t16);
	stj_u64(live, t26, |j| (x4b.wrapping_add(216u64 as usize) as *mut u8).add(t27[j] as usize * 296));
	let t28 = splat64(((x6.wrapping_add(400usize) as *const u32).read_unaligned() as i64) as u64);
	let t29 = words1(t16);
	stj_u64(live, t28, |j| (x4b.wrapping_add(224u64 as usize) as *mut u8).add(t29[j] as usize * 296));
	let t30 = splat64(((x6.wrapping_add(404usize) as *const u32).read_unaligned() as i64) as u64);
	let t31 = words1(t16);
	stj_u64(live, t30, |j| (x4b.wrapping_add(232u64 as usize) as *mut u8).add(t31[j] as usize * 296));
	let t32 = splat64(((x6.wrapping_add(408usize) as *const u32).read_unaligned() as i64) as u64);
	let t33 = words1(t16);
	stj_u64(live, t32, |j| (x4b.wrapping_add(240u64 as usize) as *mut u8).add(t33[j] as usize * 296));
	let t34 = splat64(((x6.wrapping_add(420usize) as *const u32).read_unaligned() as i64) as u64);
	let t35 = words1(t16);
	stj_u64(live, t34, |j| (x4b.wrapping_add(248u64 as usize) as *mut u8).add(t35[j] as usize * 296));
	let t36 = splat64(((x6.wrapping_add(424usize) as *const u32).read_unaligned() as i64) as u64);
	let t37 = words1(t16);
	stj_u64(live, t36, |j| (x4b.wrapping_add(256u64 as usize) as *mut u8).add(t37[j] as usize * 296));
	let t38 = splat64(((x6.wrapping_add(428usize) as *const u32).read_unaligned() as i64) as u64);
	let t39 = words1(t16);
	stj_u64(live, t38, |j| (x4b.wrapping_add(264u64 as usize) as *mut u8).add(t39[j] as usize * 296));
	let t40 = splat64(x6 as usize as u64);
	let t41 = words1(t16);
	stj_u64(live, t40, |j| (x4b.wrapping_add(272u64 as usize) as *mut u8).add(t41[j] as usize * 296));
	let t42 = splat(x9);
	let t43 = words1(t16);
	stj_u32(live, t42, |j| (x4b.wrapping_add(280u64 as usize) as *mut u8).add(t43[j] as usize * 296));
	let t44 = words1(t16);
	stj_u32(live, x3, |j| (x4b.wrapping_add(284u64 as usize) as *mut u8).add(t44[j] as usize * 296));
	let t45 = words1(t16);
	stj_u32(live, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0], |j| (x4b.wrapping_add(288u64 as usize) as *mut u8).add(t45[j] as usize * 296));
	let t46 = i794954fa85863b28(l, lid0, live, x9);
	let t47 = ib1eeaabb4e1a2d3f(l, lid0, live, x6, x9);
	let t48: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t49 = splat(1u32);
	let t50: R<1> = R([vaddq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([vmulq_u32(t6[0], t50[0])]);
	let t52 = splat(t46.wrapping_add(36u32.wrapping_mul(t47)));
	let t53: R<1> = R([vaddq_u32(t52[0], t51[0])]);
	let t54 = ix_on(live, t53);
	res = ld_u32(x6 as *const u8, t54, 1);
	return res;
}

/// `fx_runs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b2cf60ee98fb425(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 56);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 56);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = icec95f702faee30a(l, lid0, live, x0, t10);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b7eab948879316e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i65a962aba6f98ea9(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25: R<1> = R([vbicq_u32(t21[0], t24[0])]);
			let mut t26: R<1> = t24;
			if any(&t25) {
				let t27 = splat(x3);
				let t28: R<1> = R([vaddq_u32(t27[0], x4[0])]);
				let t29 = ix_on(t25, t28);
				let t30 = ld_u8(a0 as *const u8, t29, 1);
				let t31: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t32 = splat(255u32);
				let t33: R<1> = R([vandq_u32(t31[0], t32[0])]);
				let t34: R<1> = R([vcneq_u32(t30[0], t33[0])]);
				t26 = R([vbslq_u32(t25[0], t34[0], t26[0])]);
			}
			let t35: R<1> = R([vandq_u32(t21[0], t26[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t38 = x9;
			x9 = x9.wrapping_add(1u32);
			let t39 = x4;
			x4 = R([vsubq_u32(x4[0], t37[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t40: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t41: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_part_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ba4dd9251d6829a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> [[u8; 8]; 8] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
    let a3: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x2_0, mut x2_4] = [Z1; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	let t0 = Z1;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = splat(a0);
	x2_0 = t1;
	x2_4 = splat(a1);
	let mut t2: bool = a2 == 4294967295u32;
	if !t2 {
		t2 = a3;
	}
	if t2 {
		let mut t3 = [[0u8; 8]; 8];
		let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x2_0);
		let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x2_4);
		for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t4[j]); (t3[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t5[j]); }
		for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = i30ce89e133ba0158(l, lid0, live, x0, x1);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		x2_4 = R([vbslq_u32(t8[0], x2_0[0], x2_4[0])]);
		let mut t9 = [[0u8; 8]; 8];
		let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x2_0);
		let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2_4);
		for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		let t12 = core::mem::transmute::<R<1>, [u32; 8]>(t8);
		for j in 0..8 { if t12[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a4, t15[j], 4u32);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
				t16[8 + j] = vgetq_lane_u32::<0>(t18[1]);
			}
			t13 = core::mem::transmute::<[u32; 16], R<2>>(t16);
		} else {
			let t19 = splat64(a4 as usize as u64);
			let t20 = splat(4u32);
			t13 = i8662c43f4e55a1aa(l, lid0, live, t19, x3, t20);
		}
		let t21: R<1> = R([t13[0]]);
		x2_0 = R([vaddq_u32(t1[0], t21[0])]);
		let t22: R<2>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t25 = [0u32; 16];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a4, t24[j], 2u32);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
				t25[8 + j] = vgetq_lane_u32::<0>(t27[1]);
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t25);
		} else {
			let t28 = splat64(a4 as usize as u64);
			let t29 = splat(2u32);
			t22 = i8662c43f4e55a1aa(l, lid0, live, t28, x3, t29);
		}
		let t30: R<1> = R([t22[0]]);
		x2_4 = R([vaddq_u32(x2_0[0], t30[0])]);
		let mut t31 = [[0u8; 8]; 8];
		let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x2_0);
		let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2_4);
		for j in 0..8 { (t31[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t32[j]); (t31[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t33[j]); }
		let t34 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t34[j] != 0 { res[j] = (((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c06605db28e5d24(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1aa6751cc6d63e6d(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `st_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c06c1558ed043dc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `runs_keys`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c3f3de696de4968(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `rl_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c5854f00846a4b7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x0, x1, 5u32);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = Z1;
		let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
		let mut t6 = Z1;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			t6 = R([vbslq_u32(t7[0], t4[0], t6[0])]);
		}
		{
			let t9: R<1> = R([vceqq_u32(x2[0], t1[0])]);
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t8[0], t9[0])]);
			let t12: R<1> = R([vbicq_u32(t8[0], t9[0])]);
			{
				t10 = R([vbslq_u32(t11[0], t1[0], t10[0])]);
			}
			{
				let t13 = splat(4294967295u32);
				t10 = R([vbslq_u32(t12[0], t13[0], t10[0])]);
			}
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
		}
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `plan_order_order_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c752cc03890bff7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14 = Z1;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(452usize) as *const u32).read_unaligned();
		let t11: R<1>;
		if (((arg2.wrapping_add(80usize) as *const u64).read_unaligned()) != (0u64)) {
			let t12: R<1>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
				let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
				t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(8 * r))));
			} else {
				let mut t14 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
					let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
					let t16 = (4u32 as usize) * 1;
					t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
				} else {
					let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13)))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t18 = ix_on(live, t17);
					t14 = ld_u32(x12 as *const u8, t18, 1);
				}
				t12 = t14;
			}
			t11 = t12;
		} else {
			t11 = t0;
		}
		x14 = t11;
		let t19 = ideb53d7c30006c60(l, lid0, live, arg0, arg2);
		let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i3e9efdca38def3bd(l, lid0, live, t19.as_ptr(), x11, x12, t20, t21, x14, (arg2.wrapping_add(72usize) as *const u64).read_unaligned());
	}
}

/// `wv_index`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c9c9e01591edecf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = splat64(0i64 as u64);
	x4 = i48200f3fbc85d630(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z1;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t3[0])]);
		if !any(&t0) { break; }
		let t4: R<1> = R([vceqq_u32(x4[0], x2[0])]);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		if any(&t5) {
			t1 = R([vorrq_u32(t1[0], t5[0])]);
		}
		let t6: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		if any(&t6) {
			let t7: R<1>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = ie2a2cba7e0a1fbb0(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = core::mem::transmute::<[u32; 8], R<1>>(t11);
			} else {
				t7 = ic4129425cb16892e(l, lid0, t6, x0, x4);
			}
			let t14: R<1> = R([vandq_u32(t6[0], t7[0])]);
			{
				let t15 = x3 + splat64(1i64 as u64);
				let t16 = x3;
				x3 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t15[r], x3[r])));
			}
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		let t18: R<1>;
		let t19 = bits(&t17);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = vgetq_lane_u32::<0>(t25[0]);
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t18 = iaac5add01b2a5aa3(l, lid0, t17, x0, x1, x4);
		}
		x4 = t18;
	}
	res = x3;
	return res;
}

/// `k0_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cdc0186191e32a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<1>, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i794954fa85863b28(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i794954fa85863b28(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(9u32);
		let t13: R<1> = R([vmulq_u32(t12[0], x3[0])]);
		let t14 = splat(x4);
		let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t6[0], t17[0])]);
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = R([vbslq_u32(t4[0], t20[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ceaea6b94731ae1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i58a2fc195ee3eb66(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = iota(x1i);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t5, 56);
		let t7 = Z1;
		let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
		t3 = R([vbslq_u32(t2[0], t8[0], t3[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t10: R<1> = t3;
	if any(&t9) {
		let t11 = iota(x1i);
		let t12 = ix_on(t9, t11);
		let t13 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t12, 56);
		let t14 = splat(8u32);
		let t15: R<1> = R([vmulq_u32(t13[0], t14[0])]);
		let t16: R<1> = R([vaddq_u32(t15[0], x3[0])]);
		let t17: R<1>;
		let t18 = bits(&t9);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = if t23 { u32::MAX } else { 0 };
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t17 = i34384edc517d1117(l, lid0, t9, x0, t16);
		}
		t10 = R([vbslq_u32(t9[0], t17[0], t10[0])]);
	}
	let mut t24 = Z1;
	let t25: R<1> = R([vandq_u32(live[0], t10[0])]);
	let t26: R<1> = R([vbicq_u32(live[0], t10[0])]);
	{
		t24 = R([vbslq_u32(t25[0], x3[0], t24[0])]);
	}
	{
		t24 = R([vbslq_u32(t26[0], t0[0], t24[0])]);
	}
	res = t24;
	return res;
}

/// `scan_gather`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cf1c823bd3f8253(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: u32, x5: *const u8, x6: u32, x7: u32, arg8: *const u8) -> u64 {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x13, mut x14_0, mut x14_4] = [Z1; 3];
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x9 = 0u32;
	let t0 = splat(x4);
	x10 = ia87517d7e8824567(l, lid0, live, t0, x6, arg8);
	x11 = ia87517d7e8824567(l, lid0, live, x3, x6, arg8);
	loop {
		let mut t1: bool = x9 < x7;
		if t1 {
			t1 = x10 < x11;
		}
		if !t1 { break; }
		x12 = x6.wrapping_add(x10);
		let t2 = iota(x12);
		let t3: R<1> = R([vcltq_u32(t2[0], x3[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		let mut t5: R<1> = t3;
		if any(&t4) {
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t9 = [0u32; 8];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = ie95a475b318d255a(l, lid0, x0, x1, t8[j], x12.wrapping_add(j as u32));
					t9[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t9);
			} else {
				t6 = i1c5feefa5ebdf020(l, lid0, t4, x0, x1, x2, t2);
			}
			t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
		}
		x13 = t5;
		let mut t12 = Z1;
		let t13: R<1> = R([vandq_u32(live[0], x13[0])]);
		let t14: R<1> = R([vbicq_u32(live[0], x13[0])]);
		{
			let t15 = splat(1u32);
			t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
		}
		{
			let t16 = Z1;
			t12 = R([vbslq_u32(t14[0], t16[0], t12[0])]);
		}
		let t17 = ib959f363e7329cc2(l, lid0, live, t12, x6, x7, arg8);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		x14_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t19, 8);
		let t20 = ix_on(live, t18);
		x14_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t20, 8);
		let t21 = splat(x9);
		let t22: R<1> = R([vaddq_u32(t21[0], x14_0[0])]);
		let t23 = splat(x7);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(x13[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		{
			let t27 = splat(x9);
			let t28: R<1> = R([vaddq_u32(t27[0], x14_0[0])]);
			let t29 = words1(t28);
			stj_u32(t26, t2, |j| (x5 as *mut u32).add(t29[j] as usize) as *mut u8);
		}
		let t30 = splat(x9);
		let t31: R<1> = R([vaddq_u32(t30[0], x14_0[0])]);
		let t32 = splat(x7);
		let t33: R<1> = R([vcgeq_u32(t31[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(x13[0], t33[0])]);
		let mut t35 = Z1;
		let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
		let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
		{
			t35 = R([vbslq_u32(t36[0], t2[0], t35[0])]);
		}
		{
			let t38 = splat(4294967295u32);
			t35 = R([vbslq_u32(t37[0], t38[0], t35[0])]);
		}
		x15 = i6bb0a54df7032608(l, lid0, live, t35, x6, x7, arg8);
		let t39: u32;
		if ((x15) != (4294967295u32)) {
			t39 = x15;
		} else {
			let t40: u32;
			if (((x10).wrapping_add(x7)) < (x11)) {
				t40 = x10.wrapping_add(x7);
			} else {
				t40 = x11;
			}
			t39 = t40;
		}
		let t41 = splat(t39);
		x10 = ia87517d7e8824567(l, lid0, live, t41, x6, arg8);
		let t42 = splat(x9);
		let t43: R<1> = R([vaddq_u32(t42[0], x14_4[0])]);
		let t44 = splat(x7);
		let t45: R<1> = R([vcltq_u32(t43[0], t44[0])]);
		let mut t46 = Z1;
		let t47: R<1> = R([vandq_u32(live[0], t45[0])]);
		let t48: R<1> = R([vbicq_u32(live[0], t45[0])]);
		{
			let t49 = splat(x9);
			let t50: R<1> = R([vaddq_u32(t49[0], x14_4[0])]);
			t46 = R([vbslq_u32(t47[0], t50[0], t46[0])]);
		}
		{
			let t51 = splat(x7);
			t46 = R([vbslq_u32(t48[0], t51[0], t46[0])]);
		}
		x9 = ia87517d7e8824567(l, lid0, live, t46, x6, arg8);
	}
	i20df2760bcb5ce2d(l, lid0, live);
	res = (x10 as u64).wrapping_shl(32u64 as u32) | (x9 as u64);
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d881ea48724f194(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t2[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5: R<1> = R([vcltq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t8 = splat(192u32);
			let t9: R<1> = R([vorrq_u32(t8[0], t7[0])]);
			let t10 = splat(63u32);
			let t11: R<1> = R([vandq_u32(x0[0], t10[0])]);
			let t12: R<1> = R([vorrq_u32(t0[0], t11[0])]);
			let t13: R<1> = R([vshlq_u32(t12[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t14: R<1> = R([vorrq_u32(t9[0], t13[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t6[0], t14[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t15 = splat(2u32);
			res = R([vbslq_u32(t6[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17: R<1> = R([vcltq_u32(x0[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
			if any(&t18) {
				let t19: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t20 = splat(224u32);
				let t21: R<1> = R([vorrq_u32(t20[0], t19[0])]);
				let t22: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t23 = splat(63u32);
				let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
				let t25: R<1> = R([vorrq_u32(t0[0], t24[0])]);
				let t26: R<1> = R([vshlq_u32(t25[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
				let t28: R<1> = R([vandq_u32(x0[0], t23[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t27[0], t30[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t18[0], t31[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t32 = splat(3u32);
				res = R([vbslq_u32(t18[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			if any(&live) {
				let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t34 = splat(240u32);
				let t35: R<1> = R([vorrq_u32(t34[0], t33[0])]);
				let t36: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t37 = splat(63u32);
				let t38: R<1> = R([vandq_u32(t36[0], t37[0])]);
				let t39: R<1> = R([vorrq_u32(t0[0], t38[0])]);
				let t40: R<1> = R([vshlq_u32(t39[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t41: R<1> = R([vorrq_u32(t35[0], t40[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t43: R<1> = R([vandq_u32(t42[0], t37[0])]);
				let t44: R<1> = R([vorrq_u32(t0[0], t43[0])]);
				let t45: R<1> = R([vshlq_u32(t44[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t46: R<1> = R([vorrq_u32(t41[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(x0[0], t37[0])]);
				let t48: R<1> = R([vorrq_u32(t0[0], t47[0])]);
				let t49: R<1> = R([vshlq_u32(t48[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t50: R<1> = R([vorrq_u32(t46[0], t49[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t50[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t51 = splat(4u32);
				res = R([vbslq_u32(live[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_rows_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dbd28fc899b0f43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = icfa297f5b042d1cb(l, lid0, live, x0, x4, x6);
	x9 = i5c06cd8fdc5c23b4(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7de911ca8cf700d8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 32], x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = if247f00e12432f3f(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e1668ab4e4b1090(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = ifbf29e6a87ce9f48(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4: R<1> = R([vaddq_u32(x8[0], t3[0])]);
			let t5 = splat64(0u64);
			let t6 = words1(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z1;
		let t8: R<1> = R([vaddq_u32(x8[0], t7[0])]);
		let t9 = splat(x4);
		let t10 = words1(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12: R<1> = R([vaddq_u32(x8[0], t11[0])]);
		let t13 = words1(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words1(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19: R<1> = R([vaddq_u32(x8[0], t18[0])]);
		let t20 = splat(t17);
		let t21 = words1(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
		let t24 = splat(256u32);
		let t25: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i9e8c38cba9212e07(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			let t31 = i9e8c38cba9212e07(l, lid0, live, x6);
			t26 = splat(t31);
		}
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t26);
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				i1f036dd376d92b34(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], x3, x4, t35[j]);
			}
		} else {
			ib352bf18e54ac6a3(l, lid0, live, x0, t23, t25, x3, x4, t26);
		}
		x10 = t7;
		x10 = splat(4u32);
		let t37 = splat(72u32);
		let t38: R<1> = R([vaddq_u32(x8[0], t37[0])]);
		let t39: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t40 = splat(x4.wrapping_mul(776u32));
		let t41: R<1> = R([vaddq_u32(t39[0], t40[0])]);
		let t42 = splat(6u32);
		i6568521ce788521f(l, lid0, live, x0, t38, t41, &mut x10, 1u32, t42);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `keys_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e18a80d14e51ea7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 216] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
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
	x2 = icc6aaa53443cdadb(l, lid0, live, x0);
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

/// `ch_loc_fcol`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6f951f51af87ab(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0 & 255u32;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e8ff1caf6def2b8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = (x1 as *const u32).read_unaligned();
	let mut t0: bool = x2 < a0;
	if t0 {
		t0 = ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as i32) == 123i32;
	}
	if t0 {
		x3 = x2.wrapping_add(1u32);
		x4 = x3;
		loop {
			let mut t1: bool = x4 < a0;
			if t1 {
				t1 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
			}
			if !t1 { break; }
			let t2 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t3: u32;
		if ((x4) < (a0)) {
			t3 = x4.wrapping_add(1u32);
		} else {
			t3 = x4;
		}
		x5 = t3;
	} else {
		x3 = x2;
		let t4 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, x2, a0, 4u32);
		x5 = t4;
		x4 = t4;
		if ((x4) == (4294967295u32)) {
			res = 4294967295u32;
			return res;
		}
	}
	x6 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, x3, x4);
	(x1 as *mut u32).write_unaligned(x5);
	if ((x6) == (4294967295u32)) {
		res = 4294967295u32;
		return res;
	}
	let mut t5: bool = x6 >= 55296u32;
	if t5 {
		t5 = x6 < 56320u32;
	}
	let mut t6: bool = t5;
	if t6 {
		t6 = x5.wrapping_add(1u32) < a0;
	}
	let mut t7: bool = t6;
	if t7 {
		t7 = ((a1.wrapping_add((x5 as u64) as usize) as *const u8).read_unaligned() as i32) == 92i32;
	}
	let mut t8: bool = t7;
	if t8 {
		t8 = ((a1.wrapping_add((x5.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as i32) == 117i32;
	}
	if t8 {
		x7 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, x5.wrapping_add(2u32), a0, 4u32);
		let t9: u32;
		if ((x7) == (4294967295u32)) {
			t9 = 4294967295u32;
		} else {
			t9 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, x5.wrapping_add(2u32), x7);
		}
		x8 = t9;
		let mut t10: bool = x8 >= 56320u32;
		if t10 {
			t10 = x8 < 57344u32;
		}
		if t10 {
			(x1 as *mut u32).write_unaligned(x7);
			res = 65536u32.wrapping_add(x6.wrapping_sub(55296u32).wrapping_shl(10u32 as u32)).wrapping_add(x8.wrapping_sub(56320u32));
			return res;
		}
	}
	let t11 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), x6);
	let t12: u32;
	if t11 {
		t12 = x6;
	} else {
		t12 = 4294967295u32;
	}
	res = t12;
	return res;
}

/// `room_of_room_of_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e96ac485cf77e6b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<1>; 9] = [Z1; 9];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = 0u32;
	x21 = 0u32;
	loop {
		if !(x21 < 9u32) { break; }
		let t15 = x21 as usize;
		let t16 = Z1;
		x19[t15] = t16;
		let t17 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = i2f8ba3661375c634(l, lid0, x16);
	x23 = x9;
	loop {
		let t18 = iota(x23);
		let t19 = splat(x22);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		if !all(&t20) { break; }
		let t21 = id58c46b49e6c4cec(l, lid0, splat(u32::MAX), x16, x23);
		let t22: R<1> = R([t21[0]]);
		let t23 = splat(u32::MAX);
		i2e84f57bfd1057f1(l, lid0, t23, x15, t22, &mut x19);
		x23 = x23.wrapping_add(x10);
	}
	let mut t24 = live;
	loop {
		let t25 = iota(x23);
		let t26 = splat(x22);
		let t27: R<1> = R([vcltq_u32(t25[0], t26[0])]);
		t24 = R([vandq_u32(t24[0], t27[0])]);
		if !any(&t24) { break; }
		let t28: R<2>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 16];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ic7474d6b40a5db1b(l, lid0, x16, x23.wrapping_add(j as u32));
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			t28 = id58c46b49e6c4cec(l, lid0, t24, x16, x23);
		}
		let t34: R<1> = R([t28[0]]);
		i2e84f57bfd1057f1(l, lid0, t24, x15, t34, &mut x19);
		let t35: R<1> = R([vandq_u32(t24[0], live[0])]);
		x23 = x23.wrapping_add(x10);
	}
	x20 = (x17.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	x24 = 0u32;
	loop {
		if !(x24 < 9u32) { break; }
		let t36 = x24 as usize;
		x25 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x19[t36], x9, x10, arg8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t37 = iota(x9);
			let t38 = Z1;
			let t39: R<1> = R([vceqq_u32(t37[0], t38[0])]);
			let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
			{
				if any(&t40) { (x18.wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x24)) as u64) as usize) as *mut u64).write_unaligned((x25 as u64).wrapping_add(x20 as u64)); }
			}
		}
		let t41 = x24;
		x24 = x24.wrapping_add(1u32);
	}
}

/// `px_word`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eaadaf05cc83777(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i6014be497089977a(l, lid0, live, x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = splat(5u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x2[0])]);
	let t5 = splat(x3);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vmulq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vaddq_u32(t2[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = x0 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `k0_is_statement`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eaf2568c14935ad(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z1;
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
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
				let t9 = id8b8bfbcf8188c29(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t11 = splat64(x0.wrapping_add(40usize) as usize as u64);
			t5 = i73081624b45a9101(l, lid0, t3, t10, t11, t0);
		}
		let t12: R<1> = R([vceqq_u32(t5[0], t1[0])]);
		t4 = R([vbslq_u32(t3[0], t12[0], t4[0])]);
	}
	let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t14: R<1> = t4;
	if any(&t13) {
		let t15: R<1>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 8];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ie2a2cba7e0a1fbb0(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t15 = ic4129425cb16892e(l, lid0, t13, t20, t0);
		}
		t14 = R([vbslq_u32(t13[0], t15[0], t14[0])]);
	}
	res = t14;
	return res;
}

/// `drop_parts_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f08118bd779644b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wave_head_settle_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4a136e325143d7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `consolidate_digests_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f51195f2d5f0254(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `own_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f67053ae8df059c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 80]; 8] {
	let mut x2 = [[0u8; 80]; 8];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 80));
	let t3 = i90a502af94061c4f(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words1(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 80));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words1(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 80));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 48);
	let t11 = ia88c326129157283(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words1(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 80));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 48);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vshrq_n_u32::<31>(t20[0])]);
	let t22 = words1(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 80));
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 48); } }
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `ic_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i800022d4b7c7e079(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = shr64(x1, 6u64 as u32);
	x3 = R([t0[0]]);
	let t1 = splat(63u32);
	x4 = R([vandq_u32(x1[0], t1[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x5 = lda_u64(t5, live);
	let t6: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	x6 = lda_u64(t9, live);
	let t10: R<1> = R([x4[0]]);
	let t11 = shrv64(x5, t10);
	let t12 = shl64(x6, 1u64 as u32);
	let t13: R<1> = R([vsubq_u32(t1[0], x4[0])]);
	let t14: R<1> = R([t13[0]]);
	let t15 = shlv64(t12, t14);
	let t16 = t11 | t15;
	res = t16 & x2;
	return res;
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802454d4e888592b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8026420230558169(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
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
		let t3 = i37ae1cf35897c937(l, lid0, t0, x0, x3);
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

/// `item_digest`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8060aeab4955aeb1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = i4dd560d257a0a1c8(l, lid0, t0, x0b, x0i, x1, t3);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(t4);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t7[8 + j] as u64) << 32 | t7[j] as u64, (t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12: u64 = t11;
				t9[j] = t12 as u32;
				t9[8 + j] = (t12 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			let t13 = splat64(0u64);
			t5 = i9746db4fcee249a6(l, lid0, t0, t13, 0u32, x2, t4);
		}
		x2 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t5[r], x2[r])));
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t15 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t16 = splat64(0u64);
	let t17 = splat64(24301u64);
	res = i9746db4fcee249a6(l, lid0, live, t16, 0u32, x2, t17);
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80bbb10da8387740(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8febe6eb7063e3f2(l, lid0, live, x0b, x0i, x1);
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
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = i802454d4e888592b(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			let t22 = splat(5u32);
			t15 = i8662c43f4e55a1aa(l, lid0, live, t14, x3, t22);
		}
		let t23: R<1> = R([t15[0]]);
		x4 = R([vaddq_u32(t7[0], t23[0])]);
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[1]);
			}
			t26 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			let t33 = splat(3u32);
			t26 = i8662c43f4e55a1aa(l, lid0, live, t25, x3, t33);
		}
		x5 = R([t26[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t34 = live;
		loop {
			let t35: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t34 = R([vandq_u32(t34[0], t35[0])]);
			if !any(&t34) { break; }
			let t36: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t36[0], vdupq_n_s32(-1))]);
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			if7e9bece56f26c96(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<2>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[1]);
				}
				t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
			} else {
				let t48 = splat(1u32);
				t41 = i8662c43f4e55a1aa(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<1> = R([t41[0]]);
			let t50: R<1> = R([vcltq_u32(t49[0], x2[0])]);
			let t51: R<1> = R([vandq_u32(t34[0], t50[0])]);
			{
				let t52 = splat(1u32);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				x6 = R([vbslq_u32(t51[0], t53[0], x6[0])]);
			}
			let t54: R<1> = R([vbicq_u32(t34[0], t50[0])]);
			{
				x7 = R([vbslq_u32(t54[0], x8[0], x7[0])]);
			}
		}
		let t55: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t56: R<1> = R([vcltq_u32(x6[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
		let mut t58: R<1> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
			let t61: R<2>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t60);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[1]);
				}
				t61 = core::mem::transmute::<[u32; 16], R<2>>(t65);
			} else {
				let t68 = splat(1u32);
				t61 = i8662c43f4e55a1aa(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<1> = R([t61[0]]);
			let t70: R<1> = R([vceqq_u32(t69[0], x2[0])]);
			t58 = R([vbslq_u32(t57[0], t70[0], t58[0])]);
		}
		res = R([vbslq_u32(live[0], t58[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `i128_bottom`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80c55c8148687ae7(l: &Launch, lid0: u32, k: R<1>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = 0u64;
	x0_8 = (-9223372036854775807i64).wrapping_sub(1i64);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}


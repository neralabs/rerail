//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_pv_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ebb9e04c1780d69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(24u64 as usize) as *const u8, t4, 128);
		let t6 = ix_on(t2, t3);
		let t7 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t6, 128);
		let t8: R<1>;
		let t9 = bits(&t2);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 8u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t8 = ie9dee7158312ecf0(l, lid0, t2, x1, t7, 8u32);
		}
		let t15: R<1>;
		let t16 = bits(&t2);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t5);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t8);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iadde0ac8f89b6898(l, lid0, splat(u32::MAX), t17[j], t18[j], 2u32);
				t19[j] = t21;
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			let t22 = splat(2u32);
			t15 = i26abf1004aef0cc2(l, lid0, t2, t5, t8, t22);
		}
		let t23 = cat_w(lo(t15), Z1);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t23[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = i4c6595f5d51c0e0e(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t24 = splat(4294967295u32);
		let t25: R<1> = R([vcneq_u32(x4[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			let t27 = iota(x2i);
			let t28 = ix_on(t26, t27);
			let t29 = ld_u32(x2b.wrapping_add(24u64 as usize) as *const u8, t28, 128);
			let t30: R<1>;
			let t31 = bits(&t26);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t34 = [0u32; 16];
				let mut t35 = t31;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], 8u32);
					t34[j] = t36;
				}
				t30 = core::mem::transmute::<[u32; 16], R<1>>(t34);
			} else {
				t30 = ie9dee7158312ecf0(l, lid0, t26, x1, x4, 8u32);
			}
			let t37: R<1>;
			let t38 = bits(&t26);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
				let mut t41 = [0u32; 16];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = iadde0ac8f89b6898(l, lid0, splat(u32::MAX), t39[j], t40[j], 0u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				let t44 = Z1;
				t37 = i26abf1004aef0cc2(l, lid0, t26, t29, t30, t44);
			}
			let t45 = cat_w(lo(t37), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t26[0], t45[r], res[r])));
			live = R([vbicq_u32(live[0], t26[0])]);
		}
		if any(&live) {
			let t46 = splat64(a0 as usize as u64);
			let t47 = splat(a1);
			let t48 = splat(5u32);
			let t49 = i35c2d45e0abb7129(l, lid0, live, t46, t47, x3, t48);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_outputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ec192b50a160f87(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i530c0a62a65041a1(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 16];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t26 = icd90e39e546fe129(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ia5cf6af0419e359e(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = i0aaae42362add7bd(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t39: R<1>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 16];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i5eb6b67aede8ef98(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = ib8681efe2f9a178c(l, lid0, live, arg0, x2, x13, x3, a0);
			let t49: R<2>;
			let t50 = bits(&live);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t52 = [0u32; 32];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 32], R<2>>(t52);
			} else {
				t49 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t49;
			x16 = t32;
			let mut t56: bool = x10 == 1u32;
			if !t56 {
				t56 = x10 == 2u32;
			}
			if t56 {
				let t57: R<1>;
				let t58 = bits(&live);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t59[j]);
						t60[j] = t62;
					}
					t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
				} else {
					let t63 = splat64(x1 as usize as u64);
					t57 = iad5df55d7c5124bd(l, lid0, live, t63, x9);
				}
				x17 = t57;
				let t64: R<2>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t68 = [0u32; 32];
					let mut t69 = t65;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t71 = i8a647a08e195b331(l, lid0, x1, t70, ((t66[16 + j] as u64) << 32 | t66[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t71[0]);
						t68[16 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 32], R<2>>(t68);
				} else {
					let t72 = iota(0u32);
					let t73: R<1> = R([vmulq_u32(t72[0], vdupq_n_u32(176))]);
					let t74: R<1> = R([vmulhiq_u32(t72[0], vdupq_n_u32(176))]);
					let t75 = cat_w(lo(t73), lo(t74));
					let t76 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t75;
					let t77 = cat_w(lo(t76), hi(t76));
					t64 = ia907a14ede8fea47(l, lid0, live, x1, t77, x15, x7, x8, x9);
				}
				x18 = t64;
				x19 = R([x18[0]]);
				let t78 = shr64(x18, 32u64 as u32);
				x20 = R([t78[0]]);
				let t79: R<1>;
				let t80 = bits(&live);
				if t80.count_ones() <= 2 {
					let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut t83 = [0u32; 16];
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t86 = i5e9ed02f9de2f17a(l, lid0, splat(u32::MAX), t85, t81[j], t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t86[0]);
					}
					t79 = core::mem::transmute::<[u32; 16], R<1>>(t83);
				} else {
					t79 = i4c123492375bce8f(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x20, x19);
				}
				x21 = t79;
				let mut t87 = live;
				loop {
					let t88 = splat(4294967295u32);
					let t89: R<1> = R([vcneq_u32(x21[0], t88[0])]);
					t87 = R([vandq_u32(t87[0], t89[0])]);
					if !any(&t87) { break; }
					let t90: R<1>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let t92 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t93 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let t94 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t95 = [0u32; 16];
						let mut t96 = t91;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t98 = icedc9cfe61895f5a(l, lid0, x1, t97, ((t92[16 + j] as u64) << 32 | t92[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t93[j], t94[j]);
							t95[j] = vgetq_lane_u32::<0>(t98[0]);
						}
						t90 = core::mem::transmute::<[u32; 16], R<1>>(t95);
					} else {
						let t99 = iota(0u32);
						let t100: R<1> = R([vmulq_u32(t99[0], vdupq_n_u32(176))]);
						let t101: R<1> = R([vmulhiq_u32(t99[0], vdupq_n_u32(176))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						t90 = ife0db42f89d8e1b6(l, lid0, t87, x1, t104, x15, x7, x8, x9, x21);
					}
					let t105: R<1> = R([vandq_u32(t87[0], t90[0])]);
					{
						let t106 = ne64(x11, splat64(0u64));
						let t107: R<1> = R([vandq_u32(t105[0], t106[0])]);
						{
							let t108: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t109 = bits(&t107);
							if t109.count_ones() <= 2 {
								let t110 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
								let t111 = core::mem::transmute::<R<1>, [u32; 16]>(t108);
								let t112 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
								let mut t114 = t109;
								while t114 != 0 {
									let j = t114.trailing_zeros() as usize;
									t114 &= t114 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t110[16 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8, t111[j], 1i32, t112[j], t113[j]);
								}
							} else {
								let t115 = splat64(x7 as usize as u64);
								let t116 = iota(x8);
								let t117 = splat(1i32 as u32);
								i530c0a62a65041a1(l, lid0, t107, t115, t116, x11, t108, t117, x17, x21);
							}
						}
						let t118 = x16;
						x16 = R([vsubq_u32(x16[0], t105[0])]);
					}
					let t119: R<1> = R([vandq_u32(t87[0], live[0])]);
					let t120: R<1>;
					let t121 = bits(&t119);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let t123 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let t124 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t125 = [0u32; 16];
						let mut t126 = t121;
						while t126 != 0 {
							let j = t126.trailing_zeros() as usize;
							t126 &= t126 - 1;
							let t127: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t128 = icbd7fe5bc57616cd(l, lid0, splat(u32::MAX), t127, t122[j], t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t128[0]);
						}
						t120 = core::mem::transmute::<[u32; 16], R<1>>(t125);
					} else {
						let t129 = iota(0u32);
						let t130: R<1> = R([vmulq_u32(t129[0], vdupq_n_u32(176))]);
						let t131: R<1> = R([vmulhiq_u32(t129[0], vdupq_n_u32(176))]);
						let t132 = cat_w(lo(t130), lo(t131));
						let t133 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t132;
						let t134 = cat_w(lo(t133), hi(t133));
						t120 = idb067ffc786e3db7(l, lid0, t119, t134, x20, x19, x21);
					}
					x21 = t120;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t135: R<2>;
					let t136 = bits(&live);
					if t136.count_ones() <= 2 {
						let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t138 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t139 = [0u32; 32];
						let mut t140 = t136;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t142 = i8a647a08e195b331(l, lid0, x1, t141, ((t137[16 + j] as u64) << 32 | t137[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t138[j]);
							t139[j] = vgetq_lane_u32::<0>(t142[0]);
							t139[16 + j] = vgetq_lane_u32::<0>(t142[1]);
						}
						t135 = core::mem::transmute::<[u32; 32], R<2>>(t139);
					} else {
						let t143 = iota(0u32);
						let t144: R<1> = R([vmulq_u32(t143[0], vdupq_n_u32(176))]);
						let t145: R<1> = R([vmulhiq_u32(t143[0], vdupq_n_u32(176))]);
						let t146 = cat_w(lo(t144), lo(t145));
						let t147 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t146;
						let t148 = cat_w(lo(t147), hi(t147));
						t135 = ia907a14ede8fea47(l, lid0, live, x1, t148, x15, x7, x8, x9);
					}
					x23 = t135;
					x24 = R([x23[0]]);
					let t149 = shr64(x23, 32u64 as u32);
					x25 = R([t149[0]]);
					let t150: R<1>;
					let t151 = bits(&live);
					if t151.count_ones() <= 2 {
						let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t154 = [0u32; 16];
						let mut t155 = t151;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t157 = i5e9ed02f9de2f17a(l, lid0, splat(u32::MAX), t156, t152[j], t153[j]);
							t154[j] = vgetq_lane_u32::<0>(t157[0]);
						}
						t150 = core::mem::transmute::<[u32; 16], R<1>>(t154);
					} else {
						t150 = i4c123492375bce8f(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x25, x24);
					}
					x26 = t150;
					let mut t158 = live;
					let mut t159 = Z1;
					loop {
						let t160 = splat(4294967295u32);
						let t161: R<1> = R([vcneq_u32(x26[0], t160[0])]);
						t158 = R([vandq_u32(vbicq_u32(t158[0], t159[0]), t161[0])]);
						if !any(&t158) { break; }
						let t162: R<1>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let t164 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
							let t165 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let t166 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t167 = [0u32; 16];
							let mut t168 = t163;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t170 = icedc9cfe61895f5a(l, lid0, x1, t169, ((t164[16 + j] as u64) << 32 | t164[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t165[j], t166[j]);
								t167[j] = vgetq_lane_u32::<0>(t170[0]);
							}
							t162 = core::mem::transmute::<[u32; 16], R<1>>(t167);
						} else {
							let t171 = iota(0u32);
							let t172: R<1> = R([vmulq_u32(t171[0], vdupq_n_u32(176))]);
							let t173: R<1> = R([vmulhiq_u32(t171[0], vdupq_n_u32(176))]);
							let t174 = cat_w(lo(t172), lo(t173));
							let t175 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t174;
							let t176 = cat_w(lo(t175), hi(t175));
							t162 = ife0db42f89d8e1b6(l, lid0, t158, x1, t176, x15, x7, x8, x9, x26);
						}
						let t177: R<1> = R([vandq_u32(t158[0], t162[0])]);
						if any(&t177) {
							let t178 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t177[0], t178[0], x22[0])]);
							t159 = R([vorrq_u32(t159[0], t177[0])]);
						}
						let t179: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t159[0])]);
						let t180: R<1>;
						let t181 = bits(&t179);
						if t181.count_ones() <= 2 {
							let t182 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t183 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t184 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t185 = [0u32; 16];
							let mut t186 = t181;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t188 = icbd7fe5bc57616cd(l, lid0, splat(u32::MAX), t187, t182[j], t183[j], t184[j]);
								t185[j] = vgetq_lane_u32::<0>(t188[0]);
							}
							t180 = core::mem::transmute::<[u32; 16], R<1>>(t185);
						} else {
							let t189 = iota(0u32);
							let t190: R<1> = R([vmulq_u32(t189[0], vdupq_n_u32(176))]);
							let t191: R<1> = R([vmulhiq_u32(t189[0], vdupq_n_u32(176))]);
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							t180 = idb067ffc786e3db7(l, lid0, t179, t194, x25, x24, x26);
						}
						x26 = t180;
					}
					let t195: R<1>;
					let t196 = bits(&live);
					if t196.count_ones() <= 2 {
						let t197 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t198 = [0u32; 16];
						let mut t199 = t196;
						while t199 != 0 {
							let j = t199.trailing_zeros() as usize;
							t199 &= t199 - 1;
							let t200 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t197[j]);
							t198[j] = if t200 { u32::MAX } else { 0 };
						}
						t195 = core::mem::transmute::<[u32; 16], R<1>>(t198);
					} else {
						let t201 = splat64(x1 as usize as u64);
						t195 = i9b718872bf565273(l, lid0, live, t201, x9);
					}
					let t202: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t203: R<1> = R([vshrq_n_u32::<31>(t195[0])]);
					let t204: R<1> = R([vcneq_u32(t202[0], t203[0])]);
					let mut t205 = Z1;
					let t206: R<1> = R([vandq_u32(live[0], t204[0])]);
					let t207: R<1> = R([vbicq_u32(live[0], t204[0])]);
					{
						let t208 = splat(1u32);
						t205 = R([vbslq_u32(t206[0], t208[0], t205[0])]);
					}
					{
						t205 = R([vbslq_u32(t207[0], t32[0], t205[0])]);
					}
					x16 = t205;
				} else {
					let t209: R<1>;
					let t210 = bits(&live);
					if t210.count_ones() <= 2 {
						let t211 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t213 = [0u32; 16];
						let mut t214 = t210;
						while t214 != 0 {
							let j = t214.trailing_zeros() as usize;
							t214 &= t214 - 1;
							let t215: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t216 = i4358bade613c7b38(l, lid0, x1, t215, ((t211[16 + j] as u64) << 32 | t211[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t212[j]);
							t213[j] = vgetq_lane_u32::<0>(t216[0]);
						}
						t209 = core::mem::transmute::<[u32; 16], R<1>>(t213);
					} else {
						let t217 = iota(0u32);
						let t218: R<1> = R([vmulq_u32(t217[0], vdupq_n_u32(176))]);
						let t219: R<1> = R([vmulhiq_u32(t217[0], vdupq_n_u32(176))]);
						let t220 = cat_w(lo(t218), lo(t219));
						let t221 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t220;
						let t222 = cat_w(lo(t221), hi(t221));
						t209 = i9dab7b0a4c001d9a(l, lid0, live, x1, t222, x15, x7, x8, x9);
					}
					let mut t223 = Z1;
					let t224: R<1> = R([vandq_u32(live[0], t209[0])]);
					let t225: R<1> = R([vbicq_u32(live[0], t209[0])]);
					{
						let t226 = splat(1u32);
						t223 = R([vbslq_u32(t224[0], t226[0], t223[0])]);
					}
					{
						t223 = R([vbslq_u32(t225[0], t32[0], t223[0])]);
					}
					x16 = t223;
				}
				let t227 = splat(1u32);
				let t228: R<1> = R([vceqq_u32(x16[0], t227[0])]);
				let t229 = ne64(x11, splat64(0u64));
				let t230: R<1> = R([vandq_u32(t228[0], t229[0])]);
				let t231: R<1> = R([vandq_u32(live[0], t230[0])]);
				{
					let t232 = bits(&t231);
					if t232.count_ones() <= 2 {
						let t233 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
						let t234 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t235 = t232;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t233[16 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t236 = splat64(x7 as usize as u64);
						let t237 = iota(x8);
						let t238 = splat(1i32 as u32);
						let t239 = splat(4294967295u32);
						i530c0a62a65041a1(l, lid0, t231, t236, t237, x11, x12, t238, t239, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_xemit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ec39ff1abd81295(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 120);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 120);
		let t7: R<1> = R([vaddq_u32(x5[0], x6[0])]);
		let t8 = ix_on(t1, t2);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 120);
		let t10: R<1>;
		let t11 = bits(&t1);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = t16;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t10 = iad5df55d7c5124bd(l, lid0, t1, t9, x1);
		}
		let t17 = bits(&t1);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t4);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t25 = t17;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				i98747490a51aa722(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j] as i32, t23[j], t24[j]);
			}
		} else {
			i530c0a62a65041a1(l, lid0, t1, t4, t6, x4, t7, x3, t10, x2);
		}
	}
	let t26 = splat(1u32);
	res = R([vaddq_u32(x6[0], t26[0])]);
	return res;
}

/// `wv_chain_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3efa102eeb2d1d20(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(520u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = x0 + cat_w(t5, Z1);
	res = lda_u32(t6, live);
	return res;
}

/// `rel_own_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f17f166ad8bc938(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u32(t5, live);
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f3d0f5a6222a72b(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = if25b9c76dd020968(l, lid0, splat(u32::MAX), x0, x1);
	let t1 = iota(0u32);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t1, 24);
	let t2 = addrs_w(x3_0, splat(u32::MAX));
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t1, 24);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t1, 24);
	let t3 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), x0, x1);
	let t4 = splat(46u32);
	let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t7 = splat(2u32);
	let t8: R<1> = R([vcltq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([x3_8[0]]);
	let t11 = x3_0 + cat_w(t10, Z1);
	let t12 = lda_u8(t11, splat(u32::MAX));
	let t13 = splat(34i32 as u32);
	let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vorrq_u32(t9[0], t14[0])]);
	let t16 = splat(1u32);
	let t17: R<1> = R([vsubq_u32(x3_12[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = x3_0 + cat_w(t18, Z1);
	let t20 = lda_u8(t19, splat(u32::MAX));
	let t21: R<1> = R([vcneq_u32(t20[0], t13[0])]);
	let t22: R<1> = R([vorrq_u32(t15[0], t21[0])]);
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t22[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t24 = addrs_w(x4_0, live);
		let t25 = Z1;
		x4_8 = t25;
		x4_12 = t25;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t26 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t16[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t16[0])]);
		x4_16 = 1i32 != 0;
		let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
		let t28 = bits(&live);
		if t28 != 0 { let j = 31 - t28.leading_zeros() as usize; (x2 as *mut *const u8).write_unaligned(((t27[16 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8); }
		let t29 = bits(&live);
		if t29 != 0 {
		    let j = 31 - t29.leading_zeros() as usize;
		    (x2.wrapping_add(8) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4_8)[j]);
		}
		let t30 = bits(&live);
		if t30 != 0 {
		    let j = 31 - t30.leading_zeros() as usize;
		    (x2.wrapping_add(12) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4_12)[j]);
		}
		if any(&live) { (x2.wrapping_add(16) as *mut bool).write_unaligned(x4_16); }
		if any(&live) { (x2.wrapping_add(17) as *mut u8).write_unaligned(x4_17); }
		if any(&live) { (x2.wrapping_add(18) as *mut u16).write_unaligned(x4_18); }
		if any(&live) { (x2.wrapping_add(20) as *mut u32).write_unaligned(x4_20); }
		let mut t31 = [[0u8; 24]; 16];
		let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
		let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
		let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
		for j in 0..16 { (t31[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8); (t31[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t31[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t31[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t31[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t31[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t31[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t35: R<1>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let mut t37 = [0u32; 16];
			let mut t38 = t36;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39: *const u8 = ((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t40 = i6e5766a3a7982b13(l, lid0, splat(u32::MAX), t39);
				t37[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t37);
		} else {
			t35 = i177fc53c00029a23(l, lid0, live, t31.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t35[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f69060f908daa37(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i85fc557365553277(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x2);
	let t0 = i85fc557365553277(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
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

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f6cf31972c6f5ce(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5f0fe974c520be0a(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `po_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f84f0e5ce34fece(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(x2);
	let t1 = iab1badfde76e3b42(l, lid0, live, x0, x1b, x1i, t0, &mut x3, &mut x4);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t5[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		let mut t7 = Z1;
		let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
		let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
		{
			t7 = R([vbslq_u32(t8[0], x4[0], t7[0])]);
		}
		{
			t7 = R([vbslq_u32(t9[0], x3[0], t7[0])]);
		}
		x5 = t7;
		let t10: R<1> = R([vceqq_u32(x5[0], t2[0])]);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat64(0u64);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t14[r], t11[r])));
		}
		if any(&t13) {
			let t15: R<2>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t18 = [0u32; 32];
				let mut t19 = t16;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i24e6915a2d67f2fa(l, lid0, splat(u32::MAX), a0, t17[j], 0u64, 0u32);
					t18[j] = vgetq_lane_u32::<0>(t20[0]);
					t18[16 + j] = vgetq_lane_u32::<0>(t20[1]);
				}
				t15 = core::mem::transmute::<[u32; 32], R<2>>(t18);
			} else {
				let t21 = splat64(0u64);
				let t22 = Z1;
				t15 = ifc1c6fe76d630537(l, lid0, t13, a0, x5, t21, t22);
			}
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t15[r], t11[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f926715c4274649(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = ibe52f8ac600b8d44(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x5[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9: R<1> = R([vcltq_u32(t8[0], x5[0])]);
			let t10: R<1> = R([vandq_u32(t9[0], t1[0])]);
			if !any(&t10) { break; }
			let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t12 = splat(255u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([t13[0]]);
			let t15 = shl64(cat_w(t14, Z1), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t16[r], x2[r])));
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<2>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t21 = [0u32; 32];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t19[16 + j] as u64) << 32 | t19[j] as u64, (t20[16 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[16 + j] = (t24 >> 32) as u32;
					}
					t17 = core::mem::transmute::<[u32; 32], R<2>>(t21);
				} else {
					t17 = i611fd4470fc4c518(l, lid0, t1, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t0[r], x2[r])));
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i611fd4470fc4c518(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i611fd4470fc4c518(l, lid0, live, x1, t27);
	return res;
}

/// `ukl_ctz32`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f9dd0dc5459cb1b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(32u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6: R<1> = R([vsubq_u32(t0[0], x0[0])]);
		let t7: R<1> = R([vandq_u32(x0[0], t6[0])]);
		let t8: R<1> = R([vclzq_u32(t7[0])]);
		let t9 = splat(31u32);
		let t10: R<1> = R([vsubq_u32(t9[0], t8[0])]);
		t2 = R([vbslq_u32(t4[0], t10[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `packed_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc027e268e943d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(136u32);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	res = t3 + cat_w(t6, Z1);
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i405ef4b22f35df6b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = id5de6e8fea7fc899(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `rr_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i407712e04a9c783a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i270dee02b6e87822(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i189c520515c550b7(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			t3 = ia45a258e9a0bef35(l, lid0, t0, x0, x3);
		}
		let t10 = splat(x2);
		let t11: R<1> = R([vceqq_u32(t3[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			res = R([vbslq_u32(t12[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t14: R<1>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t14 = i4cd3f952feb2586f(l, lid0, t13, x0, x1, x3);
		}
		x3 = t14;
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_w64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408024fafb680a6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t0[0])]);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408db8b59087e42e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i276c671bf3c0fa59(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i35bdedd5006cfd63(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t10 = splat(2u32);
	let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vorrq_u32(t8[0], t11[0])]);
	let t13: R<1> = R([x3_8[0]]);
	let t14 = x3_0 + cat_w(t13, Z1);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vorrq_u32(t12[0], t17[0])]);
	let t19 = splat(1u32);
	let t20: R<1> = R([vsubq_u32(x3_12[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = x3_0 + cat_w(t21, Z1);
	let t23 = lda_u8(t22, live);
	let t24: R<1> = R([vcneq_u32(t23[0], t16[0])]);
	let t25: R<1> = R([vorrq_u32(t18[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t26[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z1;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t19[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t19[0])]);
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
		let t35 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t35[j] != 0 { ((((t34[16 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 16];
		let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
		let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
		let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
		for j in 0..16 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 16];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i6e5766a3a7982b13(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
		} else {
			t46 = i177fc53c00029a23(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t46[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4098d356b0a3da14(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = i81ec57fa4bfb0930(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40bda95c6fbbf712(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14 = [[0u8; 208]; 16];
	let mut x28 = [[0u8; 208]; 16];
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z1; 27];
	let [mut x19, mut x30] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = Z1;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		res = R([vbslq_u32(t9[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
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
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 120);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 120);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 120);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 120);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
				let mut t41 = [0u32; 16];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = ib7942784f7b0431c(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 120);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t61 = [0u32; 16];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t64 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t57 = i5729ddc6d5959468(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t66: R<1> = R([vandq_u32(t21[0], t65[0])]);
			if any(&t66) {
				let t67: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let mut t68 = Z1;
				let t69: R<1> = R([vandq_u32(t66[0], t67[0])]);
				let t70: R<1> = R([vbicq_u32(t66[0], t67[0])]);
				if any(&t69) {
					let t71 = i1ff163f8ebbc9c33(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = R([vbslq_u32(t69[0], t71[0], t68[0])]);
				}
				{
					t68 = R([vbslq_u32(t70[0], t6[0], t68[0])]);
				}
				res = R([vbslq_u32(t66[0], t68[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t72: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 120);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 32]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 16], R<1>>(t79);
				} else {
					t75 = i4e7f85ed6c92bde8(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = R([vceqq_u32(t75[0], t82[0])]);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 120);
				let t85: R<1>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t89 = [0u32; 16];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
				} else {
					t85 = i5fc9e3d704c246fd(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92: R<1> = R([vceqq_u32(x10[0], t7[0])]);
				let t93: R<1> = R([vandq_u32(x9[0], t92[0])]);
				let t94: R<1> = R([vandq_u32(t72[0], t93[0])]);
				{
					res = R([vbslq_u32(t94[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t94[0])]);
				}
				let t95: R<1> = R([vandq_u32(t72[0], live[0])]);
				if any(&t95) {
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t95[0], x9[0])]);
					let t98: R<1> = R([vbicq_u32(t95[0], x9[0])]);
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 120);
						let t101: R<1>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<2>, [u32; 32]>(t100);
							let t104 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
							let mut t105 = [0u32; 16];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t103[16 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = core::mem::transmute::<[u32; 16], R<1>>(t105);
						} else {
							t101 = i1076c85d08a18ff8(l, lid0, t97, t100, x10);
						}
						t96 = R([vbslq_u32(t97[0], t101[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], t6[0], t96[0])]);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 120);
					let t110: R<1>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = core::mem::transmute::<R<2>, [u32; 32]>(t109);
						let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t114 = [0u32; 16];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t117 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t112[16 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = core::mem::transmute::<[u32; 16], R<1>>(t114);
					} else {
						t110 = i5729ddc6d5959468(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 120);
					let t120: R<1>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<2>, [u32; 32]>(t119);
						let t123 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t124 = [0u32; 16];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t122[16 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = core::mem::transmute::<[u32; 16], R<1>>(t124);
					} else {
						t120 = i4e7f85ed6c92bde8(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128: R<1> = R([vceqq_u32(t120[0], t127[0])]);
					let t129: R<1> = R([vandq_u32(t95[0], t128[0])]);
					let mut t130: R<1> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 120);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 120);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 120);
						let t137: R<1>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = core::mem::transmute::<R<2>, [u32; 32]>(t134);
							let t140 = core::mem::transmute::<R<1>, [u32; 16]>(t136);
							let mut t141 = [0u32; 16];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t139[16 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = core::mem::transmute::<[u32; 16], R<1>>(t141);
						} else {
							t137 = i5eb6b67aede8ef98(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<1> = R([t137[0]]);
						let t145 = t132 + cat_w(t144, Z1);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t146[0]), vreinterpretq_s32_u32(t147[0]))]);
						t130 = R([vbslq_u32(t129[0], t148[0], t130[0])]);
					}
					x13 = t130;
					let t149 = ib8c12666a18dc948(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = core::mem::transmute::<R<1>, [u32; 16]>(t95);
					for j in 0..16 { if t150[j] != 0 { core::ptr::copy(((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					if85d3255f789b9a0(l, lid0, t95, x0b, x0i, x14.as_mut_ptr() as *const u8, 0u32, x1, x5, x12);
					x15 = i096bc9f7df4d6733(l, lid0, t95, x14.as_mut_ptr() as *const u8, 0u32);
					let mut t151 = t95;
					loop {
						let t152: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t151 = R([vandq_u32(t151[0], t152[0])]);
						if !any(&t151) { break; }
						let mut t153 = Z1;
						let t154: R<1> = R([vandq_u32(t151[0], x9[0])]);
						let mut t155: R<1> = x9;
						if any(&t154) {
							let t156: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t157: R<1> = R([vbicq_u32(t154[0], t156[0])]);
							let mut t158: R<1> = t156;
							if any(&t157) {
								let t159 = ix_on(t157, t0);
								let t160 = ld_u64(x0b as *const u8, t159, 120);
								let t161 = ic8804ddb89aa1363(l, lid0, t157, t160, x10, x15);
								let t162: R<1> = R([vmvnq_u32(t161[0])]);
								t158 = R([vbslq_u32(t157[0], t162[0], t158[0])]);
							}
							t155 = R([vbslq_u32(t154[0], t158[0], t155[0])]);
						}
						let t163: R<1> = R([vandq_u32(t151[0], t155[0])]);
						if any(&t163) {
							t153 = R([vorrq_u32(t153[0], t163[0])]);
						}
						let t164: R<1> = R([vbicq_u32(vandq_u32(t151[0], live[0]), t153[0])]);
						if any(&t164) {
							let t165 = i629994d179595b30(l, lid0, t164, x0b, x0i, x1, x5, x7, x15);
							let t166: R<1> = R([vmvnq_u32(t165[0])]);
							let t167: R<1> = R([vandq_u32(t164[0], t166[0])]);
							if any(&t167) {
								t153 = R([vorrq_u32(t153[0], t167[0])]);
							}
							let t168: R<1> = R([vbicq_u32(vandq_u32(t164[0], live[0]), t153[0])]);
							if any(&t168) {
								let t169: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t170: R<1> = R([vandq_u32(t168[0], t169[0])]);
								let mut t171: R<1> = t169;
								if any(&t170) {
									let t172 = ix_on(t170, t0);
									let t173 = ld_u64(x0b as *const u8, t172, 120);
									let t174 = ix_on(t170, t0);
									let t175 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t174, 120);
									let t176 = if23dcb4de08aa0da(l, lid0, t170, t173, t175, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t177: R<1> = R([vmvnq_u32(t176[0])]);
									t171 = R([vbslq_u32(t170[0], t177[0], t171[0])]);
								}
								let t178: R<1> = R([vandq_u32(t168[0], t171[0])]);
								if any(&t178) {
									t153 = R([vorrq_u32(t153[0], t178[0])]);
								}
								let t179: R<1> = R([vbicq_u32(vandq_u32(t168[0], live[0]), t153[0])]);
								if any(&t179) {
									let t180: R<1>;
									let t181 = bits(&t179);
									if t181.count_ones() <= 2 {
										let t182 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t183 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
										let t184 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t185 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t186 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t187 = [0u32; 16];
										let mut t188 = t181;
										while t188 != 0 {
											let j = t188.trailing_zeros() as usize;
											t188 &= t188 - 1;
											let t189 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t182[j], t183[j], 1i32, ((t184[16 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j], t186[j]);
											t187[j] = t189;
										}
										t180 = core::mem::transmute::<[u32; 16], R<1>>(t187);
									} else {
										let t190 = splat(1i32 as u32);
										t180 = i3ec39ff1abd81295(l, lid0, t179, x0b, x0i, x1, x15, t190, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t179[0], t180[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t179[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t179[0])]);
									}
								}
							}
						}
						let t191: R<1> = R([vandq_u32(t151[0], live[0])]);
						let t192 = i096bc9f7df4d6733(l, lid0, t191, x14.as_mut_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t191[0], t192[0], x15[0])]);
						t151 = R([vandq_u32(t151[0], live[0])]);
					}
					let t193: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t193) {
						let t194: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t195 = Z1;
						let t196: R<1> = R([vandq_u32(t193[0], t194[0])]);
						let t197: R<1> = R([vbicq_u32(t193[0], t194[0])]);
						if any(&t196) {
							let t198 = i1ff163f8ebbc9c33(l, lid0, t196, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t195 = R([vbslq_u32(t196[0], t198[0], t195[0])]);
						}
						{
							t195 = R([vbslq_u32(t197[0], x6[0], t195[0])]);
						}
						res = R([vbslq_u32(t193[0], t195[0], res[0])]);
						live = R([vbicq_u32(live[0], t193[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t199 = ix_on(live, t0);
			let t200 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t199, 120);
			let t201: R<1>;
			let t202 = bits(&live);
			if t202.count_ones() <= 2 {
				let t203 = core::mem::transmute::<R<2>, [u32; 32]>(t200);
				let t204 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t205 = [0u32; 16];
				let mut t206 = t202;
				while t206 != 0 {
					let j = t206.trailing_zeros() as usize;
					t206 &= t206 - 1;
					let t207: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t208 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t203[16 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8, t207, t204[j]);
					t205[j] = t208;
				}
				t201 = core::mem::transmute::<[u32; 16], R<1>>(t205);
			} else {
				t201 = i173f440489d068de(l, lid0, live, t200, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t201;
			let t209: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t210: R<1> = R([vandq_u32(live[0], t209[0])]);
			if any(&t210) {
				let t211: R<1>;
				let t212 = bits(&t210);
				if t212.count_ones() <= 2 {
					let t213 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t214 = [0u32; 16];
					let mut t215 = t212;
					while t215 != 0 {
						let j = t215.trailing_zeros() as usize;
						t215 &= t215 - 1;
						let t216: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t217 = i652e6620f433241a(l, lid0, splat(u32::MAX), t216, t213[j]);
						t214[j] = t217;
					}
					t211 = core::mem::transmute::<[u32; 16], R<1>>(t214);
				} else {
					t211 = i91ca01abcac2a8ea(l, lid0, t210, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t211;
				let t218: R<1>;
				let t219 = bits(&t210);
				if t219.count_ones() <= 2 {
					let t220 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t221 = [0u32; 16];
					let mut t222 = t219;
					while t222 != 0 {
						let j = t222.trailing_zeros() as usize;
						t222 &= t222 - 1;
						let t223: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t224 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t223, t220[j]);
						t221[j] = t224;
					}
					t218 = core::mem::transmute::<[u32; 16], R<1>>(t221);
				} else {
					t218 = iea8db5a70420b40d(l, lid0, t210, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t218;
				let t225: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t226: R<1> = R([vandq_u32(t210[0], t225[0])]);
				{
					res = R([vbslq_u32(t226[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t226[0])]);
				}
				let t227: R<1> = R([vandq_u32(t210[0], live[0])]);
				if any(&t227) {
					let t228 = ix_on(t227, t0);
					let t229 = ld_u64(x0b as *const u8, t228, 120);
					let t230: R<2>;
					let t231 = bits(&t227);
					if t231.count_ones() <= 2 {
						let t232 = core::mem::transmute::<R<2>, [u32; 32]>(t229);
						let t233 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut t234 = [0u32; 32];
						let mut t235 = t231;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							let t236: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t237 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t232[16 + j] as u64) << 32 | t232[j] as u64) as usize as *const u8, t236, t233[j]);
							let t238: u64 = t237 as usize as u64;
							t234[j] = t238 as u32;
							t234[16 + j] = (t238 >> 32) as u32;
						}
						t230 = core::mem::transmute::<[u32; 32], R<2>>(t234);
					} else {
						t230 = id493316f453e935e(l, lid0, t227, t229, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t230;
					let t239 = addrs_w(x19, t227);
					x20 = x17;
					let mut t240 = t227;
					loop {
						let t241: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t240 = R([vandq_u32(t240[0], t241[0])]);
						if !any(&t240) { break; }
						let mut t242 = Z1;
						let t243 = ix_on(t240, t0);
						let t244 = ld_u64(x0b as *const u8, t243, 120);
						let t245: R<2>;
						let t246 = bits(&t240);
						if t246.count_ones() <= 2 {
							let t247 = core::mem::transmute::<R<2>, [u32; 32]>(t244);
							let mut t248 = [0u32; 32];
							let mut t249 = t246;
							while t249 != 0 {
								let j = t249.trailing_zeros() as usize;
								t249 &= t249 - 1;
								let t250 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t247[16 + j] as u64) << 32 | t247[j] as u64) as usize as *const u8);
								let t251: u64 = t250 as usize as u64;
								t248[j] = t251 as u32;
								t248[16 + j] = (t251 >> 32) as u32;
							}
							t245 = core::mem::transmute::<[u32; 32], R<2>>(t248);
						} else {
							t245 = i524ceb8a82eb5d04(l, lid0, t240, t244);
						}
						i17ff651b8f259c45(l, lid0, t240, t245, 1u32);
						let t252 = i25587ddd671a60ab(l, lid0, t240, x0b, x0i, x1, x19, x20);
						let t253: R<1> = R([vmvnq_u32(t252[0])]);
						let t254: R<1> = R([vandq_u32(t240[0], t253[0])]);
						if any(&t254) {
							t242 = R([vorrq_u32(t242[0], t254[0])]);
						}
						let t255: R<1> = R([vbicq_u32(vandq_u32(t240[0], live[0]), t242[0])]);
						if any(&t255) {
							let t256: R<1>;
							let t257 = bits(&t255);
							if t257.count_ones() <= 2 {
								let t258 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
								let t259 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t260 = [0u32; 16];
								let mut t261 = t257;
								while t261 != 0 {
									let j = t261.trailing_zeros() as usize;
									t261 &= t261 - 1;
									let t262 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t258[16 + j] as u64) << 32 | t258[j] as u64) as usize as *const u8, t259[j]);
									t260[j] = t262 as u32;
								}
								t256 = core::mem::transmute::<[u32; 16], R<1>>(t260);
							} else {
								t256 = i1c16358baa90b734(l, lid0, t255, x19, x20);
							}
							let t263: R<1>;
							let t264 = bits(&t255);
							if t264.count_ones() <= 2 {
								let t265 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t266 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let t267 = core::mem::transmute::<R<1>, [u32; 16]>(t256);
								let t268 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t269 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t270 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t271 = [0u32; 16];
								let mut t272 = t264;
								while t272 != 0 {
									let j = t272.trailing_zeros() as usize;
									t272 &= t272 - 1;
									let t273 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t265[j], t266[j], t267[j] as i32, ((t268[16 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j], t270[j]);
									t271[j] = t273;
								}
								t263 = core::mem::transmute::<[u32; 16], R<1>>(t271);
							} else {
								t263 = i3ec39ff1abd81295(l, lid0, t255, x0b, x0i, x1, x20, t256, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t255[0], t263[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t255[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t255[0])]);
							}
						}
						let t274: R<1> = R([vandq_u32(t240[0], live[0])]);
						let t275 = x20;
						x20 = R([vsubq_u32(x20[0], t274[0])]);
						t240 = R([vandq_u32(t240[0], live[0])]);
					}
					let t276: R<1> = R([vandq_u32(t227[0], live[0])]);
					if any(&t276) {
						res = R([vbslq_u32(t276[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t276[0])]);
					}
				}
			}
			if any(&live) {
				let t277: R<1>;
				let t278 = bits(&live);
				if t278.count_ones() <= 2 {
					let mut t279 = [0u32; 16];
					let mut t280 = t278;
					while t280 != 0 {
						let j = t280.trailing_zeros() as usize;
						t280 &= t280 - 1;
						let t281: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t282 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t281);
						t279[j] = if t282 { u32::MAX } else { 0 };
					}
					t277 = core::mem::transmute::<[u32; 16], R<1>>(t279);
				} else {
					t277 = i7813a1234be5318a(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t283: R<1> = R([vmvnq_u32(t277[0])]);
				let t284: R<1> = R([vandq_u32(live[0], t283[0])]);
				{
					res = R([vbslq_u32(t284[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t284[0])]);
				}
				if any(&live) {
					let t285 = ix_on(live, t0);
					let t286 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t285, 120);
					let t287: R<1>;
					let t288 = bits(&live);
					if t288.count_ones() <= 2 {
						let t289 = core::mem::transmute::<R<2>, [u32; 32]>(t286);
						let t290 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t291 = [0u32; 16];
						let mut t292 = t288;
						while t292 != 0 {
							let j = t292.trailing_zeros() as usize;
							t292 &= t292 - 1;
							let t293 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t289[16 + j] as u64) << 32 | t289[j] as u64) as usize as *const u8, t290[j], 2u32);
							t291[j] = t293;
						}
						t287 = core::mem::transmute::<[u32; 16], R<1>>(t291);
					} else {
						t287 = i5fc9e3d704c246fd(l, lid0, live, t286, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t287[0], x21[0])]);
					let t294 = ix_on(live, t0);
					let t295 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t294, 120);
					let t296: R<1>;
					let t297 = bits(&live);
					if t297.count_ones() <= 2 {
						let t298 = core::mem::transmute::<R<2>, [u32; 32]>(t295);
						let t299 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t300 = [0u32; 16];
						let mut t301 = t297;
						while t301 != 0 {
							let j = t301.trailing_zeros() as usize;
							t301 &= t301 - 1;
							let t302 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t298[16 + j] as u64) << 32 | t298[j] as u64) as usize as *const u8, t299[j], 3u32);
							t300[j] = t302;
						}
						t296 = core::mem::transmute::<[u32; 16], R<1>>(t300);
					} else {
						t296 = i5fc9e3d704c246fd(l, lid0, live, t295, x5, 3u32);
					}
					x22 = t296;
					let t303 = ix_on(live, t0);
					let t304 = ld_u64(x0b as *const u8, t303, 120);
					let t305: R<1>;
					let t306 = bits(&live);
					if t306.count_ones() <= 2 {
						let t307 = core::mem::transmute::<R<2>, [u32; 32]>(t304);
						let t308 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t309 = [0u32; 16];
						let mut t310 = t306;
						while t310 != 0 {
							let j = t310.trailing_zeros() as usize;
							t310 &= t310 - 1;
							let t311 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t307[16 + j] as u64) << 32 | t307[j] as u64) as usize as *const u8, t308[j]);
							t309[j] = vgetq_lane_u32::<0>(t311[0]);
						}
						t305 = core::mem::transmute::<[u32; 16], R<1>>(t309);
					} else {
						t305 = i1076c85d08a18ff8(l, lid0, live, t304, x21);
					}
					x23 = t305;
					let t312 = ix_on(live, t0);
					let t313 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t312, 120);
					let t314: R<1>;
					let t315 = bits(&live);
					if t315.count_ones() <= 2 {
						let t316 = core::mem::transmute::<R<2>, [u32; 32]>(t313);
						let t317 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t318 = [0u32; 16];
						let mut t319 = t315;
						while t319 != 0 {
							let j = t319.trailing_zeros() as usize;
							t319 &= t319 - 1;
							let t320 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t316[16 + j] as u64) << 32 | t316[j] as u64) as usize as *const u8, t317[j]);
							t318[j] = if t320 { u32::MAX } else { 0 };
						}
						t314 = core::mem::transmute::<[u32; 16], R<1>>(t318);
					} else {
						t314 = i9b718872bf565273(l, lid0, live, t313, x1);
					}
					let mut t321 = Z1;
					let t322: R<1> = R([vandq_u32(live[0], t314[0])]);
					let t323: R<1> = R([vbicq_u32(live[0], t314[0])]);
					{
						let t324 = splat((-1i32) as u32);
						t321 = R([vbslq_u32(t322[0], t324[0], t321[0])]);
					}
					{
						let t325 = splat(1i32 as u32);
						t321 = R([vbslq_u32(t323[0], t325[0], t321[0])]);
					}
					x24 = t321;
					let t326: R<1>;
					let t327 = bits(&live);
					if t327.count_ones() <= 2 {
						let mut t328 = [0u32; 16];
						let mut t329 = t327;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = ia9bb32a5b1fddf7b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t328[j] = vgetq_lane_u32::<0>(t330[0]);
						}
						t326 = core::mem::transmute::<[u32; 16], R<1>>(t328);
					} else {
						t326 = ib9068438b861d9ba(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t326[0], x25[0])]);
					let t331: R<1>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let t333 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t334 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t335 = [0u32; 16];
						let mut t336 = t332;
						while t336 != 0 {
							let j = t336.trailing_zeros() as usize;
							t336 &= t336 - 1;
							let t337: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t338 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t337, t333[j] as i32, t334[j] != 0);
							t335[j] = if t338 { u32::MAX } else { 0 };
						}
						t331 = core::mem::transmute::<[u32; 16], R<1>>(t335);
					} else {
						t331 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t331;
					let t339: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t340: R<1>;
					let t341 = bits(&live);
					if t341.count_ones() <= 2 {
						let t342 = core::mem::transmute::<R<1>, [u32; 16]>(t339);
						let t343 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t344 = [0u32; 16];
						let mut t345 = t341;
						while t345 != 0 {
							let j = t345.trailing_zeros() as usize;
							t345 &= t345 - 1;
							let t346: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t347 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t346, t342[j] as i32, t343[j] != 0);
							t344[j] = if t347 { u32::MAX } else { 0 };
						}
						t340 = core::mem::transmute::<[u32; 16], R<1>>(t344);
					} else {
						t340 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t339, x25);
					}
					x27 = t340;
					let t348: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t349: R<1> = R([vandq_u32(live[0], t348[0])]);
					if any(&t349) {
						let t350: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t351: R<1> = R([vmvnq_u32(x27[0])]);
						let t352: R<1> = R([vorrq_u32(t350[0], t351[0])]);
						let t353: R<1> = R([vandq_u32(t349[0], t352[0])]);
						{
							res = R([vbslq_u32(t353[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t353[0])]);
						}
						let t354: R<1> = R([vandq_u32(t349[0], live[0])]);
						if any(&t354) {
							let t355 = ix_on(t354, t0);
							let t356 = ld_u64(x0b as *const u8, t355, 120);
							let t357 = i808dbb2f1da53745(l, lid0, t354, t356, x21);
							let t358 = core::mem::transmute::<R<1>, [u32; 16]>(t354);
							for j in 0..16 { if t358[j] != 0 { core::ptr::copy(((t357.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x29 = i096bc9f7df4d6733(l, lid0, t354, x28.as_mut_ptr() as *const u8, 0u32);
							let mut t359 = t354;
							loop {
								let t360: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t359 = R([vandq_u32(t359[0], t360[0])]);
								if !any(&t359) { break; }
								let mut t361 = Z1;
								let t362 = i629994d179595b30(l, lid0, t359, x0b, x0i, x1, x5, x21, x29);
								let t363: R<1> = R([vmvnq_u32(t362[0])]);
								let t364: R<1> = R([vbicq_u32(t359[0], t363[0])]);
								let mut t365: R<1> = t363;
								if any(&t364) {
									let t366 = i350d5df5fda63e7d(l, lid0, t364, x0b, x0i, x1, x5, x29, -1i32);
									let t367: R<1> = R([vmvnq_u32(t366[0])]);
									t365 = R([vbslq_u32(t364[0], t367[0], t365[0])]);
								}
								let t368: R<1> = R([vandq_u32(t359[0], t365[0])]);
								if any(&t368) {
									t361 = R([vorrq_u32(t361[0], t368[0])]);
								}
								let t369: R<1> = R([vbicq_u32(vandq_u32(t359[0], live[0]), t361[0])]);
								if any(&t369) {
									let t370: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t371: R<1>;
									let t372 = bits(&t369);
									if t372.count_ones() <= 2 {
										let t373 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t374 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
										let t375 = core::mem::transmute::<R<1>, [u32; 16]>(t370);
										let t376 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t377 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t378 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t379 = [0u32; 16];
										let mut t380 = t372;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t373[j], t374[j], t375[j] as i32, ((t376[16 + j] as u64) << 32 | t376[j] as u64) as usize as *const u8, t377[j], t378[j]);
											t379[j] = t381;
										}
										t371 = core::mem::transmute::<[u32; 16], R<1>>(t379);
									} else {
										t371 = i3ec39ff1abd81295(l, lid0, t369, x0b, x0i, x1, x29, t370, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t369[0], t371[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t369[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t369[0])]);
									}
								}
								let t382: R<1> = R([vandq_u32(t359[0], live[0])]);
								let t383 = i096bc9f7df4d6733(l, lid0, t382, x28.as_mut_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t382[0], t383[0], x29[0])]);
								t359 = R([vandq_u32(t359[0], live[0])]);
							}
							let t384: R<1> = R([vandq_u32(t354[0], live[0])]);
							if any(&t384) {
								res = R([vbslq_u32(t384[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t384[0])]);
							}
						}
					}
					if any(&live) {
						let t385 = ix_on(live, t0);
						let t386 = ld_u64(x0b as *const u8, t385, 120);
						let t387: R<2>;
						let t388 = bits(&live);
						if t388.count_ones() <= 2 {
							let t389 = core::mem::transmute::<R<2>, [u32; 32]>(t386);
							let mut t390 = [0u32; 32];
							let mut t391 = t388;
							while t391 != 0 {
								let j = t391.trailing_zeros() as usize;
								t391 &= t391 - 1;
								let t392 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t389[16 + j] as u64) << 32 | t389[j] as u64) as usize as *const u8);
								let t393: u64 = t392 as usize as u64;
								t390[j] = t393 as u32;
								t390[16 + j] = (t393 >> 32) as u32;
							}
							t387 = core::mem::transmute::<[u32; 32], R<2>>(t390);
						} else {
							t387 = i524ceb8a82eb5d04(l, lid0, live, t386);
						}
						x30 = t387;
						let t394 = addrs_w(x30, live);
						x31 = R([vbslq_u32(live[0], x23[0], x31[0])]);
						let mut t395 = Z1;
						let t396: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t397: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t396) {
							let t398 = ix_on(t396, t0);
							let t399 = ld_u64(x0b as *const u8, t398, 120);
							let t400: R<1>;
							let t401 = bits(&t396);
							if t401.count_ones() <= 2 {
								let t402 = core::mem::transmute::<R<2>, [u32; 32]>(t399);
								let t403 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let mut t404 = [0u32; 16];
								let mut t405 = t401;
								while t405 != 0 {
									let j = t405.trailing_zeros() as usize;
									t405 &= t405 - 1;
									let t406 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t402[16 + j] as u64) << 32 | t402[j] as u64) as usize as *const u8, t403[j]);
									t404[j] = vgetq_lane_u32::<0>(t406[0]);
								}
								t400 = core::mem::transmute::<[u32; 16], R<1>>(t404);
							} else {
								t400 = i1076c85d08a18ff8(l, lid0, t396, t399, x22);
							}
							t395 = R([vbslq_u32(t396[0], t400[0], t395[0])]);
						}
						{
							t395 = R([vbslq_u32(t397[0], x23[0], t395[0])]);
						}
						x32 = R([vbslq_u32(live[0], t395[0], x32[0])]);
						let mut t407 = live;
						loop {
							let t408: R<1> = R([vcltq_u32(x31[0], x32[0])]);
							t407 = R([vandq_u32(t407[0], t408[0])]);
							if !any(&t407) { break; }
							let mut t409 = Z1;
							i17ff651b8f259c45(l, lid0, t407, x30, 1u32);
							let t410 = ix_on(t407, t0);
							let t411 = ld_u64(x0b as *const u8, t410, 120);
							let t412 = ic8804ddb89aa1363(l, lid0, t407, t411, x22, x31);
							let t413: R<1> = R([vmvnq_u32(t412[0])]);
							let t414: R<1> = R([vbicq_u32(t407[0], t413[0])]);
							let mut t415: R<1> = t413;
							if any(&t414) {
								let t416 = i629994d179595b30(l, lid0, t414, x0b, x0i, x1, x5, x22, x31);
								let t417: R<1> = R([vmvnq_u32(t416[0])]);
								t415 = R([vbslq_u32(t414[0], t417[0], t415[0])]);
							}
							let t418: R<1> = R([vbicq_u32(t407[0], t415[0])]);
							let mut t419: R<1> = t415;
							if any(&t418) {
								let t420 = i350d5df5fda63e7d(l, lid0, t418, x0b, x0i, x1, x5, x31, 1i32);
								let t421: R<1> = R([vmvnq_u32(t420[0])]);
								t419 = R([vbslq_u32(t418[0], t421[0], t419[0])]);
							}
							let t422: R<1> = R([vandq_u32(t407[0], t419[0])]);
							if any(&t422) {
								t409 = R([vorrq_u32(t409[0], t422[0])]);
							}
							let t423: R<1> = R([vbicq_u32(vandq_u32(t407[0], live[0]), t409[0])]);
							if any(&t423) {
								let t424: R<1>;
								let t425 = bits(&t423);
								if t425.count_ones() <= 2 {
									let t426 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t427 = core::mem::transmute::<R<1>, [u32; 16]>(x31);
									let t428 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t429 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t430 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t431 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t432 = [0u32; 16];
									let mut t433 = t425;
									while t433 != 0 {
										let j = t433.trailing_zeros() as usize;
										t433 &= t433 - 1;
										let t434 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t426[j], t427[j], t428[j] as i32, ((t429[16 + j] as u64) << 32 | t429[j] as u64) as usize as *const u8, t430[j], t431[j]);
										t432[j] = t434;
									}
									t424 = core::mem::transmute::<[u32; 16], R<1>>(t432);
								} else {
									t424 = i3ec39ff1abd81295(l, lid0, t423, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t423[0], t424[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t423[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t423[0])]);
								}
							}
							let t435: R<1> = R([vandq_u32(t407[0], live[0])]);
							let t436 = x31;
							x31 = R([vsubq_u32(x31[0], t435[0])]);
							t407 = R([vandq_u32(t407[0], live[0])]);
						}
						if any(&live) {
							let t437: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t438: R<1> = R([vmvnq_u32(x27[0])]);
							let t439: R<1> = R([vorrq_u32(t437[0], t438[0])]);
							let t440: R<1> = R([vandq_u32(live[0], t439[0])]);
							{
								res = R([vbslq_u32(t440[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t440[0])]);
							}
							if any(&live) {
								x33 = R([vbslq_u32(live[0], x22[0], x33[0])]);
								let mut t441 = live;
								loop {
									let t442: R<1> = R([vcneq_u32(x33[0], t7[0])]);
									let t443: R<1> = R([vcneq_u32(x33[0], x21[0])]);
									let t444: R<1> = R([vandq_u32(t442[0], t443[0])]);
									t441 = R([vandq_u32(t441[0], t444[0])]);
									if !any(&t441) { break; }
									let t445 = ix_on(t441, t0);
									let t446 = ld_u64(x0b as *const u8, t445, 120);
									let t447 = i134db8613b1ab0de(l, lid0, t441, t446, x33);
									let t448 = iota(0u32);
									let t449 = ix_on(t441, t448);
									let t450 = ld_u32((t447.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t449, 80);
									x33 = R([vbslq_u32(t441[0], t450[0], x33[0])]);
								}
								let t451: R<1> = R([vceqq_u32(x33[0], x21[0])]);
								let t452: R<1> = R([vandq_u32(live[0], t451[0])]);
								if any(&t452) {
									x33 = x22;
									let mut t453 = t452;
									loop {
										let t454: R<1> = R([vcneq_u32(x33[0], x21[0])]);
										t453 = R([vandq_u32(t453[0], t454[0])]);
										if !any(&t453) { break; }
										let mut t455 = Z1;
										let t456 = ix_on(t453, t0);
										let t457 = ld_u64(x0b as *const u8, t456, 120);
										let t458 = i134db8613b1ab0de(l, lid0, t453, t457, x33);
										x35 = 0u32;
										let t459: R<1>;
										let t460 = bits(&t453);
										if t460.count_ones() <= 2 {
											let mut t461 = [0u32; 16];
											let mut t462 = t460;
											while t462 != 0 {
												let j = t462.trailing_zeros() as usize;
												t462 &= t462 - 1;
												let t463: *const u8 = ((t458.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t464 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t463);
												t461[j] = t464;
											}
											t459 = core::mem::transmute::<[u32; 16], R<1>>(t461);
										} else {
											t459 = i042de1e4b481dca5(l, lid0, t453, t458.as_ptr() as *const u8, 0u32);
										}
										x36 = t459;
										let mut t465 = t453;
										loop {
											let t466 = splat(x35);
											let t467: R<1> = R([vcltq_u32(t466[0], x36[0])]);
											t465 = R([vandq_u32(t465[0], t467[0])]);
											if !any(&t465) { break; }
											let mut t468 = Z1;
											i17ff651b8f259c45(l, lid0, t465, x30, 1u32);
											let t469 = ix_on(t465, t0);
											let t470 = ld_u64(x0b as *const u8, t469, 120);
											let t471 = splat(x35);
											x37 = i1d14d360d03da49c(l, lid0, t465, t470, t458.as_ptr() as *const u8, 0u32, t471);
											let t472: R<1> = R([vceqq_u32(x37[0], t7[0])]);
											let t473: R<1> = R([vcgeq_u32(x37[0], x23[0])]);
											let t474: R<1> = R([vorrq_u32(t472[0], t473[0])]);
											let t475: R<1> = R([vbicq_u32(t465[0], t474[0])]);
											let mut t476: R<1> = t474;
											if any(&t475) {
												let t477 = ix_on(t475, t0);
												let t478 = ld_u64(x0b as *const u8, t477, 120);
												let t479 = iota(0u32);
												let t480 = ix_on(t475, t479);
												let t481 = ld_u32((t458.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t480, 80);
												let t482 = ic8804ddb89aa1363(l, lid0, t475, t478, t481, x37);
												let t483: R<1> = R([vmvnq_u32(t482[0])]);
												t476 = R([vbslq_u32(t475[0], t483[0], t476[0])]);
											}
											let t484: R<1> = R([vbicq_u32(t465[0], t476[0])]);
											let mut t485: R<1> = t476;
											if any(&t484) {
												let t486 = i629994d179595b30(l, lid0, t484, x0b, x0i, x1, x5, x21, x37);
												let t487: R<1> = R([vmvnq_u32(t486[0])]);
												t485 = R([vbslq_u32(t484[0], t487[0], t485[0])]);
											}
											let t488: R<1> = R([vbicq_u32(t465[0], t485[0])]);
											let mut t489: R<1> = t485;
											if any(&t488) {
												let t490 = i350d5df5fda63e7d(l, lid0, t488, x0b, x0i, x1, x5, x37, -1i32);
												let t491: R<1> = R([vmvnq_u32(t490[0])]);
												t489 = R([vbslq_u32(t488[0], t491[0], t489[0])]);
											}
											let t492: R<1> = R([vandq_u32(t465[0], t489[0])]);
											if any(&t492) {
												t468 = R([vorrq_u32(t468[0], t492[0])]);
											}
											let t493: R<1> = R([vbicq_u32(vandq_u32(t465[0], live[0]), t468[0])]);
											if any(&t493) {
												let t494: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t495: R<1>;
												let t496 = bits(&t493);
												if t496.count_ones() <= 2 {
													let t497 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t498 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
													let t499 = core::mem::transmute::<R<1>, [u32; 16]>(t494);
													let t500 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t501 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t502 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t503 = [0u32; 16];
													let mut t504 = t496;
													while t504 != 0 {
														let j = t504.trailing_zeros() as usize;
														t504 &= t504 - 1;
														let t505 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t497[j], t498[j], t499[j] as i32, ((t500[16 + j] as u64) << 32 | t500[j] as u64) as usize as *const u8, t501[j], t502[j]);
														t503[j] = t505;
													}
													t495 = core::mem::transmute::<[u32; 16], R<1>>(t503);
												} else {
													t495 = i3ec39ff1abd81295(l, lid0, t493, x0b, x0i, x1, x37, t494, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t493[0], t495[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t493[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t493[0])]);
												}
											}
											let t506: R<1> = R([vandq_u32(t465[0], live[0])]);
											let t507 = x35;
											x35 = x35.wrapping_add(1u32);
											t465 = R([vandq_u32(t465[0], live[0])]);
										}
										let t508: R<1> = R([vbicq_u32(vandq_u32(t453[0], live[0]), t455[0])]);
										if any(&t508) {
											let t509 = iota(0u32);
											let t510 = ix_on(t508, t509);
											let t511 = ld_u32((t458.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t510, 80);
											x33 = R([vbslq_u32(t508[0], t511[0], x33[0])]);
										}
										let t512: R<1> = R([vandq_u32(t453[0], live[0])]);
										t453 = R([vandq_u32(t453[0], live[0])]);
									}
									let t513: R<1> = R([vandq_u32(t452[0], live[0])]);
									if any(&t513) {
										res = R([vbslq_u32(t513[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t513[0])]);
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t514 = live;
									loop {
										let t515 = splat(x38);
										let t516: R<1> = R([vcltq_u32(t515[0], x23[0])]);
										t514 = R([vandq_u32(t514[0], t516[0])]);
										if !any(&t514) { break; }
										let mut t517 = Z1;
										i17ff651b8f259c45(l, lid0, t514, x30, 1u32);
										let t518 = ix_on(t514, t0);
										let t519 = ld_u64(x0b as *const u8, t518, 120);
										let t520 = splat(x38);
										let t521 = ic8804ddb89aa1363(l, lid0, t514, t519, x21, t520);
										let t522: R<1> = R([vmvnq_u32(t521[0])]);
										let t523: R<1> = R([vbicq_u32(t514[0], t522[0])]);
										let mut t524: R<1> = t522;
										if any(&t523) {
											let t525 = ix_on(t523, t0);
											let t526 = ld_u64(x0b as *const u8, t525, 120);
											let t527 = splat(x38);
											let t528 = ic8804ddb89aa1363(l, lid0, t523, t526, x22, t527);
											t524 = R([vbslq_u32(t523[0], t528[0], t524[0])]);
										}
										let t529: R<1> = R([vbicq_u32(t514[0], t524[0])]);
										let mut t530: R<1> = t524;
										if any(&t529) {
											let t531 = splat(x38);
											let t532 = i629994d179595b30(l, lid0, t529, x0b, x0i, x1, x5, x21, t531);
											let t533: R<1> = R([vmvnq_u32(t532[0])]);
											t530 = R([vbslq_u32(t529[0], t533[0], t530[0])]);
										}
										let t534: R<1> = R([vbicq_u32(t514[0], t530[0])]);
										let mut t535: R<1> = t530;
										if any(&t534) {
											let t536 = splat(x38);
											let t537 = i350d5df5fda63e7d(l, lid0, t534, x0b, x0i, x1, x5, t536, -1i32);
											let t538: R<1> = R([vmvnq_u32(t537[0])]);
											t535 = R([vbslq_u32(t534[0], t538[0], t535[0])]);
										}
										let t539: R<1> = R([vandq_u32(t514[0], t535[0])]);
										if any(&t539) {
											t517 = R([vorrq_u32(t517[0], t539[0])]);
										}
										let t540: R<1> = R([vbicq_u32(vandq_u32(t514[0], live[0]), t517[0])]);
										if any(&t540) {
											let t541: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t542: R<1>;
											let t543 = bits(&t540);
											if t543.count_ones() <= 2 {
												let t544 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t545 = core::mem::transmute::<R<1>, [u32; 16]>(t541);
												let t546 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t547 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t548 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t549 = [0u32; 16];
												let mut t550 = t543;
												while t550 != 0 {
													let j = t550.trailing_zeros() as usize;
													t550 &= t550 - 1;
													let t551 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t544[j], x38, t545[j] as i32, ((t546[16 + j] as u64) << 32 | t546[j] as u64) as usize as *const u8, t547[j], t548[j]);
													t549[j] = t551;
												}
												t542 = core::mem::transmute::<[u32; 16], R<1>>(t549);
											} else {
												let t552 = splat(x38);
												t542 = i3ec39ff1abd81295(l, lid0, t540, x0b, x0i, x1, t552, t541, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t540[0], t542[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t540[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t540[0])]);
											}
										}
										let t553: R<1> = R([vandq_u32(t514[0], live[0])]);
										let t554 = x38;
										x38 = x38.wrapping_add(1u32);
										t514 = R([vandq_u32(t514[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x6[0], res[0])]);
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

/// `wv_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40f20021906f21da(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x7 = i3268e3e4b94dcb0a(l, lid0, live, t4, x6, t5);
	let t6 = splat64(x0 as usize as u64);
	let t7 = ie3f59bb709e17b41(l, lid0, live, t6, x7);
	let t8 = i432ee795c44c84ee(l, lid0, live, t7);
	let t9: R<1> = R([vmvnq_u32(t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t12 = ie3f59bb709e17b41(l, lid0, live, t18, x7);
		}
		let t19 = splat(8u32);
		let t20: R<1> = R([vceqq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		{
			let t22 = splat(4294967294u32);
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		if any(&live) {
			let t23 = splat(4294967295u32);
			x9 = t23;
			let t24: R<1>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t27 = [0u32; 16];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
			} else {
				t24 = icd90e39e546fe129(l, lid0, live, x0, x6);
			}
			let t30: R<1> = R([vceqq_u32(t24[0], t1[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				let t32: R<1>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t35 = [0u32; 16];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = core::mem::transmute::<[u32; 16], R<1>>(t35);
				} else {
					let t38 = splat64(x0 as usize as u64);
					t32 = i3efa102eeb2d1d20(l, lid0, t31, t38, x6);
				}
				let t39 = splat(44u32);
				let t40: R<1> = R([vaddq_u32(t32[0], t39[0])]);
				let t41 = ix_on(t31, t40);
				let t42 = ld_u32(x0 as *const u8, t41, 1);
				x8 = R([vbslq_u32(t31[0], t42[0], x8[0])]);
			}
			let t43: R<1> = R([vbicq_u32(live[0], t30[0])]);
			if any(&t43) {
				let t44: R<1>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t47 = [0u32; 16];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i7c06c1558ed043dc(l, lid0, t43, t50, x7);
				}
				let t51: R<1>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
					let mut t54 = [0u32; 16];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = core::mem::transmute::<[u32; 16], R<1>>(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = id498eff907f92423(l, lid0, t43, t57, t44);
				}
				x9 = R([vbslq_u32(t43[0], t51[0], x9[0])]);
				let t58: R<1> = R([vceqq_u32(x9[0], t23[0])]);
				let t59: R<1> = R([vbicq_u32(t43[0], t58[0])]);
				let mut t60: R<1> = t58;
				if any(&t59) {
					let t61: R<1>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t64 = [0u32; 16];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = core::mem::transmute::<[u32; 16], R<1>>(t64);
					} else {
						let t67 = splat64(x1 as usize as u64);
						t61 = i5fc9e3d704c246fd(l, lid0, t59, t67, x9, 4u32);
					}
					let t68: R<1> = R([vceqq_u32(t61[0], t23[0])]);
					t60 = R([vbslq_u32(t59[0], t68[0], t60[0])]);
				}
				let t69: R<1> = R([vandq_u32(t43[0], t60[0])]);
				{
					let t70 = splat(4294967293u32);
					res = R([vbslq_u32(t69[0], t70[0], res[0])]);
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				let t71: R<1> = R([vandq_u32(t43[0], live[0])]);
				if any(&t71) {
					let t72: R<1>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t75 = [0u32; 16];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = core::mem::transmute::<[u32; 16], R<1>>(t75);
					} else {
						let t78 = splat64(x1 as usize as u64);
						t72 = i5fc9e3d704c246fd(l, lid0, t71, t78, x9, 4u32);
					}
					x8 = R([vbslq_u32(t71[0], t72[0], x8[0])]);
				}
			}
			if any(&live) {
				let t79: R<1> = R([vceqq_u32(x8[0], t23[0])]);
				let t80: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
				let t81 = splat(x5);
				let t82: R<1> = R([vcneq_u32(t80[0], t81[0])]);
				let t83: R<1> = R([vorrq_u32(t79[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				{
					res = R([vbslq_u32(t84[0], t23[0], res[0])]);
					live = R([vbicq_u32(live[0], t84[0])]);
				}
				if any(&live) {
					let t85: R<1> = R([vcneq_u32(x9[0], t23[0])]);
					let t86: R<1> = R([vandq_u32(live[0], t85[0])]);
					let mut t87: R<1> = t85;
					if any(&t86) {
						let t88: R<1>;
						let t89 = bits(&t86);
						if t89.count_ones() <= 2 {
							let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let mut t91 = [0u32; 16];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = core::mem::transmute::<[u32; 16], R<1>>(t91);
						} else {
							let t94 = splat64(x0 as usize as u64);
							t88 = ie8d2e14df6c802c5(l, lid0, t86, t94, x7);
						}
						t87 = R([vbslq_u32(t86[0], t88[0], t87[0])]);
					}
					let t95: R<1> = R([vandq_u32(live[0], t87[0])]);
					if any(&t95) {
						let t96: R<1>;
						let t97 = bits(&t95);
						if t97.count_ones() <= 2 {
							let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let mut t99 = [0u32; 16];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = core::mem::transmute::<[u32; 16], R<1>>(t99);
						} else {
							let t102 = splat64(x1 as usize as u64);
							t96 = i5fc9e3d704c246fd(l, lid0, t95, t102, x9, 7u32);
						}
						x10 = t96;
						let t103: R<1> = R([vceqq_u32(x10[0], t23[0])]);
						let mut t104 = Z1;
						let t105: R<1> = R([vandq_u32(t95[0], t103[0])]);
						let t106: R<1> = R([vbicq_u32(t95[0], t103[0])]);
						{
							t104 = R([vbslq_u32(t105[0], t23[0], t104[0])]);
						}
						if any(&t106) {
							let t107: R<1>;
							let t108 = bits(&t106);
							if t108.count_ones() <= 2 {
								let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
								let mut t110 = [0u32; 16];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
							} else {
								let t113 = splat64(x1 as usize as u64);
								t107 = i5fc9e3d704c246fd(l, lid0, t106, t113, x10, 4u32);
							}
							t104 = R([vbslq_u32(t106[0], t107[0], t104[0])]);
						}
						x11 = t104;
						let t114: R<1> = R([vceqq_u32(x11[0], t23[0])]);
						let t115: R<1> = R([vshlq_u32(x11[0], vdupq_n_s32(-3))]);
						let t116 = splat(x5);
						let t117: R<1> = R([vcneq_u32(t115[0], t116[0])]);
						let t118: R<1> = R([vorrq_u32(t114[0], t117[0])]);
						let t119: R<1> = R([vandq_u32(t95[0], t118[0])]);
						{
							let t120 = splat(4294967292u32);
							res = R([vbslq_u32(t119[0], t120[0], res[0])]);
							live = R([vbicq_u32(live[0], t119[0])]);
						}
					}
					if any(&live) {
						let t121: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
						res = R([vbslq_u32(live[0], t121[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}


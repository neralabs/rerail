//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i519830509bb002fd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x19: bool = false;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x44: u32 = 0;
	let mut x59: u32 = 0;
	let mut x68: u32 = 0;
	let mut x79: u32 = 0;
	let mut x87: u32 = 0;
	let [mut x11, mut x15, mut x16, mut x17, mut x18, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x33, mut x34, mut x35, mut x36, mut x38, mut x39, mut x41, mut x45, mut x47, mut x52, mut x53, mut x54, mut x55, mut x56, mut x57, mut x58, mut x60, mut x62, mut x63, mut x64, mut x65, mut x66, mut x67, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x77, mut x78, mut x80, mut x82, mut x83, mut x84, mut x85, mut x86, mut x88, mut x90, mut x91, mut x92, mut x93] = [Z1; 56];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x14, mut x20, mut x21, mut x28, mut x32, mut x43, mut x46, mut x48, mut x49, mut x50, mut x51, mut x61, mut x75, mut x81, mut x89] = [Z2; 20];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i74dbe2d717d9feac(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = Z1;
		x8 = ida951a5a039503cf(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = ida951a5a039503cf(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = ida951a5a039503cf(l, lid0, live, t5, t6, x2, t9);
		x11 = i72c24313ff1e98bc(l, lid0, live, x0, x1, x8, x9);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 32];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = i33c18fc931fb820f(l, lid0, live, x1, 26u32);
			t10 = splat64(t16 as u64);
		}
		x12 = t10;
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 32];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 25u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[16 + j] = (t22 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t23 = i33c18fc931fb820f(l, lid0, live, x1, 25u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		let t24: R<2>;
		let t25 = bits(&live);
		if t25.count_ones() <= 2 {
			let mut t26 = [0u32; 32];
			let mut t27 = t25;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[16 + j] = (t29 >> 32) as u32;
			}
			t24 = core::mem::transmute::<[u32; 32], R<2>>(t26);
		} else {
			let t30 = i33c18fc931fb820f(l, lid0, live, x1, 27u32);
			t24 = splat64(t30 as u64);
		}
		x14 = t24;
		x15 = t1;
		x16 = t1;
		x17 = t7;
		x18 = t7;
		x19 = 1i32 != 0;
		let t31 = splat64(0i64 as u64);
		x20 = t31;
		x21 = t31;
		x22 = i4db09abb3756e5a3(l, lid0, live, x0, x8, x9, 1i32 != 0, t31, t31);
		let mut t32 = live;
		loop {
			let t33: R<1> = R([vcneq_u32(x22[0], t1[0])]);
			t32 = R([vandq_u32(t32[0], t33[0])]);
			if !any(&t32) { break; }
			x20 = ic7a29c5649eb8755(l, lid0, t32, x0, x22);
			x21 = i23e7bf80acfcc569(l, lid0, t32, x0, x22);
			x19 = 0i32 != 0;
			let t34 = splat(a2);
			let t35 = splat(4u32);
			let t36 = ida951a5a039503cf(l, lid0, t32, t5, t34, x22, t35);
			let t37: R<1>;
			let t38 = bits(&t32);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t36);
				let mut t40 = [0u32; 16];
				let mut t41 = t38;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t39[16 + j] as u64) << 32 | t39[j] as u64) as i64);
					t40[j] = if t42 { u32::MAX } else { 0 };
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t40);
			} else {
				let t43 = splat64(x1 as usize as u64);
				t37 = iff1fc6988d50357f(l, lid0, t32, t43, t36);
			}
			let t44: R<1> = R([vmvnq_u32(t37[0])]);
			let t45: R<1> = R([vandq_u32(t32[0], t44[0])]);
			{
				let t46 = x18;
				x18 = R([vsubq_u32(x18[0], t45[0])]);
				let t47: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
				let t48: R<1> = R([vceqq_u32(x18[0], x3[0])]);
				let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
				let t50: R<1> = R([vandq_u32(t45[0], t49[0])]);
				{
					x15 = R([vbslq_u32(t50[0], x22[0], x15[0])]);
					x16 = R([vbslq_u32(t50[0], x17[0], x16[0])]);
				}
			}
			let t51 = x17;
			x17 = R([vsubq_u32(x17[0], t32[0])]);
			let t52: R<1> = R([vandq_u32(t32[0], live[0])]);
			x22 = i4db09abb3756e5a3(l, lid0, t52, x0, x8, x9, x19, x20, x21);
		}
		let t53: R<1> = R([vmvnq_u32(x11[0])]);
		let t54: R<1> = R([vaddq_u32(x18[0], t8[0])]);
		let t55: R<1> = R([vceqq_u32(x3[0], t54[0])]);
		x23 = R([vandq_u32(t53[0], t55[0])]);
		let t56 = splat64(((-1i32) as i64) as u64);
		let t57 = splat64(((-1i32) as i64) as u64);
		x24 = i2435627b751929a8(l, lid0, live, x0, x8, x9, t56, t57);
		let t58: R<1> = R([x8[0]]);
		let t59: R<1> = R([vaddq_u32(x4[0], t7[0])]);
		let t60 = words1(t59);
		stj_u32(live, t58, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let t61: R<1> = R([x9[0]]);
		let t62 = splat(4u32);
		let t63: R<1> = R([vaddq_u32(x4[0], t62[0])]);
		let t64 = words1(t63);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t64[j] as usize * 1));
		let t65: R<1> = R([x10[0]]);
		let t66 = splat(8u32);
		let t67: R<1> = R([vaddq_u32(x4[0], t66[0])]);
		let t68 = words1(t67);
		stj_u32(live, t65, |j| (x1 as *mut u8).add(t68[j] as usize * 1));
		let t69 = i9234923c5dd56789(l, lid0, live, x0, x8);
		let t70 = splat(12u32);
		let t71: R<1> = R([vaddq_u32(x4[0], t70[0])]);
		let t72 = words1(t71);
		stj_u32(live, t69, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let t73 = splat(16u32);
		let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
		let t75 = words1(t74);
		stj_u32(live, x16, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(live[0], x11[0])]);
		let t78: R<1> = R([vbicq_u32(live[0], x11[0])]);
		{
			t76 = R([vbslq_u32(t77[0], t7[0], t76[0])]);
		}
		{
			let mut t79 = Z1;
			let t80: R<1> = R([vandq_u32(t78[0], x23[0])]);
			let t81: R<1> = R([vbicq_u32(t78[0], x23[0])]);
			{
				t79 = R([vbslq_u32(t80[0], t9[0], t79[0])]);
			}
			{
				t79 = R([vbslq_u32(t81[0], t8[0], t79[0])]);
			}
			t76 = R([vbslq_u32(t78[0], t79[0], t76[0])]);
		}
		let t82 = splat(20u32);
		let t83: R<1> = R([vaddq_u32(x4[0], t82[0])]);
		let t84 = words1(t83);
		stj_u32(live, t76, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let mut t85 = Z1;
		let t86: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t87: R<1> = R([vbicq_u32(live[0], x23[0])]);
		{
			t85 = R([vbslq_u32(t86[0], t8[0], t85[0])]);
		}
		{
			t85 = R([vbslq_u32(t87[0], t7[0], t85[0])]);
		}
		let t88: R<1> = R([vaddq_u32(x17[0], t85[0])]);
		let t89 = splat(24u32);
		let t90: R<1> = R([vaddq_u32(x4[0], t89[0])]);
		let t91 = words1(t90);
		stj_u32(live, t88, |j| (x1 as *mut u8).add(t91[j] as usize * 1));
		let t92 = splat(28u32);
		let t93: R<1> = R([vaddq_u32(x4[0], t92[0])]);
		let t94 = words1(t93);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(32u32);
		let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
		let t97 = words1(t96);
		stj_u32(live, x24, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		let t98 = splat(36u32);
		let t99: R<1> = R([vaddq_u32(x4[0], t98[0])]);
		let t100 = words1(t99);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101 = splat(40u32);
		let t102: R<1> = R([vaddq_u32(x4[0], t101[0])]);
		let t103 = words1(t102);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t103[j] as usize * 1));
		let t104 = splat(44u32);
		let t105: R<1> = R([vaddq_u32(x4[0], t104[0])]);
		let t106 = words1(t105);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
		x25 = t70;
		x26 = t7;
		x27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x28 = splat64(0u64);
		let t107: R<1> = R([vandq_u32(live[0], x23[0])]);
		if any(&t107) {
			let t108: R<1> = R([vmulq_u32(t62[0], x25[0])]);
			let t109: R<1> = R([vaddq_u32(x4[0], t108[0])]);
			let t110 = splat(7u32);
			let t111 = words1(t109);
			stj_u32(t107, t110, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112: R<1> = R([x10[0]]);
			let t113: R<1> = R([vaddq_u32(x25[0], t8[0])]);
			let t114: R<1> = R([vmulq_u32(t62[0], t113[0])]);
			let t115: R<1> = R([vaddq_u32(x4[0], t114[0])]);
			let t116 = words1(t115);
			stj_u32(t107, t112, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117: R<1> = R([vaddq_u32(x25[0], t9[0])]);
			let t118: R<1> = R([vmulq_u32(t62[0], t117[0])]);
			let t119: R<1> = R([vaddq_u32(x4[0], t118[0])]);
			let t120 = words1(t119);
			stj_u32(t107, x24, |j| (x1 as *mut u8).add(t120[j] as usize * 1));
			let t121 = splat(3u32);
			let t122: R<1> = R([vaddq_u32(x25[0], t121[0])]);
			let t123: R<1> = R([vmulq_u32(t62[0], t122[0])]);
			let t124: R<1> = R([vaddq_u32(x4[0], t123[0])]);
			let t125 = splat(511u32);
			let t126 = words1(t124);
			stj_u32(t107, t125, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127: R<1> = R([vaddq_u32(x25[0], t62[0])]);
			let t128: R<1> = R([vmulq_u32(t62[0], t127[0])]);
			let t129: R<1> = R([vaddq_u32(x4[0], t128[0])]);
			let t130 = words1(t129);
			stj_u32(t107, t1, |j| (x1 as *mut u8).add(t130[j] as usize * 1));
			let t131 = splat(5u32);
			let t132: R<1> = R([vaddq_u32(x25[0], t131[0])]);
			let t133: R<1> = R([vmulq_u32(t62[0], t132[0])]);
			let t134: R<1> = R([vaddq_u32(x4[0], t133[0])]);
			let t135 = words1(t134);
			stj_u32(t107, t1, |j| (x1 as *mut u8).add(t135[j] as usize * 1));
			let t136 = splat(6u32);
			let t137: R<1> = R([vaddq_u32(x25[0], t136[0])]);
			let t138: R<1> = R([vmulq_u32(t62[0], t137[0])]);
			let t139: R<1> = R([vaddq_u32(x4[0], t138[0])]);
			let t140 = words1(t139);
			stj_u32(t107, t7, |j| (x1 as *mut u8).add(t140[j] as usize * 1));
			x29 = t7;
			x30 = 0u32;
			let mut t141 = t107;
			loop {
				let t142 = splat(x30);
				let t143: R<1> = R([vcltq_u32(t142[0], x24[0])]);
				t141 = R([vandq_u32(t141[0], t143[0])]);
				if !any(&t141) { break; }
				let t144 = splat64(((-1i32) as i64) as u64);
				let t145 = splat64(((-1i32) as i64) as u64);
				let t146 = splat64((x30 as i64) as u64);
				x31 = i3c1f4fb54e7ed30e(l, lid0, t141, x0, x8, x9, t144, t145, t146);
				let t147: R<1> = R([vceqq_u32(x31[0], t1[0])]);
				let t148: R<1> = R([vandq_u32(t141[0], t147[0])]);
				{
					res = R([vbslq_u32(t148[0], t66[0], res[0])]);
					live = R([vbicq_u32(live[0], t148[0])]);
				}
				let t149: R<1> = R([vandq_u32(t141[0], live[0])]);
				if any(&t149) {
					let t150 = cat_w(lo(x31), Z1);
					x33 = i88963862ee3f2f85(l, lid0, t149, x0, x8, t150, &mut x32);
					x34 = t7;
					let t151: R<1> = R([vaddq_u32(x25[0], t66[0])]);
					let t152 = splat(4u32.wrapping_mul(x30));
					x35 = R([vaddq_u32(t151[0], t152[0])]);
					let t153: R<1> = R([vmulq_u32(t62[0], x35[0])]);
					let t154: R<1> = R([vaddq_u32(x4[0], t153[0])]);
					let t155 = words1(t154);
					stj_u32(t149, t7, |j| (x1 as *mut u8).add(t155[j] as usize * 1));
					let t156: R<1> = R([vceqq_u32(x33[0], t8[0])]);
					let t157: R<1> = R([vandq_u32(t149[0], t156[0])]);
					if any(&t157) {
						let t158: R<1>;
						let t159 = bits(&t157);
						if t159.count_ones() <= 2 {
							let t160 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
							let t162 = core::mem::transmute::<R<2>, [u32; 32]>(x32);
							let mut t163 = [0u32; 16];
							let mut t164 = t159;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t160[j], t161[j], ((t162[16 + j] as u64) << 32 | t162[j] as u64) as i64);
								t163[j] = t165;
							}
							t158 = core::mem::transmute::<[u32; 16], R<1>>(t163);
						} else {
							t158 = ib4ba6d4e10d9f135(l, lid0, t157, x1, x4, x35, x32);
						}
						x36 = t158;
						let t166: R<1> = R([vcneq_u32(x36[0], t1[0])]);
						let t167: R<1> = R([vandq_u32(t157[0], t166[0])]);
						if any(&t167) {
							x33 = R([vbslq_u32(t167[0], t121[0], x33[0])]);
							let t168: R<1> = R([vaddq_u32(x36[0], t8[0])]);
							let t169: R<1> = R([vmulq_u32(t62[0], t168[0])]);
							let t170: R<1> = R([vaddq_u32(x4[0], t169[0])]);
							let t171 = ix_on(t167, t170);
							let t172 = ld_u32(x1 as *const u8, t171, 1);
							x34 = R([vbslq_u32(t167[0], t172[0], x34[0])]);
						}
						let t173: R<1> = R([vbicq_u32(t157[0], t166[0])]);
						{
							let t174: R<1>;
							let t175 = bits(&t173);
							if t175.count_ones() <= 2 {
								let mut t176 = [0u32; 16];
								let mut t177 = t175;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x30);
									t176[j] = t178;
								}
								t174 = core::mem::transmute::<[u32; 16], R<1>>(t176);
							} else {
								let t179 = ia74b283322bfa4b0(l, lid0, t173, 0u32, 254u32, x30);
								t174 = splat(t179);
							}
							x34 = R([vbslq_u32(t173[0], t174[0], x34[0])]);
						}
					}
					let t180: R<1> = R([vbicq_u32(t149[0], t156[0])]);
					if any(&t180) {
						let t181: R<1> = R([vceqq_u32(x33[0], t136[0])]);
						let t182: R<1> = R([vandq_u32(t180[0], t181[0])]);
						{
							res = R([vbslq_u32(t182[0], t136[0], res[0])]);
							live = R([vbicq_u32(live[0], t182[0])]);
						}
						let t183: R<1> = R([vbicq_u32(t180[0], t181[0])]);
						if any(&t183) {
							let t184: R<1> = R([vceqq_u32(x33[0], t7[0])]);
							let t185: R<1> = R([vandq_u32(t183[0], t184[0])]);
							{
								res = R([vbslq_u32(t185[0], t66[0], res[0])]);
								live = R([vbicq_u32(live[0], t185[0])]);
							}
						}
					}
					let t186: R<1> = R([vandq_u32(t149[0], live[0])]);
					if any(&t186) {
						let t187: R<1> = R([vceqq_u32(x33[0], t62[0])]);
						let t188: R<1> = R([vceqq_u32(x33[0], t131[0])]);
						let t189: R<1> = R([vorrq_u32(t187[0], t188[0])]);
						let t190: R<1> = R([vandq_u32(t186[0], t189[0])]);
						{
							let t191 = splat(1u32.wrapping_shl(x30 as u32));
							let t192: R<1> = R([vorrq_u32(x29[0], t191[0])]);
							x29 = R([vbslq_u32(t190[0], t192[0], x29[0])]);
						}
						let t193: R<1> = R([vmulq_u32(t62[0], x35[0])]);
						let t194: R<1> = R([vaddq_u32(x4[0], t193[0])]);
						let t195 = words1(t194);
						stj_u32(t186, x33, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196: R<1> = R([vaddq_u32(x35[0], t8[0])]);
						let t197: R<1> = R([vmulq_u32(t62[0], t196[0])]);
						let t198: R<1> = R([vaddq_u32(x4[0], t197[0])]);
						let t199 = words1(t198);
						stj_u32(t186, x34, |j| (x1 as *mut u8).add(t199[j] as usize * 1));
						let t200: R<1> = R([x32[0]]);
						let t201: R<1> = R([vaddq_u32(x35[0], t9[0])]);
						let t202: R<1> = R([vmulq_u32(t62[0], t201[0])]);
						let t203: R<1> = R([vaddq_u32(x4[0], t202[0])]);
						let t204 = words1(t203);
						stj_u32(t186, t200, |j| (x1 as *mut u8).add(t204[j] as usize * 1));
						let t205 = shr64(x32, 32u64 as u32);
						let t206: R<1> = R([t205[0]]);
						let t207: R<1> = R([vaddq_u32(x35[0], t121[0])]);
						let t208: R<1> = R([vmulq_u32(t62[0], t207[0])]);
						let t209: R<1> = R([vaddq_u32(x4[0], t208[0])]);
						let t210 = words1(t209);
						stj_u32(t186, t206, |j| (x1 as *mut u8).add(t210[j] as usize * 1));
					}
				}
				let t211: R<1> = R([vandq_u32(t141[0], live[0])]);
				let t212 = x30;
				x30 = x30.wrapping_add(1u32);
				t141 = R([vandq_u32(t141[0], live[0])]);
			}
			let t213: R<1> = R([vandq_u32(t107[0], live[0])]);
			if any(&t213) {
				let t214: R<1> = R([vaddq_u32(x25[0], t110[0])]);
				let t215: R<1> = R([vmulq_u32(t62[0], t214[0])]);
				let t216: R<1> = R([vaddq_u32(x4[0], t215[0])]);
				let t217 = words1(t216);
				stj_u32(t213, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218: R<1> = R([vmulq_u32(t62[0], x24[0])]);
				let t219: R<1> = R([vaddq_u32(t66[0], t218[0])]);
				let t220: R<1> = R([vaddq_u32(x25[0], t219[0])]);
				x25 = R([vbslq_u32(t213[0], t220[0], x25[0])]);
				x26 = R([vbslq_u32(t213[0], t8[0], x26[0])]);
				let t221 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x27 = R([vbslq_u32(t213[0], t221[0], x27[0])]);
			}
		}
		if any(&live) {
			x37 = 0u32;
			let mut t222 = live;
			loop {
				let t223 = splat(x37);
				let t224: R<1> = R([vcltq_u32(t223[0], x17[0])]);
				t222 = R([vandq_u32(t222[0], t224[0])]);
				if !any(&t222) { break; }
				let mut t225 = Z1;
				x38 = t1;
				let t226: R<1> = R([vcneq_u32(x15[0], t1[0])]);
				let t227: R<1> = R([vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t226[0])]);
				let t228: R<1> = R([vandq_u32(t222[0], t227[0])]);
				{
					x38 = R([vbslq_u32(t228[0], x16[0], x38[0])]);
				}
				let t229: R<1> = R([vbicq_u32(t222[0], t227[0])]);
				if any(&t229) {
					let t230: R<1> = R([vcneq_u32(x15[0], t1[0])]);
					let t231: R<1> = R([vorrq_u32(vdupq_n_u32(if x37 > 0u32 { u32::MAX } else { 0 }), t230[0])]);
					x39 = R([vorrq_u32(t231[0], x23[0])]);
					x40 = 0u32;
					let mut t232 = t229;
					loop {
						let t233 = splat(x40);
						let t234: R<1> = R([vcltq_u32(t233[0], x17[0])]);
						let t235: R<1> = R([vceqq_u32(x38[0], t1[0])]);
						let t236: R<1> = R([vandq_u32(t234[0], t235[0])]);
						let t237: R<1> = R([vandq_u32(t236[0], x39[0])]);
						t232 = R([vandq_u32(t232[0], t237[0])]);
						if !any(&t232) { break; }
						let t238 = shr64(x28, (x40 as u64) as u32);
						let t239: R<1> = R([vandq_u32(t238[0], t8[0])]);
						let t240 = eq64(cat_w(t239, Z1), splat64(0u64));
						let t241: R<1> = R([vandq_u32(t232[0], t240[0])]);
						let mut t242: R<1> = t240;
						if any(&t241) {
							let t243 = splat(x40);
							let t244 = iad54ee88b72cd3bc(l, lid0, t241, x0, x8, x9, t243);
							let t245 = i4bb4bc6d52f21424(l, lid0, t241, x0, x1, x4, x25, x8, x9, t244, x11, x23, x10);
							t242 = R([vbslq_u32(t241[0], t245[0], t242[0])]);
						}
						let t246: R<1> = R([vandq_u32(t232[0], t242[0])]);
						{
							let t247 = splat(x40);
							x38 = R([vbslq_u32(t246[0], t247[0], x38[0])]);
						}
						let t248: R<1> = R([vandq_u32(t232[0], live[0])]);
						let t249 = x40;
						x40 = x40.wrapping_add(1u32);
					}
					x41 = R([vcneq_u32(x38[0], t1[0])]);
					x42 = 0u32;
					let mut t250 = t229;
					loop {
						let t251 = bits(&t250);
						if t251.count_ones() <= 2 {
							let mut t252 = t251;
							while t252 != 0 {
								let j = t252.trailing_zeros() as usize;
								t252 &= t252 - 1;
								let t253 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let mut x17_j: u32 = t253[j];
								let t254 = core::mem::transmute::<R<2>, [u32; 32]>(x28);
								let mut x28_j: u64 = (t254[16 + j] as u64) << 32 | t254[j] as u64;
								let t255 = core::mem::transmute::<R<1>, [u32; 16]>(x38);
								let mut x38_j: u32 = t255[j];
								let mut x42_j: u32 = x42;
								loop {
									let mut t256: bool = x42_j < x17_j;
									if t256 {
										t256 = x38_j == 4294967295u32;
									}
									if !t256 { break; }
									if (((((x28_j).wrapping_shr((((x42_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x38_j = x42_j;
									}
									let t257 = x42_j;
									x42_j = x42_j.wrapping_add(1u32);
								}
								let mut t258 = words1(x38);
								t258[j] = x38_j as u32;
								x38 = regs1(t258);
							}
							break;
						}
						let t259 = splat(x42);
						let t260: R<1> = R([vcltq_u32(t259[0], x17[0])]);
						let t261: R<1> = R([vceqq_u32(x38[0], t1[0])]);
						let t262: R<1> = R([vandq_u32(t260[0], t261[0])]);
						t250 = R([vandq_u32(t250[0], t262[0])]);
						if !any(&t250) { break; }
						let t263 = shr64(x28, (x42 as u64) as u32);
						let t264: R<1> = R([vandq_u32(t263[0], t8[0])]);
						let t265 = eq64(cat_w(t264, Z1), splat64(0u64));
						let t266: R<1> = R([vandq_u32(t250[0], t265[0])]);
						{
							let t267 = splat(x42);
							x38 = R([vbslq_u32(t266[0], t267[0], x38[0])]);
						}
						let t268: R<1> = R([vandq_u32(t250[0], live[0])]);
						let t269 = x42;
						x42 = x42.wrapping_add(1u32);
					}
					let t270: R<1> = R([vcneq_u32(x38[0], t1[0])]);
					let t271 = splat(if x7 { u32::MAX } else { 0 });
					let t272: R<1> = R([vandq_u32(t270[0], t271[0])]);
					let t273: R<1> = R([vmvnq_u32(x41[0])]);
					let t274: R<1> = R([vandq_u32(t272[0], t273[0])]);
					let t275: R<1> = R([vandq_u32(t229[0], t274[0])]);
					if any(&t275) {
						let t276 = iad54ee88b72cd3bc(l, lid0, t275, x0, x8, x9, x38);
						let t277 = splat(a2);
						x43 = ida951a5a039503cf(l, lid0, t275, t5, t277, t276, t62);
						let t278 = ne64(x43, x12);
						let t279 = ne64(x43, x13);
						let t280: R<1> = R([vandq_u32(t278[0], t279[0])]);
						let t281 = ne64(x43, x14);
						let t282: R<1> = R([vandq_u32(t280[0], t281[0])]);
						let t283: R<1> = R([vandq_u32(t275[0], t282[0])]);
						if any(&t283) {
							x38 = R([vbslq_u32(t283[0], t1[0], x38[0])]);
							x44 = 0u32;
							let mut t284 = t283;
							loop {
								let t285: R<1> = R([vceqq_u32(x38[0], t1[0])]);
								let t286: R<1> = R([vandq_u32(vdupq_n_u32(if x44 < 64u32 { u32::MAX } else { 0 }), t285[0])]);
								t284 = R([vandq_u32(t284[0], t286[0])]);
								if !any(&t284) { break; }
								let t287 = splat(x44);
								let t288: R<1> = R([vaddq_u32(x6[0], t287[0])]);
								let t289 = ix_on(t284, t288);
								x45 = ld_u8(x5 as *const u8, t289, 1);
								let t290: R<1> = R([vcltq_u32(x45[0], x17[0])]);
								let mut t291 = Z2;
								let t292: R<1> = R([vandq_u32(t284[0], t290[0])]);
								let t293: R<1> = R([vbicq_u32(t284[0], t290[0])]);
								if any(&t292) {
									let t294 = iad54ee88b72cd3bc(l, lid0, t292, x0, x8, x9, x45);
									let t295 = ida951a5a039503cf(l, lid0, t292, t5, t277, t294, t62);
									t291 = R(core::array::from_fn(|r| vbslq_u32(t292[0], t295[r], t291[r])));
								}
								{
									t291 = R(core::array::from_fn(|r| vbslq_u32(t293[0], x12[r], t291[r])));
								}
								x46 = t291;
								let t296: R<1> = R([vcltq_u32(x45[0], x17[0])]);
								let t297: R<1> = R([x45[0]]);
								let t298 = shrv64(x28, t297);
								let t299: R<1> = R([vandq_u32(t298[0], t8[0])]);
								let t300 = eq64(cat_w(t299, Z1), splat64(0u64));
								let t301: R<1> = R([vandq_u32(t296[0], t300[0])]);
								let t302 = ne64(x46, x12);
								let t303: R<1> = R([vandq_u32(t301[0], t302[0])]);
								let t304 = ne64(x46, x13);
								let t305: R<1> = R([vandq_u32(t303[0], t304[0])]);
								let t306 = ne64(x46, x14);
								let t307: R<1> = R([vandq_u32(t305[0], t306[0])]);
								let t308: R<1> = R([vandq_u32(t284[0], t307[0])]);
								{
									x38 = R([vbslq_u32(t308[0], x45[0], x38[0])]);
								}
								let t309: R<1> = R([vandq_u32(t284[0], live[0])]);
								let t310 = x44;
								x44 = x44.wrapping_add(1u32);
							}
						}
					}
				}
				let t311: R<1> = R([x38[0]]);
				let t312 = shlv64(splat64(1u64), t311);
				let t313 = x28 | t312;
				x28 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t313[r], x28[r])));
				x47 = iad54ee88b72cd3bc(l, lid0, t222, x0, x8, x9, x38);
				x48 = ic7a29c5649eb8755(l, lid0, t222, x0, x47);
				x49 = i23e7bf80acfcc569(l, lid0, t222, x0, x47);
				let t314 = splat(a2);
				x50 = ida951a5a039503cf(l, lid0, t222, t5, t314, x47, t62);
				let t315 = splat(5u32);
				x51 = ida951a5a039503cf(l, lid0, t222, t5, t314, x47, t315);
				x52 = i2435627b751929a8(l, lid0, t222, x0, x8, x9, x48, x49);
				let t316 = eq64(x50, x14);
				let t317: R<1> = R([vandq_u32(t222[0], t316[0])]);
				if any(&t317) {
					x53 = x25;
					x54 = if1308bc634c93d00(l, lid0, t317, x0, x1, x4, x25, x8, x9, x47, &mut x26, &mut x53);
					let t318: R<1> = R([vcneq_u32(x54[0], t7[0])]);
					let t319: R<1> = R([vandq_u32(t317[0], t318[0])]);
					{
						res = R([vbslq_u32(t319[0], x54[0], res[0])]);
						live = R([vbicq_u32(live[0], t319[0])]);
					}
					let t320: R<1> = R([vbicq_u32(vandq_u32(t317[0], live[0]), t225[0])]);
					if any(&t320) {
						x25 = R([vbslq_u32(t320[0], x53[0], x25[0])]);
						t225 = R([vorrq_u32(t225[0], t320[0])]);
					}
				}
				let t321: R<1> = R([vbicq_u32(vandq_u32(t222[0], live[0]), t225[0])]);
				if any(&t321) {
					let t322: R<1> = R([vcneq_u32(x15[0], t1[0])]);
					x55 = R([vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t322[0])]);
					let t323: R<1> = R([vceqq_u32(x15[0], t1[0])]);
					let t324 = eq64(x50, x12);
					let t325: R<1> = R([vorrq_u32(t323[0], t324[0])]);
					let mut t326 = Z1;
					let t327: R<1> = R([vandq_u32(t321[0], t325[0])]);
					let t328: R<1> = R([vbicq_u32(t321[0], t325[0])]);
					{
						t326 = R([vbslq_u32(t327[0], t7[0], t326[0])]);
					}
					{
						let mut t329 = Z1;
						let t330: R<1> = R([vandq_u32(t328[0], x55[0])]);
						let t331: R<1> = R([vbicq_u32(t328[0], x55[0])]);
						{
							t329 = R([vbslq_u32(t330[0], t9[0], t329[0])]);
						}
						{
							let t332: R<1> = R([vcltq_u32(x38[0], x16[0])]);
							let mut t333 = Z1;
							let t334: R<1> = R([vandq_u32(t331[0], t332[0])]);
							let t335: R<1> = R([vbicq_u32(t331[0], t332[0])]);
							{
								t333 = R([vbslq_u32(t334[0], t62[0], t333[0])]);
							}
							{
								let t336 = splat(3u32);
								t333 = R([vbslq_u32(t335[0], t336[0], t333[0])]);
							}
							t329 = R([vbslq_u32(t331[0], t333[0], t329[0])]);
						}
						t326 = R([vbslq_u32(t328[0], t329[0], t326[0])]);
					}
					x56 = t326;
					x57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x59 = 0u32;
					let mut t337 = t321;
					loop {
						let t338 = splat(x59);
						let t339: R<1> = R([vcltq_u32(t338[0], x52[0])]);
						t337 = R([vandq_u32(t337[0], t339[0])]);
						if !any(&t337) { break; }
						let t340 = splat64((x59 as i64) as u64);
						x60 = i3c1f4fb54e7ed30e(l, lid0, t337, x0, x8, x9, x48, x49, t340);
						let t341: R<1> = R([vceqq_u32(x60[0], t1[0])]);
						let t342: R<1> = R([vandq_u32(t337[0], t341[0])]);
						{
							res = R([vbslq_u32(t342[0], t66[0], res[0])]);
							live = R([vbicq_u32(live[0], t342[0])]);
						}
						let t343: R<1> = R([vandq_u32(t337[0], live[0])]);
						if any(&t343) {
							let t344 = cat_w(lo(x60), Z1);
							x62 = i88963862ee3f2f85(l, lid0, t343, x0, x8, t344, &mut x61);
							let t345: R<1> = R([vceqq_u32(x62[0], t7[0])]);
							let t346: R<1> = R([vandq_u32(t343[0], t345[0])]);
							{
								res = R([vbslq_u32(t346[0], t66[0], res[0])]);
								live = R([vbicq_u32(live[0], t346[0])]);
							}
							let t347: R<1> = R([vandq_u32(t343[0], live[0])]);
							if any(&t347) {
								let t348: R<1> = R([vceqq_u32(x62[0], t8[0])]);
								let t349: R<1> = R([vandq_u32(t347[0], t348[0])]);
								let mut t350: R<1> = t348;
								if any(&t349) {
									let t351: R<1>;
									let t352 = bits(&t349);
									if t352.count_ones() <= 2 {
										let t353 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t354 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
										let t355 = core::mem::transmute::<R<2>, [u32; 32]>(x61);
										let mut t356 = [0u32; 16];
										let mut t357 = t352;
										while t357 != 0 {
											let j = t357.trailing_zeros() as usize;
											t357 &= t357 - 1;
											let t358 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t353[j], t354[j], ((t355[16 + j] as u64) << 32 | t355[j] as u64) as i64);
											t356[j] = t358;
										}
										t351 = core::mem::transmute::<[u32; 16], R<1>>(t356);
									} else {
										t351 = ib4ba6d4e10d9f135(l, lid0, t349, x1, x4, x25, x61);
									}
									let t359: R<1> = R([vceqq_u32(t351[0], t1[0])]);
									t350 = R([vbslq_u32(t349[0], t359[0], t350[0])]);
								}
								let t360: R<1> = R([vandq_u32(t347[0], t350[0])]);
								{
									let t361 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
									x57 = R([vbslq_u32(t360[0], t361[0], x57[0])]);
								}
								let t362 = splat(6u32);
								let t363: R<1> = R([vceqq_u32(x62[0], t362[0])]);
								let t364: R<1> = R([vandq_u32(t347[0], t363[0])]);
								{
									let t365 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
									x58 = R([vbslq_u32(t364[0], t365[0], x58[0])]);
								}
							}
						}
						let t366: R<1> = R([vandq_u32(t337[0], live[0])]);
						let t367 = x59;
						x59 = x59.wrapping_add(1u32);
						t337 = R([vandq_u32(t337[0], live[0])]);
					}
					let t368: R<1> = R([vbicq_u32(vandq_u32(t321[0], live[0]), t225[0])]);
					if any(&t368) {
						let t369 = eq64(x50, x12);
						let mut t370 = Z1;
						let t371: R<1> = R([vandq_u32(t368[0], t369[0])]);
						let t372: R<1> = R([vbicq_u32(t368[0], t369[0])]);
						{
							t370 = R([vbslq_u32(t371[0], t1[0], t370[0])]);
						}
						if any(&t372) {
							let t373: R<1>;
							let t374 = bits(&t372);
							if t374.count_ones() <= 2 {
								let t375 = core::mem::transmute::<R<2>, [u32; 32]>(x51);
								let t376 = core::mem::transmute::<R<1>, [u32; 16]>(x52);
								let mut t377 = [0u32; 16];
								let mut t378 = t374;
								while t378 != 0 {
									let j = t378.trailing_zeros() as usize;
									t378 &= t378 - 1;
									let t379 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t375[16 + j] as u64) << 32 | t375[j] as u64) as i64, t376[j]);
									t377[j] = t379;
								}
								t373 = core::mem::transmute::<[u32; 16], R<1>>(t377);
							} else {
								let t380 = splat64(x1 as usize as u64);
								t373 = i038018cbe473ba35(l, lid0, t372, t380, x51, x52);
							}
							t370 = R([vbslq_u32(t372[0], t373[0], t370[0])]);
						}
						x63 = t370;
						x66 = t7;
						let t381 = eq64(x50, x12);
						let t382: R<1> = R([vandq_u32(t368[0], t381[0])]);
						if any(&t382) {
							x67 = t1;
							x68 = 0u32;
							let mut t383 = t382;
							loop {
								let t384: R<1> = R([vceqq_u32(x67[0], t1[0])]);
								let t385: R<1> = R([vandq_u32(vdupq_n_u32(if x68 < 6u32 { u32::MAX } else { 0 }), t384[0])]);
								t383 = R([vandq_u32(t383[0], t385[0])]);
								if !any(&t383) { break; }
								let t386: R<2>;
								let t387 = bits(&t383);
								if t387.count_ones() <= 2 {
									let mut t388 = [0u32; 32];
									let mut t389 = t387;
									while t389 != 0 {
										let j = t389.trailing_zeros() as usize;
										t389 &= t389 - 1;
										let t390 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x68));
										let t391: u64 = t390 as u64;
										t388[j] = t391 as u32;
										t388[16 + j] = (t391 >> 32) as u32;
									}
									t386 = core::mem::transmute::<[u32; 32], R<2>>(t388);
								} else {
									let t392 = i33c18fc931fb820f(l, lid0, t383, x1, 7u32.wrapping_add(x68));
									t386 = splat64(t392 as u64);
								}
								let t393 = ne64(t386, splat64(0i64 as u64));
								let t394: R<1> = R([vandq_u32(t383[0], t393[0])]);
								let mut t395: R<1> = t393;
								if any(&t394) {
									let t396: R<2>;
									let t397 = bits(&t394);
									if t397.count_ones() <= 2 {
										let mut t398 = [0u32; 32];
										let mut t399 = t397;
										while t399 != 0 {
											let j = t399.trailing_zeros() as usize;
											t399 &= t399 - 1;
											let t400 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x68));
											let t401: u64 = t400 as u64;
											t398[j] = t401 as u32;
											t398[16 + j] = (t401 >> 32) as u32;
										}
										t396 = core::mem::transmute::<[u32; 32], R<2>>(t398);
									} else {
										let t402 = i33c18fc931fb820f(l, lid0, t394, x1, 7u32.wrapping_add(x68));
										t396 = splat64(t402 as u64);
									}
									let t403 = eq64(t396, x51);
									t395 = R([vbslq_u32(t394[0], t403[0], t395[0])]);
								}
								let t404: R<1> = R([vandq_u32(t383[0], t395[0])]);
								{
									let t405 = splat(x68);
									x67 = R([vbslq_u32(t404[0], t405[0], x67[0])]);
								}
								let t406: R<1> = R([vandq_u32(t383[0], live[0])]);
								let t407 = x68;
								x68 = x68.wrapping_add(1u32);
							}
							let t408: R<1> = R([vceqq_u32(x67[0], t1[0])]);
							let t409: R<1> = R([vandq_u32(t382[0], t408[0])]);
							{
								let t410 = splat(7u32);
								res = R([vbslq_u32(t409[0], t410[0], res[0])]);
								live = R([vbicq_u32(live[0], t409[0])]);
							}
							let t411: R<1> = R([vbicq_u32(vandq_u32(t382[0], live[0]), t225[0])]);
							if any(&t411) {
								let t412: R<1> = R([vorrq_u32(x57[0], x58[0])]);
								let t413: R<1> = R([vandq_u32(t411[0], t412[0])]);
								{
									res = R([vbslq_u32(t413[0], t315[0], res[0])]);
									live = R([vbicq_u32(live[0], t413[0])]);
								}
								let t414: R<1> = R([vbicq_u32(vandq_u32(t411[0], live[0]), t225[0])]);
								if any(&t414) {
									x64 = R([vbslq_u32(t414[0], t315[0], x64[0])]);
									x65 = R([vbslq_u32(t414[0], x67[0], x65[0])]);
								}
							}
						}
						let t415: R<1> = R([vbicq_u32(t368[0], t381[0])]);
						if any(&t415) {
							let t416 = eq64(x50, x13);
							let t417: R<1> = R([vandq_u32(t415[0], t416[0])]);
							if any(&t417) {
								let t418: R<1> = R([vmvnq_u32(x55[0])]);
								let t419: R<1> = R([vandq_u32(t418[0], x57[0])]);
								let t420: R<1> = R([vandq_u32(t417[0], t419[0])]);
								{
									res = R([vbslq_u32(t420[0], t62[0], res[0])]);
									live = R([vbicq_u32(live[0], t420[0])]);
								}
								let t421: R<1> = R([vbicq_u32(vandq_u32(t417[0], live[0]), t225[0])]);
								if any(&t421) {
									let mut t422 = Z1;
									let t423: R<1> = R([vandq_u32(t421[0], x55[0])]);
									let t424: R<1> = R([vbicq_u32(t421[0], x55[0])]);
									{
										t422 = R([vbslq_u32(t423[0], t8[0], t422[0])]);
									}
									{
										t422 = R([vbslq_u32(t424[0], t62[0], t422[0])]);
									}
									x64 = R([vbslq_u32(t421[0], t422[0], x64[0])]);
									let t425: R<1> = R([vceqq_u32(x63[0], t1[0])]);
									let mut t426 = Z1;
									let t427: R<1> = R([vandq_u32(t421[0], t425[0])]);
									let t428: R<1> = R([vbicq_u32(t421[0], t425[0])]);
									{
										let t429 = splat(255u32);
										t426 = R([vbslq_u32(t427[0], t429[0], t426[0])]);
									}
									{
										t426 = R([vbslq_u32(t428[0], x63[0], t426[0])]);
									}
									x65 = R([vbslq_u32(t421[0], t426[0], x65[0])]);
									x66 = R([vbslq_u32(t421[0], t8[0], x66[0])]);
								}
							}
							let t430: R<1> = R([vbicq_u32(t415[0], t416[0])]);
							if any(&t430) {
								let t431: R<1> = R([vmvnq_u32(x11[0])]);
								let t432: R<1> = R([vandq_u32(x58[0], t431[0])]);
								let t433: R<1> = R([vmvnq_u32(x23[0])]);
								let t434: R<1> = R([vandq_u32(t432[0], t433[0])]);
								let t435: R<1> = R([vorrq_u32(x57[0], t434[0])]);
								let t436: R<1> = R([vbicq_u32(t430[0], t435[0])]);
								let mut t437: R<1> = t435;
								if any(&t436) {
									let t438: R<1> = R([vmvnq_u32(x11[0])]);
									let t439: R<1> = R([vandq_u32(t436[0], t438[0])]);
									let mut t440: R<1> = t438;
									if any(&t439) {
										let t441 = eq64(x51, x10);
										let t442: R<1> = R([vbicq_u32(t439[0], t441[0])]);
										let mut t443: R<1> = t441;
										if any(&t442) {
											let t444 = i5a85005bef3fa198(l, lid0, t442, x0, x51);
											t443 = R([vbslq_u32(t442[0], t444[0], t443[0])]);
										}
										t440 = R([vbslq_u32(t439[0], t443[0], t440[0])]);
									}
									t437 = R([vbslq_u32(t436[0], t440[0], t437[0])]);
								}
								x69 = t437;
								let t445: R<1> = R([vandq_u32(x69[0], x27[0])]);
								let t446: R<1> = R([vorrq_u32(x55[0], t445[0])]);
								let mut t447 = Z1;
								let t448: R<1> = R([vandq_u32(t430[0], t446[0])]);
								let t449: R<1> = R([vbicq_u32(t430[0], t446[0])]);
								{
									t447 = R([vbslq_u32(t448[0], t8[0], t447[0])]);
								}
								{
									let mut t450 = Z1;
									let t451: R<1> = R([vandq_u32(t449[0], x69[0])]);
									let t452: R<1> = R([vbicq_u32(t449[0], x69[0])]);
									{
										t450 = R([vbslq_u32(t451[0], t9[0], t450[0])]);
									}
									{
										let t453 = splat(3u32);
										t450 = R([vbslq_u32(t452[0], t453[0], t450[0])]);
									}
									t447 = R([vbslq_u32(t449[0], t450[0], t447[0])]);
								}
								x64 = R([vbslq_u32(t430[0], t447[0], x64[0])]);
								let t454: R<1> = R([vceqq_u32(x63[0], t1[0])]);
								let mut t455 = Z1;
								let t456: R<1> = R([vandq_u32(t430[0], t454[0])]);
								let t457: R<1> = R([vbicq_u32(t430[0], t454[0])]);
								{
									let t458 = splat(255u32);
									t455 = R([vbslq_u32(t456[0], t458[0], t455[0])]);
								}
								{
									t455 = R([vbslq_u32(t457[0], x63[0], t455[0])]);
								}
								x65 = R([vbslq_u32(t430[0], t455[0], x65[0])]);
							}
						}
						let t459: R<1> = R([vbicq_u32(vandq_u32(t368[0], live[0]), t225[0])]);
						if any(&t459) {
							x70 = t1;
							x71 = splat(255u32);
							let t460: R<1> = R([vceqq_u32(x64[0], t8[0])]);
							let t461: R<1> = R([vceqq_u32(x64[0], t9[0])]);
							let t462: R<1> = R([vorrq_u32(t460[0], t461[0])]);
							let t463: R<1> = R([vandq_u32(t459[0], t462[0])]);
							if any(&t463) {
								let t464: R<1> = R([vceqq_u32(x63[0], t1[0])]);
								let mut t465 = Z1;
								let t466: R<1> = R([vandq_u32(t463[0], t464[0])]);
								let t467: R<1> = R([vbicq_u32(t463[0], t464[0])]);
								{
									t465 = R([vbslq_u32(t466[0], t1[0], t465[0])]);
								}
								if any(&t467) {
									let t468: R<1>;
									let t469 = bits(&t467);
									if t469.count_ones() <= 2 {
										let t470 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
										let mut t471 = [0u32; 16];
										let mut t472 = t469;
										while t472 != 0 {
											let j = t472.trailing_zeros() as usize;
											t472 &= t472 - 1;
											let t473 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t470[j]);
											t471[j] = t473;
										}
										t468 = core::mem::transmute::<[u32; 16], R<1>>(t471);
									} else {
										t468 = i353605ab1b6da8e1(l, lid0, t467, x63);
									}
									t465 = R([vbslq_u32(t467[0], t468[0], t465[0])]);
								}
								x72 = t465;
								x73 = t1;
								let t474: R<1> = R([vcneq_u32(x72[0], t1[0])]);
								let t475: R<1> = R([vandq_u32(t463[0], t474[0])]);
								if any(&t475) {
									let t476 = cat_w(lo(x72), Z1);
									x74 = i3c1f4fb54e7ed30e(l, lid0, t475, x0, x8, x9, x48, x49, t476);
									let t477: R<1> = R([vcneq_u32(x74[0], t1[0])]);
									let t478: R<1> = R([vandq_u32(t475[0], t477[0])]);
									let mut t479: R<1> = t477;
									if any(&t478) {
										let t480 = cat_w(lo(x74), Z1);
										let t481 = i88963862ee3f2f85(l, lid0, t478, x0, x8, t480, &mut x75);
										let t482: R<1> = R([vceqq_u32(t481[0], t8[0])]);
										t479 = R([vbslq_u32(t478[0], t482[0], t479[0])]);
									}
									let t483: R<1> = R([vandq_u32(t475[0], t479[0])]);
									if any(&t483) {
										let t484: R<1>;
										let t485 = bits(&t483);
										if t485.count_ones() <= 2 {
											let t486 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let t487 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
											let t488 = core::mem::transmute::<R<2>, [u32; 32]>(x75);
											let mut t489 = [0u32; 16];
											let mut t490 = t485;
											while t490 != 0 {
												let j = t490.trailing_zeros() as usize;
												t490 &= t490 - 1;
												let t491 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t486[j], t487[j], ((t488[16 + j] as u64) << 32 | t488[j] as u64) as i64);
												t489[j] = t491;
											}
											t484 = core::mem::transmute::<[u32; 16], R<1>>(t489);
										} else {
											t484 = ib4ba6d4e10d9f135(l, lid0, t483, x1, x4, x25, x75);
										}
										x76 = t484;
										let t492: R<1> = R([vcneq_u32(x76[0], t1[0])]);
										let t493: R<1> = R([vandq_u32(t483[0], t492[0])]);
										if any(&t493) {
											let t494: R<1> = R([vaddq_u32(x76[0], t8[0])]);
											let t495: R<1> = R([vmulq_u32(t62[0], t494[0])]);
											let t496: R<1> = R([vaddq_u32(x4[0], t495[0])]);
											let t497 = ix_on(t493, t496);
											x77 = ld_u32(x1 as *const u8, t497, 1);
											let t498: R<1>;
											let t499 = bits(&t493);
											if t499.count_ones() <= 2 {
												let t500 = core::mem::transmute::<R<1>, [u32; 16]>(x77);
												let mut t501 = [0u32; 16];
												let mut t502 = t499;
												while t502 != 0 {
													let j = t502.trailing_zeros() as usize;
													t502 &= t502 - 1;
													let t503 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t500[j]);
													t501[j] = t503;
												}
												t498 = core::mem::transmute::<[u32; 16], R<1>>(t501);
											} else {
												t498 = i417e6678c131dda1(l, lid0, t493, x77);
											}
											let t504 = splat(6u32);
											let t505: R<1> = R([vcltq_u32(t498[0], t504[0])]);
											let t506: R<1> = R([vandq_u32(t493[0], t505[0])]);
											let mut t507: R<1> = t505;
											if any(&t506) {
												let t508: R<1>;
												let t509 = bits(&t506);
												if t509.count_ones() <= 2 {
													let t510 = core::mem::transmute::<R<1>, [u32; 16]>(x77);
													let mut t511 = [0u32; 16];
													let mut t512 = t509;
													while t512 != 0 {
														let j = t512.trailing_zeros() as usize;
														t512 &= t512 - 1;
														let t513 = iacc2235152d60125(l, lid0, splat(u32::MAX), t510[j]);
														t511[j] = t513;
													}
													t508 = core::mem::transmute::<[u32; 16], R<1>>(t511);
												} else {
													t508 = i8befe95a94bef25a(l, lid0, t506, x77);
												}
												let t514: R<1>;
												let t515 = bits(&t506);
												if t515.count_ones() <= 2 {
													let t516 = core::mem::transmute::<R<1>, [u32; 16]>(x77);
													let mut t517 = [0u32; 16];
													let mut t518 = t515;
													while t518 != 0 {
														let j = t518.trailing_zeros() as usize;
														t518 &= t518 - 1;
														let t519 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t516[j]);
														t517[j] = t519;
													}
													t514 = core::mem::transmute::<[u32; 16], R<1>>(t517);
												} else {
													t514 = i417e6678c131dda1(l, lid0, t506, x77);
												}
												let t520: R<1>;
												let t521 = bits(&t506);
												if t521.count_ones() <= 2 {
													let t522 = core::mem::transmute::<R<1>, [u32; 16]>(t514);
													let mut t523 = [0u32; 16];
													let mut t524 = t521;
													while t524 != 0 {
														let j = t524.trailing_zeros() as usize;
														t524 &= t524 - 1;
														let t525 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t522[j]);
														t523[j] = t525;
													}
													t520 = core::mem::transmute::<[u32; 16], R<1>>(t523);
												} else {
													t520 = i353605ab1b6da8e1(l, lid0, t506, t514);
												}
												let t526: R<1> = R([vceqq_u32(t508[0], t520[0])]);
												t507 = R([vbslq_u32(t506[0], t526[0], t507[0])]);
											}
											let t527: R<1> = R([vandq_u32(t493[0], t507[0])]);
											{
												x73 = R([vbslq_u32(t527[0], x77[0], x73[0])]);
											}
										}
									}
								}
								let t528: R<1> = R([vcneq_u32(x73[0], t1[0])]);
								let t529: R<1> = R([vandq_u32(t463[0], t528[0])]);
								{
									let t530: R<1>;
									let t531 = bits(&t529);
									if t531.count_ones() <= 2 {
										let t532 = core::mem::transmute::<R<1>, [u32; 16]>(x73);
										let mut t533 = [0u32; 16];
										let mut t534 = t531;
										while t534 != 0 {
											let j = t534.trailing_zeros() as usize;
											t534 &= t534 - 1;
											let t535 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t532[j]);
											t533[j] = t535;
										}
										t530 = core::mem::transmute::<[u32; 16], R<1>>(t533);
									} else {
										t530 = iede3aa064b7dd162(l, lid0, t529, x73);
									}
									x71 = R([vbslq_u32(t529[0], t530[0], x71[0])]);
								}
								let t536: R<1> = R([vbicq_u32(t463[0], t528[0])]);
								{
									let t537 = splat(6u32);
									let t538: R<1> = R([vceqq_u32(x63[0], t537[0])]);
									let t539: R<1> = R([vandq_u32(x11[0], t538[0])]);
									let t540: R<1> = R([vmvnq_u32(t539[0])]);
									let t541: R<1> = R([vorrq_u32(t540[0], x55[0])]);
									let t542: R<1> = R([vandq_u32(t536[0], t541[0])]);
									{
										x70 = R([vbslq_u32(t542[0], x26[0], x70[0])]);
										x71 = R([vbslq_u32(t542[0], x26[0], x71[0])]);
										let t543 = x26;
										x26 = R([vsubq_u32(x26[0], t542[0])]);
									}
								}
							}
							let t544: R<1> = R([vmulq_u32(t62[0], x25[0])]);
							let t545: R<1> = R([vaddq_u32(x4[0], t544[0])]);
							let t546 = words1(t545);
							stj_u32(t459, x64, |j| (x1 as *mut u8).add(t546[j] as usize * 1));
							let t547: R<1> = R([x51[0]]);
							let t548: R<1> = R([vaddq_u32(x25[0], t8[0])]);
							let t549: R<1> = R([vmulq_u32(t62[0], t548[0])]);
							let t550: R<1> = R([vaddq_u32(x4[0], t549[0])]);
							let t551 = words1(t550);
							stj_u32(t459, t547, |j| (x1 as *mut u8).add(t551[j] as usize * 1));
							let t552: R<1> = R([vaddq_u32(x25[0], t9[0])]);
							let t553: R<1> = R([vmulq_u32(t62[0], t552[0])]);
							let t554: R<1> = R([vaddq_u32(x4[0], t553[0])]);
							let t555 = words1(t554);
							stj_u32(t459, x52, |j| (x1 as *mut u8).add(t555[j] as usize * 1));
							let t556: R<1> = R([vshlq_u32(x56[0], vdupq_n_s32((8u32 & 31) as i32))]);
							let t557: R<1> = R([vorrq_u32(x65[0], t556[0])]);
							let t558: R<1> = R([vshlq_u32(x66[0], vdupq_n_s32((16u32 & 31) as i32))]);
							let t559: R<1> = R([vorrq_u32(t557[0], t558[0])]);
							let t560 = splat(3u32);
							let t561: R<1> = R([vaddq_u32(x25[0], t560[0])]);
							let t562: R<1> = R([vmulq_u32(t62[0], t561[0])]);
							let t563: R<1> = R([vaddq_u32(x4[0], t562[0])]);
							let t564 = words1(t563);
							stj_u32(t459, t559, |j| (x1 as *mut u8).add(t564[j] as usize * 1));
							let t565: R<1> = R([x48[0]]);
							let t566: R<1> = R([vaddq_u32(x25[0], t62[0])]);
							let t567: R<1> = R([vmulq_u32(t62[0], t566[0])]);
							let t568: R<1> = R([vaddq_u32(x4[0], t567[0])]);
							let t569 = words1(t568);
							stj_u32(t459, t565, |j| (x1 as *mut u8).add(t569[j] as usize * 1));
							let t570: R<1> = R([x49[0]]);
							let t571: R<1> = R([vaddq_u32(x25[0], t315[0])]);
							let t572: R<1> = R([vmulq_u32(t62[0], t571[0])]);
							let t573: R<1> = R([vaddq_u32(x4[0], t572[0])]);
							let t574 = words1(t573);
							stj_u32(t459, t570, |j| (x1 as *mut u8).add(t574[j] as usize * 1));
							let t575 = splat(6u32);
							let t576: R<1> = R([vaddq_u32(x25[0], t575[0])]);
							let t577: R<1> = R([vmulq_u32(t62[0], t576[0])]);
							let t578: R<1> = R([vaddq_u32(x4[0], t577[0])]);
							let t579 = words1(t578);
							stj_u32(t459, x70, |j| (x1 as *mut u8).add(t579[j] as usize * 1));
							x78 = t7;
							x79 = 0u32;
							let mut t580 = t459;
							loop {
								let t581 = splat(x79);
								let t582: R<1> = R([vcltq_u32(t581[0], x52[0])]);
								t580 = R([vandq_u32(t580[0], t582[0])]);
								if !any(&t580) { break; }
								let t583 = splat64((x79 as i64) as u64);
								x80 = i3c1f4fb54e7ed30e(l, lid0, t580, x0, x8, x9, x48, x49, t583);
								let t584 = cat_w(lo(x80), Z1);
								x82 = i88963862ee3f2f85(l, lid0, t580, x0, x8, t584, &mut x81);
								x83 = t7;
								let t585: R<1> = R([vaddq_u32(x25[0], t66[0])]);
								let t586 = splat(4u32.wrapping_mul(x79));
								x84 = R([vaddq_u32(t585[0], t586[0])]);
								let t587: R<1> = R([vmulq_u32(t62[0], x84[0])]);
								let t588: R<1> = R([vaddq_u32(x4[0], t587[0])]);
								let t589 = words1(t588);
								stj_u32(t580, t7, |j| (x1 as *mut u8).add(t589[j] as usize * 1));
								let t590: R<1> = R([vceqq_u32(x82[0], t8[0])]);
								let t591: R<1> = R([vandq_u32(t580[0], t590[0])]);
								if any(&t591) {
									let t592: R<1>;
									let t593 = bits(&t591);
									if t593.count_ones() <= 2 {
										let t594 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t595 = core::mem::transmute::<R<1>, [u32; 16]>(x84);
										let t596 = core::mem::transmute::<R<2>, [u32; 32]>(x81);
										let mut t597 = [0u32; 16];
										let mut t598 = t593;
										while t598 != 0 {
											let j = t598.trailing_zeros() as usize;
											t598 &= t598 - 1;
											let t599 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t594[j], t595[j], ((t596[16 + j] as u64) << 32 | t596[j] as u64) as i64);
											t597[j] = t599;
										}
										t592 = core::mem::transmute::<[u32; 16], R<1>>(t597);
									} else {
										t592 = ib4ba6d4e10d9f135(l, lid0, t591, x1, x4, x84, x81);
									}
									x85 = t592;
									let t600: R<1> = R([vcneq_u32(x85[0], t1[0])]);
									let t601: R<1> = R([vcgeq_u32(x85[0], x25[0])]);
									let t602: R<1> = R([vandq_u32(t600[0], t601[0])]);
									let t603: R<1> = R([vandq_u32(t591[0], t602[0])]);
									if any(&t603) {
										x82 = R([vbslq_u32(t603[0], t560[0], x82[0])]);
										let t604: R<1> = R([vaddq_u32(x85[0], t8[0])]);
										let t605: R<1> = R([vmulq_u32(t62[0], t604[0])]);
										let t606: R<1> = R([vaddq_u32(x4[0], t605[0])]);
										let t607 = ix_on(t603, t606);
										let t608 = ld_u32(x1 as *const u8, t607, 1);
										x83 = R([vbslq_u32(t603[0], t608[0], x83[0])]);
									}
									let t609: R<1> = R([vbicq_u32(t591[0], t602[0])]);
									if any(&t609) {
										let t610: R<1> = R([vcneq_u32(x85[0], t1[0])]);
										let t611: R<1> = R([vandq_u32(t609[0], t610[0])]);
										if any(&t611) {
											x82 = R([vbslq_u32(t611[0], t9[0], x82[0])]);
											let t612: R<1> = R([vaddq_u32(x85[0], t8[0])]);
											let t613: R<1> = R([vmulq_u32(t62[0], t612[0])]);
											let t614: R<1> = R([vaddq_u32(x4[0], t613[0])]);
											let t615 = ix_on(t611, t614);
											let t616 = ld_u32(x1 as *const u8, t615, 1);
											x83 = R([vbslq_u32(t611[0], t616[0], x83[0])]);
										}
										let t617: R<1> = R([vbicq_u32(t609[0], t610[0])]);
										{
											let t618: R<1> = R([vcneq_u32(x63[0], t1[0])]);
											let t619: R<1> = R([vandq_u32(x11[0], t618[0])]);
											let t620 = splat(if x79 == 0u32 { u32::MAX } else { 0 });
											let t621: R<1> = R([vandq_u32(t619[0], t620[0])]);
											let t622: R<1> = R([vandq_u32(t617[0], t621[0])]);
											{
												let t623: R<1>;
												let t624 = bits(&t622);
												if t624.count_ones() <= 2 {
													let mut t625 = [0u32; 16];
													let mut t626 = t624;
													while t626 != 0 {
														let j = t626.trailing_zeros() as usize;
														t626 &= t626 - 1;
														let t627 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t625[j] = t627;
													}
													t623 = core::mem::transmute::<[u32; 16], R<1>>(t625);
												} else {
													let t628 = ia74b283322bfa4b0(l, lid0, t622, 255u32, 255u32, 0u32);
													t623 = splat(t628);
												}
												x83 = R([vbslq_u32(t622[0], t623[0], x83[0])]);
											}
											let t629: R<1> = R([vbicq_u32(t617[0], t621[0])]);
											{
												let t630: R<1> = R([vceqq_u32(x63[0], t1[0])]);
												let mut t631 = Z1;
												let t632: R<1> = R([vandq_u32(t629[0], t630[0])]);
												let t633: R<1> = R([vbicq_u32(t629[0], t630[0])]);
												{
													let t634 = splat(254u32);
													t631 = R([vbslq_u32(t632[0], t634[0], t631[0])]);
												}
												{
													t631 = R([vbslq_u32(t633[0], x63[0], t631[0])]);
												}
												let t635: R<1>;
												let t636 = bits(&t629);
												if t636.count_ones() <= 2 {
													let t637 = core::mem::transmute::<R<1>, [u32; 16]>(x71);
													let t638 = core::mem::transmute::<R<1>, [u32; 16]>(t631);
													let mut t639 = [0u32; 16];
													let mut t640 = t636;
													while t640 != 0 {
														let j = t640.trailing_zeros() as usize;
														t640 &= t640 - 1;
														let t641 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t637[j], t638[j], x79);
														t639[j] = t641;
													}
													t635 = core::mem::transmute::<[u32; 16], R<1>>(t639);
												} else {
													t635 = i0ccbb6aa19eaf48c(l, lid0, t629, x71, t631, x79);
												}
												x83 = R([vbslq_u32(t629[0], t635[0], x83[0])]);
											}
										}
									}
								}
								let t642: R<1> = R([vceqq_u32(x82[0], t9[0])]);
								let t643: R<1> = R([vceqq_u32(x82[0], t62[0])]);
								let t644: R<1> = R([vorrq_u32(t642[0], t643[0])]);
								let t645: R<1> = R([vceqq_u32(x82[0], t315[0])]);
								let t646: R<1> = R([vorrq_u32(t644[0], t645[0])]);
								let t647: R<1> = R([vandq_u32(t580[0], t646[0])]);
								{
									let t648 = splat(1u32.wrapping_shl(x79 as u32));
									let t649: R<1> = R([vorrq_u32(x78[0], t648[0])]);
									x78 = R([vbslq_u32(t647[0], t649[0], x78[0])]);
								}
								let t650: R<1> = R([vmulq_u32(t62[0], x84[0])]);
								let t651: R<1> = R([vaddq_u32(x4[0], t650[0])]);
								let t652 = words1(t651);
								stj_u32(t580, x82, |j| (x1 as *mut u8).add(t652[j] as usize * 1));
								let t653: R<1> = R([vaddq_u32(x84[0], t8[0])]);
								let t654: R<1> = R([vmulq_u32(t62[0], t653[0])]);
								let t655: R<1> = R([vaddq_u32(x4[0], t654[0])]);
								let t656 = words1(t655);
								stj_u32(t580, x83, |j| (x1 as *mut u8).add(t656[j] as usize * 1));
								let t657: R<1> = R([x81[0]]);
								let t658: R<1> = R([vaddq_u32(x84[0], t9[0])]);
								let t659: R<1> = R([vmulq_u32(t62[0], t658[0])]);
								let t660: R<1> = R([vaddq_u32(x4[0], t659[0])]);
								let t661 = words1(t660);
								stj_u32(t580, t657, |j| (x1 as *mut u8).add(t661[j] as usize * 1));
								let t662 = shr64(x81, 32u64 as u32);
								let t663: R<1> = R([t662[0]]);
								let t664: R<1> = R([vaddq_u32(x84[0], t560[0])]);
								let t665: R<1> = R([vmulq_u32(t62[0], t664[0])]);
								let t666: R<1> = R([vaddq_u32(x4[0], t665[0])]);
								let t667 = words1(t666);
								stj_u32(t580, t663, |j| (x1 as *mut u8).add(t667[j] as usize * 1));
								let t668: R<1> = R([vandq_u32(t580[0], live[0])]);
								let t669 = x79;
								x79 = x79.wrapping_add(1u32);
							}
							let t670 = splat(7u32);
							let t671: R<1> = R([vaddq_u32(x25[0], t670[0])]);
							let t672: R<1> = R([vmulq_u32(t62[0], t671[0])]);
							let t673: R<1> = R([vaddq_u32(x4[0], t672[0])]);
							let t674 = words1(t673);
							stj_u32(t459, x78, |j| (x1 as *mut u8).add(t674[j] as usize * 1));
							let t675: R<1> = R([vmulq_u32(t62[0], x52[0])]);
							let t676: R<1> = R([vaddq_u32(t66[0], t675[0])]);
							let t677: R<1> = R([vaddq_u32(x25[0], t676[0])]);
							x25 = R([vbslq_u32(t459[0], t677[0], x25[0])]);
							let t678 = ne64(x50, x12);
							let t679: R<1> = R([vandq_u32(t459[0], t678[0])]);
							{
								let t680 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x27 = R([vbslq_u32(t679[0], t680[0], x27[0])]);
							}
						}
					}
				}
				let t681: R<1> = R([vandq_u32(t222[0], live[0])]);
				let t682 = x37;
				x37 = x37.wrapping_add(1u32);
				t222 = R([vandq_u32(t222[0], live[0])]);
			}
			if any(&live) {
				let t683: R<1> = R([vandq_u32(live[0], x23[0])]);
				if any(&t683) {
					let t684: R<1> = R([vmulq_u32(t62[0], x25[0])]);
					let t685: R<1> = R([vaddq_u32(x4[0], t684[0])]);
					let t686 = words1(t685);
					stj_u32(t683, t66, |j| (x1 as *mut u8).add(t686[j] as usize * 1));
					let t687: R<1> = R([x10[0]]);
					let t688: R<1> = R([vaddq_u32(x25[0], t8[0])]);
					let t689: R<1> = R([vmulq_u32(t62[0], t688[0])]);
					let t690: R<1> = R([vaddq_u32(x4[0], t689[0])]);
					let t691 = words1(t690);
					stj_u32(t683, t687, |j| (x1 as *mut u8).add(t691[j] as usize * 1));
					let t692: R<1> = R([vaddq_u32(x25[0], t9[0])]);
					let t693: R<1> = R([vmulq_u32(t62[0], t692[0])]);
					let t694: R<1> = R([vaddq_u32(x4[0], t693[0])]);
					let t695 = words1(t694);
					stj_u32(t683, t7, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
					let t696 = splat(3u32);
					let t697: R<1> = R([vaddq_u32(x25[0], t696[0])]);
					let t698: R<1> = R([vmulq_u32(t62[0], t697[0])]);
					let t699: R<1> = R([vaddq_u32(x4[0], t698[0])]);
					let t700 = splat(255u32);
					let t701 = words1(t699);
					stj_u32(t683, t700, |j| (x1 as *mut u8).add(t701[j] as usize * 1));
					let t702: R<1> = R([vaddq_u32(x25[0], t62[0])]);
					let t703: R<1> = R([vmulq_u32(t62[0], t702[0])]);
					let t704: R<1> = R([vaddq_u32(x4[0], t703[0])]);
					let t705 = words1(t704);
					stj_u32(t683, t1, |j| (x1 as *mut u8).add(t705[j] as usize * 1));
					let t706 = splat(5u32);
					let t707: R<1> = R([vaddq_u32(x25[0], t706[0])]);
					let t708: R<1> = R([vmulq_u32(t62[0], t707[0])]);
					let t709: R<1> = R([vaddq_u32(x4[0], t708[0])]);
					let t710 = words1(t709);
					stj_u32(t683, t1, |j| (x1 as *mut u8).add(t710[j] as usize * 1));
					let t711 = splat(6u32);
					let t712: R<1> = R([vaddq_u32(x25[0], t711[0])]);
					let t713: R<1> = R([vmulq_u32(t62[0], t712[0])]);
					let t714: R<1> = R([vaddq_u32(x4[0], t713[0])]);
					let t715 = words1(t714);
					stj_u32(t683, t1, |j| (x1 as *mut u8).add(t715[j] as usize * 1));
					let t716 = splat(7u32);
					let t717: R<1> = R([vaddq_u32(x25[0], t716[0])]);
					let t718: R<1> = R([vmulq_u32(t62[0], t717[0])]);
					let t719: R<1> = R([vaddq_u32(x4[0], t718[0])]);
					let t720 = words1(t719);
					stj_u32(t683, t7, |j| (x1 as *mut u8).add(t720[j] as usize * 1));
					let t721: R<1> = R([vaddq_u32(x4[0], t92[0])]);
					let t722 = words1(t721);
					stj_u32(t683, x26, |j| (x1 as *mut u8).add(t722[j] as usize * 1));
					res = R([vbslq_u32(t683[0], t7[0], res[0])]);
					live = R([vbicq_u32(live[0], t683[0])]);
				}
				if any(&live) {
					let t723: R<1> = R([vmulq_u32(t62[0], x25[0])]);
					let t724: R<1> = R([vaddq_u32(x4[0], t723[0])]);
					let t725 = splat(6u32);
					let t726 = words1(t724);
					stj_u32(live, t725, |j| (x1 as *mut u8).add(t726[j] as usize * 1));
					let t727: R<1> = R([x10[0]]);
					let t728: R<1> = R([vaddq_u32(x25[0], t8[0])]);
					let t729: R<1> = R([vmulq_u32(t62[0], t728[0])]);
					let t730: R<1> = R([vaddq_u32(x4[0], t729[0])]);
					let t731 = words1(t730);
					stj_u32(live, t727, |j| (x1 as *mut u8).add(t731[j] as usize * 1));
					let t732: R<1> = R([vaddq_u32(x25[0], t9[0])]);
					let t733: R<1> = R([vmulq_u32(t62[0], t732[0])]);
					let t734: R<1> = R([vaddq_u32(x4[0], t733[0])]);
					let t735 = words1(t734);
					stj_u32(live, x24, |j| (x1 as *mut u8).add(t735[j] as usize * 1));
					let t736 = splat(3u32);
					let t737: R<1> = R([vaddq_u32(x25[0], t736[0])]);
					let t738: R<1> = R([vmulq_u32(t62[0], t737[0])]);
					let t739: R<1> = R([vaddq_u32(x4[0], t738[0])]);
					let t740 = splat(255u32);
					let t741 = words1(t739);
					stj_u32(live, t740, |j| (x1 as *mut u8).add(t741[j] as usize * 1));
					let t742: R<1> = R([vaddq_u32(x25[0], t62[0])]);
					let t743: R<1> = R([vmulq_u32(t62[0], t742[0])]);
					let t744: R<1> = R([vaddq_u32(x4[0], t743[0])]);
					let t745 = words1(t744);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t745[j] as usize * 1));
					let t746 = splat(5u32);
					let t747: R<1> = R([vaddq_u32(x25[0], t746[0])]);
					let t748: R<1> = R([vmulq_u32(t62[0], t747[0])]);
					let t749: R<1> = R([vaddq_u32(x4[0], t748[0])]);
					let t750 = words1(t749);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t750[j] as usize * 1));
					let t751: R<1> = R([vaddq_u32(x25[0], t725[0])]);
					let t752: R<1> = R([vmulq_u32(t62[0], t751[0])]);
					let t753: R<1> = R([vaddq_u32(x4[0], t752[0])]);
					let t754 = words1(t753);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t754[j] as usize * 1));
					x86 = R([vbslq_u32(live[0], t7[0], x86[0])]);
					x87 = 0u32;
					let mut t755 = live;
					loop {
						let t756 = splat(x87);
						let t757: R<1> = R([vcltq_u32(t756[0], x24[0])]);
						t755 = R([vandq_u32(t755[0], t757[0])]);
						if !any(&t755) { break; }
						let t758 = splat64(((-1i32) as i64) as u64);
						let t759 = splat64(((-1i32) as i64) as u64);
						let t760 = splat64((x87 as i64) as u64);
						x88 = i3c1f4fb54e7ed30e(l, lid0, t755, x0, x8, x9, t758, t759, t760);
						let t761: R<1> = R([vceqq_u32(x88[0], t1[0])]);
						let t762: R<1> = R([vandq_u32(t755[0], t761[0])]);
						{
							res = R([vbslq_u32(t762[0], t66[0], res[0])]);
							live = R([vbicq_u32(live[0], t762[0])]);
						}
						let t763: R<1> = R([vandq_u32(t755[0], live[0])]);
						if any(&t763) {
							let t764 = cat_w(lo(x88), Z1);
							x90 = i88963862ee3f2f85(l, lid0, t763, x0, x8, t764, &mut x89);
							x91 = t7;
							let t765: R<1> = R([vaddq_u32(x25[0], t66[0])]);
							let t766 = splat(4u32.wrapping_mul(x87));
							x92 = R([vaddq_u32(t765[0], t766[0])]);
							let t767: R<1> = R([vceqq_u32(x90[0], t8[0])]);
							let t768: R<1> = R([vandq_u32(t763[0], t767[0])]);
							if any(&t768) {
								let t769: R<1>;
								let t770 = bits(&t768);
								if t770.count_ones() <= 2 {
									let t771 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t772 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
									let t773 = core::mem::transmute::<R<2>, [u32; 32]>(x89);
									let mut t774 = [0u32; 16];
									let mut t775 = t770;
									while t775 != 0 {
										let j = t775.trailing_zeros() as usize;
										t775 &= t775 - 1;
										let t776 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t771[j], t772[j], ((t773[16 + j] as u64) << 32 | t773[j] as u64) as i64);
										t774[j] = t776;
									}
									t769 = core::mem::transmute::<[u32; 16], R<1>>(t774);
								} else {
									t769 = ib4ba6d4e10d9f135(l, lid0, t768, x1, x4, x25, x89);
								}
								x93 = t769;
								let t777: R<1> = R([vceqq_u32(x93[0], t1[0])]);
								let t778: R<1> = R([vandq_u32(t768[0], t777[0])]);
								{
									res = R([vbslq_u32(t778[0], t725[0], res[0])]);
									live = R([vbicq_u32(live[0], t778[0])]);
								}
								let t779: R<1> = R([vandq_u32(t768[0], live[0])]);
								if any(&t779) {
									x90 = R([vbslq_u32(t779[0], t9[0], x90[0])]);
									let t780: R<1> = R([vaddq_u32(x93[0], t8[0])]);
									let t781: R<1> = R([vmulq_u32(t62[0], t780[0])]);
									let t782: R<1> = R([vaddq_u32(x4[0], t781[0])]);
									let t783 = ix_on(t779, t782);
									let t784 = ld_u32(x1 as *const u8, t783, 1);
									x91 = R([vbslq_u32(t779[0], t784[0], x91[0])]);
								}
							}
							let t785: R<1> = R([vbicq_u32(t763[0], t767[0])]);
							if any(&t785) {
								let t786: R<1> = R([vceqq_u32(x90[0], t725[0])]);
								let t787: R<1> = R([vandq_u32(t785[0], t786[0])]);
								{
									res = R([vbslq_u32(t787[0], t725[0], res[0])]);
									live = R([vbicq_u32(live[0], t787[0])]);
								}
								let t788: R<1> = R([vbicq_u32(t785[0], t786[0])]);
								if any(&t788) {
									let t789: R<1> = R([vceqq_u32(x90[0], t7[0])]);
									let t790: R<1> = R([vandq_u32(t788[0], t789[0])]);
									{
										res = R([vbslq_u32(t790[0], t66[0], res[0])]);
										live = R([vbicq_u32(live[0], t790[0])]);
									}
								}
							}
							let t791: R<1> = R([vandq_u32(t763[0], live[0])]);
							if any(&t791) {
								let t792 = splat(1u32.wrapping_shl(x87 as u32));
								let t793: R<1> = R([vorrq_u32(x86[0], t792[0])]);
								x86 = R([vbslq_u32(t791[0], t793[0], x86[0])]);
								let t794: R<1> = R([vmulq_u32(t62[0], x92[0])]);
								let t795: R<1> = R([vaddq_u32(x4[0], t794[0])]);
								let t796 = words1(t795);
								stj_u32(t791, x90, |j| (x1 as *mut u8).add(t796[j] as usize * 1));
								let t797: R<1> = R([vaddq_u32(x92[0], t8[0])]);
								let t798: R<1> = R([vmulq_u32(t62[0], t797[0])]);
								let t799: R<1> = R([vaddq_u32(x4[0], t798[0])]);
								let t800 = words1(t799);
								stj_u32(t791, x91, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
								let t801: R<1> = R([x89[0]]);
								let t802: R<1> = R([vaddq_u32(x92[0], t9[0])]);
								let t803: R<1> = R([vmulq_u32(t62[0], t802[0])]);
								let t804: R<1> = R([vaddq_u32(x4[0], t803[0])]);
								let t805 = words1(t804);
								stj_u32(t791, t801, |j| (x1 as *mut u8).add(t805[j] as usize * 1));
								let t806 = shr64(x89, 32u64 as u32);
								let t807: R<1> = R([t806[0]]);
								let t808: R<1> = R([vaddq_u32(x92[0], t736[0])]);
								let t809: R<1> = R([vmulq_u32(t62[0], t808[0])]);
								let t810: R<1> = R([vaddq_u32(x4[0], t809[0])]);
								let t811 = words1(t810);
								stj_u32(t791, t807, |j| (x1 as *mut u8).add(t811[j] as usize * 1));
							}
						}
						let t812: R<1> = R([vandq_u32(t755[0], live[0])]);
						let t813 = x87;
						x87 = x87.wrapping_add(1u32);
						t755 = R([vandq_u32(t755[0], live[0])]);
					}
					if any(&live) {
						let t814 = splat(7u32);
						let t815: R<1> = R([vaddq_u32(x25[0], t814[0])]);
						let t816: R<1> = R([vmulq_u32(t62[0], t815[0])]);
						let t817: R<1> = R([vaddq_u32(x4[0], t816[0])]);
						let t818 = words1(t817);
						stj_u32(live, x86, |j| (x1 as *mut u8).add(t818[j] as usize * 1));
						let t819: R<1> = R([vaddq_u32(x4[0], t92[0])]);
						let t820 = words1(t819);
						stj_u32(live, x26, |j| (x1 as *mut u8).add(t820[j] as usize * 1));
						res = R([vbslq_u32(live[0], t7[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `replaced_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f0896de35db1c5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x9 = [[0u8; 200]; 16];
	let mut x13 = [[0u8; 200]; 16];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x8, mut x10, mut x14, mut x15, mut x16, mut x19] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = i1c16358baa90b734(l, lid0, live, t0, t1);
	let t3 = splat(0i32 as u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 16];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32));
				t9[j] = t11 as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			let t12 = splat64(x2 as usize as u64);
			t7 = i1c16358baa90b734(l, lid0, live, t12, t1);
		}
		let t13: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t3[0]))]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let mut t15: bool = x1 == 4294967295u32;
			if !t15 {
				t15 = x5 == 0u32;
			}
			if t15 {
				let t16 = Z1;
				res = R([vbslq_u32(t14[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t14[0])]);
			}
			let t17: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t17) {
				x8 = Z1;
				let t18 = splat64(arg0 as usize as u64);
				let t19 = splat(x1);
				let t20 = splat64(x2 as usize as u64);
				let t21 = splat(x5);
				let t22 = i3adde24757dddff6(l, lid0, t17, t18, t19, t20, t1, t21);
				let t23 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
				for j in 0..16 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
				x10 = i174924a40c335ae5(l, lid0, t17, x9.as_mut_ptr() as *const u8, 0u32);
				let mut t24 = t17;
				loop {
					let t25 = splat(4294967295u32);
					let t26: R<1> = R([vcneq_u32(x10[0], t25[0])]);
					t24 = R([vandq_u32(t24[0], t26[0])]);
					if !any(&t24) { break; }
					let t27 = ic4ac6bc62a4b94f4(l, lid0, t24, arg0, x1, x10, x2, t1, x5);
					let t28: R<1> = R([vandq_u32(t24[0], t27[0])]);
					if any(&t28) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x11 = 0u32;
							loop {
								if !(x11 < x4) { break; }
								let t29: R<1> = R([vaddq_u32(x7[0], x8[0])]);
								let t30 = splat64(arg0 as usize as u64);
								let t31 = splat(x1);
								let t32 = splat(x11);
								let t33 = i0f2cd3b1e331355e(l, lid0, t28, t30, t31, x10, t32);
								let t34 = bits(&t28);
								if t34.count_ones() <= 2 {
									let t35 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
									let t36 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
									let mut t37 = t34;
									while t37 != 0 {
										let j = t37.trailing_zeros() as usize;
										t37 &= t37 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t35[j], x11, ((t36[16 + j] as u64) << 32 | t36[j] as u64) as i64);
									}
								} else {
									let t38 = splat64(x6 as usize as u64);
									let t39 = splat(x11);
									ieada0311f9031904(l, lid0, t28, t38, t29, t39, t33);
								}
								let t40 = x11;
								x11 = x11.wrapping_add(1u32);
							}
							let t41: R<1> = R([vaddq_u32(x7[0], x8[0])]);
							let t42 = splat64(x6 as usize as u64);
							let t43 = splat((-1i32) as u32);
							i08f29643d6b14a44(l, lid0, t28, t42, t41, t43);
						}
						let t44 = x8;
						x8 = R([vsubq_u32(x8[0], t28[0])]);
					}
					let t45: R<1> = R([vandq_u32(t24[0], live[0])]);
					x10 = i174924a40c335ae5(l, lid0, t45, x9.as_mut_ptr() as *const u8, 0u32);
				}
				res = R([vbslq_u32(t17[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
		}
		if any(&live) {
			if ((x1) == (4294967295u32)) {
				if ((x6) != (((0u64) as u64 as usize as *const u8))) {
					x12 = 0u32;
					loop {
						if !(x12 < x4) { break; }
						let t46: R<2>;
						let t47 = bits(&live);
						if t47.count_ones() <= 2 {
							let mut t48 = [0u32; 32];
							let mut t49 = t47;
							while t49 != 0 {
								let j = t49.trailing_zeros() as usize;
								t49 &= t49 - 1;
								let t50 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x12);
								let t51: u64 = t50 as u64;
								t48[j] = t51 as u32;
								t48[16 + j] = (t51 >> 32) as u32;
							}
							t46 = core::mem::transmute::<[u32; 32], R<2>>(t48);
						} else {
							let t52 = splat64(x2 as usize as u64);
							let t53 = splat(x12);
							t46 = ida10d64194e4ab8c(l, lid0, live, t52, t1, t53);
						}
						let t54 = bits(&live);
						if t54.count_ones() <= 2 {
							let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let t56 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
							let mut t57 = t54;
							while t57 != 0 {
								let j = t57.trailing_zeros() as usize;
								t57 &= t57 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t55[j], x12, ((t56[16 + j] as u64) << 32 | t56[j] as u64) as i64);
							}
						} else {
							let t58 = splat64(x6 as usize as u64);
							let t59 = splat(x12);
							ieada0311f9031904(l, lid0, live, t58, x7, t59, t46);
						}
						let t60 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t61 = splat64(x6 as usize as u64);
					let t62 = splat(1i32 as u32);
					i08f29643d6b14a44(l, lid0, live, t61, x7, t62);
				}
				let t63 = splat(1u32);
				res = R([vbslq_u32(live[0], t63[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t64 = splat64(arg0 as usize as u64);
				let t65 = splat(x1);
				let t66 = splat64(x2 as usize as u64);
				let t67 = splat(x5);
				let t68 = i3adde24757dddff6(l, lid0, live, t64, t65, t66, t1, t67);
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t69[j] != 0 { core::ptr::copy(((t68.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
				x14 = i174924a40c335ae5(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t70 = live;
				loop {
					let t71 = splat(4294967295u32);
					let t72: R<1> = R([vcneq_u32(x14[0], t71[0])]);
					t70 = R([vandq_u32(t70[0], t72[0])]);
					if !any(&t70) { break; }
					let t73 = ic4ac6bc62a4b94f4(l, lid0, t70, arg0, x1, x14, x2, t1, x4);
					let t74: R<1> = R([vandq_u32(t70[0], t73[0])]);
					{
						let t75 = Z1;
						res = R([vbslq_u32(t74[0], t75[0], res[0])]);
						live = R([vbicq_u32(live[0], t74[0])]);
					}
					let t76: R<1> = R([vandq_u32(t70[0], live[0])]);
					x14 = i174924a40c335ae5(l, lid0, t76, x13.as_mut_ptr() as *const u8, 0u32);
					t70 = R([vandq_u32(t70[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t77 = splat64(arg0 as usize as u64);
						let t78 = splat(x1);
						let t79 = splat64(x2 as usize as u64);
						let t80 = splat(x5);
						let t81 = i3adde24757dddff6(l, lid0, live, t77, t78, t79, t1, t80);
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(live);
						for j in 0..16 { if t82[j] != 0 { core::ptr::copy(((t81.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
						x16 = i174924a40c335ae5(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t83 = live;
						loop {
							let t84 = splat(4294967295u32);
							let t85: R<1> = R([vcneq_u32(x16[0], t84[0])]);
							t83 = R([vandq_u32(t83[0], t85[0])]);
							if !any(&t83) { break; }
							let t86 = ic4ac6bc62a4b94f4(l, lid0, t83, arg0, x1, x16, x2, t1, x5);
							let t87: R<1> = R([vandq_u32(t83[0], t86[0])]);
							if any(&t87) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x17 = 0u32;
									loop {
										if !(x17 < x4) { break; }
										let t88: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t89 = splat64(arg0 as usize as u64);
										let t90 = splat(x1);
										let t91 = splat(x17);
										let t92 = i0f2cd3b1e331355e(l, lid0, t87, t89, t90, x16, t91);
										let t93 = bits(&t87);
										if t93.count_ones() <= 2 {
											let t94 = core::mem::transmute::<R<1>, [u32; 16]>(t88);
											let t95 = core::mem::transmute::<R<2>, [u32; 32]>(t92);
											let mut t96 = t93;
											while t96 != 0 {
												let j = t96.trailing_zeros() as usize;
												t96 &= t96 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t94[j], x17, ((t95[16 + j] as u64) << 32 | t95[j] as u64) as i64);
											}
										} else {
											let t97 = splat64(x6 as usize as u64);
											let t98 = splat(x17);
											ieada0311f9031904(l, lid0, t87, t97, t88, t98, t92);
										}
										let t99 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t100: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t101 = splat64(x6 as usize as u64);
									let t102 = splat((-1i32) as u32);
									i08f29643d6b14a44(l, lid0, t87, t101, t100, t102);
								}
								let t103 = x15;
								x15 = R([vsubq_u32(x15[0], t87[0])]);
							}
							let t104: R<1> = R([vandq_u32(t83[0], live[0])]);
							x16 = i174924a40c335ae5(l, lid0, t104, x13.as_mut_ptr() as *const u8, 0u32);
						}
					} else {
						x18 = 0u32;
						let t105: R<1>;
						let t106 = bits(&live);
						if t106.count_ones() <= 2 {
							let mut t107 = [0u32; 16];
							let mut t108 = t106;
							while t108 != 0 {
								let j = t108.trailing_zeros() as usize;
								t108 &= t108 - 1;
								let t109 = id782936bceaff4f0(l, lid0, splat(u32::MAX), arg0, x1);
								t107[j] = t109;
							}
							t105 = core::mem::transmute::<[u32; 16], R<1>>(t107);
						} else {
							let t110 = id782936bceaff4f0(l, lid0, live, arg0, x1);
							t105 = splat(t110);
						}
						x19 = t105;
						loop {
							let t111 = splat(x18);
							let t112: R<1> = R([vcltq_u32(t111[0], x19[0])]);
							let t113: R<1> = R([vandq_u32(t112[0], live[0])]);
							if !any(&t113) { break; }
							let t114 = id034057cd4cdd7ce(l, lid0, live, arg0, x1, x18);
							let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
							if any(&t115) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t116: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t117 = ifce2dc6aa5d26bab(l, lid0, t115, arg0, x1, x18, x20);
										let t118 = bits(&t115);
										if t118.count_ones() <= 2 {
											let t119 = core::mem::transmute::<R<1>, [u32; 16]>(t116);
											let t120 = core::mem::transmute::<R<2>, [u32; 32]>(t117);
											let mut t121 = t118;
											while t121 != 0 {
												let j = t121.trailing_zeros() as usize;
												t121 &= t121 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t119[j], x20, ((t120[16 + j] as u64) << 32 | t120[j] as u64) as i64);
											}
										} else {
											let t122 = splat64(x6 as usize as u64);
											let t123 = splat(x20);
											ieada0311f9031904(l, lid0, t115, t122, t116, t123, t117);
										}
										let t124 = x20;
										x20 = x20.wrapping_add(1u32);
									}
									let t125: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t126 = splat64(x6 as usize as u64);
									let t127 = splat((-1i32) as u32);
									i08f29643d6b14a44(l, lid0, t115, t126, t125, t127);
								}
								let t128 = x15;
								x15 = R([vsubq_u32(x15[0], t115[0])]);
							}
							let t129 = x18;
							x18 = x18.wrapping_add(1u32);
						}
					}
					if ((x6) != (((0u64) as u64 as usize as *const u8))) {
						x21 = 0u32;
						loop {
							if !(x21 < x4) { break; }
							let t130: R<1> = R([vaddq_u32(x7[0], x15[0])]);
							let t131: R<2>;
							let t132 = bits(&live);
							if t132.count_ones() <= 2 {
								let mut t133 = [0u32; 32];
								let mut t134 = t132;
								while t134 != 0 {
									let j = t134.trailing_zeros() as usize;
									t134 &= t134 - 1;
									let t135 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x21);
									let t136: u64 = t135 as u64;
									t133[j] = t136 as u32;
									t133[16 + j] = (t136 >> 32) as u32;
								}
								t131 = core::mem::transmute::<[u32; 32], R<2>>(t133);
							} else {
								let t137 = splat64(x2 as usize as u64);
								let t138 = splat(x21);
								t131 = ida10d64194e4ab8c(l, lid0, live, t137, t1, t138);
							}
							let t139 = bits(&live);
							if t139.count_ones() <= 2 {
								let t140 = core::mem::transmute::<R<1>, [u32; 16]>(t130);
								let t141 = core::mem::transmute::<R<2>, [u32; 32]>(t131);
								let mut t142 = t139;
								while t142 != 0 {
									let j = t142.trailing_zeros() as usize;
									t142 &= t142 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t140[j], x21, ((t141[16 + j] as u64) << 32 | t141[j] as u64) as i64);
								}
							} else {
								let t143 = splat64(x6 as usize as u64);
								let t144 = splat(x21);
								ieada0311f9031904(l, lid0, live, t143, t130, t144, t131);
							}
							let t145 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						let t146: R<1> = R([vaddq_u32(x7[0], x15[0])]);
						let t147 = splat64(x6 as usize as u64);
						let t148 = splat(1i32 as u32);
						i08f29643d6b14a44(l, lid0, live, t147, t146, t148);
					}
					let t149 = splat(1u32);
					let t150: R<1> = R([vaddq_u32(x15[0], t149[0])]);
					res = R([vbslq_u32(live[0], t150[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `i128_lt`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f172e069326144(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> bool {
    let a0: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a1: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a2: u64 = (x0 as *const u64).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 < a1;
	if !t0 {
		let mut t1: bool = a0 == a1;
		if t1 {
			t1 = a2 < a3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `enc_row`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5214bf92d9ec2f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(184usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(80usize).wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(a2.wrapping_add(x1).wrapping_mul(a3).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned().checked_rem(a3).unwrap_or(0);
	return res;
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524dbc1ccc23b93c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z1; 16];
	let [mut x4, mut x21, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = R([x4[0]]);
	let t0 = shr64(x4, 32u64 as u32);
	x6 = R([t0[0]]);
	x7 = x6;
	let t1 = splat(18446744072069020081u64 as u32);
	x8 = R([vmulq_u32(x7[0], t1[0])]);
	x9 = R([veorq_u32(x5[0], x8[0])]);
	x10 = R([vshlq_u32(x9[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x11 = R([veorq_u32(x9[0], x10[0])]);
	let t2 = splat(18446744071661406827u64 as u32);
	x12 = R([vmulq_u32(x11[0], t2[0])]);
	x13 = R([vshlq_u32(x12[0], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))]);
	x14 = R([veorq_u32(x12[0], x13[0])]);
	let t3 = splat(18446744072681074229u64 as u32);
	x15 = R([vmulq_u32(x14[0], t3[0])]);
	x16 = R([vshlq_u32(x15[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x17 = R([veorq_u32(x15[0], x16[0])]);
	let t4 = splat(668265263u32);
	x18 = R([vmulq_u32(x17[0], t4[0])]);
	x19 = R([vshlq_u32(x18[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	x20 = R([veorq_u32(x18[0], x19[0])]);
	x21 = cat_w(lo(x17), Z1);
	x22 = cat_w(lo(x20), Z1);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `ord_a1`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5251d5b53e91f8ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iedb8ce0982f937db(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i526ae23348b3e03e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
	res = x6_44;
	return res;
}

/// `cache_sizes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5275357370d64efa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res = Z1;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i684614cb21dd3235(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `wv_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52fcb1c89286f0bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x6 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	x7 = iefafc038501827ae(l, lid0, live, x0, x6, x4);
	let t1 = ic848a1b9e59e9e96(l, lid0, live, x0, x7);
	let t2 = i094ffa6fb960e195(l, lid0, live, t1);
	if !(t2) {
		res = splat(4294967295u32);
		return res;
	}
	let t3 = ic848a1b9e59e9e96(l, lid0, live, x0, x7);
	if ((t3) == (8u32)) {
		res = splat(4294967294u32);
		return res;
	}
	let t4 = splat(4294967295u32);
	x9 = t4;
	let t5 = i40d7fc972253f69e(l, lid0, live, x0, x6);
	if ((t5) == (0u32)) {
		let t6 = ib46858e26e0899ab(l, lid0, live, x0, x6);
		x8 = splat((x0.wrapping_add((t6.wrapping_add(44u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t7 = i45f0b33370fd0a0b(l, lid0, live, x0, x7);
		x9 = ia84cdeba6a5c086c(l, lid0, live, x1, t7);
		let t8: R<1> = R([vceqq_u32(x9[0], t4[0])]);
		let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
		let mut t10: R<1> = t8;
		if any(&t9) {
			let t11: R<1>;
			let t12 = bits(&t9);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t14 = [0u32; 16];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t13[j], 4u32);
					t14[j] = t16;
				}
				t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
			} else {
				let t17 = splat64(x1 as usize as u64);
				t11 = i5fc9e3d704c246fd(l, lid0, t9, t17, x9, 4u32);
			}
			let t18: R<1> = R([vceqq_u32(t11[0], t4[0])]);
			t10 = R([vbslq_u32(t9[0], t18[0], t10[0])]);
		}
		let t19: R<1> = R([vandq_u32(live[0], t10[0])]);
		{
			let t20 = splat(4294967293u32);
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t21: R<1>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t23[j], 4u32);
					t24[j] = t26;
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				let t27 = splat64(x1 as usize as u64);
				t21 = i5fc9e3d704c246fd(l, lid0, live, t27, x9, 4u32);
			}
			x8 = t21;
		}
	}
	if any(&live) {
		let t28: R<1> = R([vceqq_u32(x8[0], t4[0])]);
		let t29: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
		let t30 = splat(x5);
		let t31: R<1> = R([vcneq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vorrq_u32(t28[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		{
			res = R([vbslq_u32(t33[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], t33[0])]);
		}
		if any(&live) {
			let t34: R<1> = R([vcneq_u32(x9[0], t4[0])]);
			let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
			let mut t36: R<1> = t34;
			if any(&t35) {
				let t37: R<1>;
				let t38 = bits(&t35);
				if t38.count_ones() <= 2 {
					let mut t39 = [0u32; 16];
					let mut t40 = t38;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, x7);
						t39[j] = if t41 { u32::MAX } else { 0 };
					}
					t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
				} else {
					let t42 = if0ed75b927b07bcc(l, lid0, t35, x0, x7);
					t37 = splat(if t42 { u32::MAX } else { 0 });
				}
				t36 = R([vbslq_u32(t35[0], t37[0], t36[0])]);
			}
			let t43: R<1> = R([vandq_u32(live[0], t36[0])]);
			if any(&t43) {
				let t44: R<1>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t47 = [0u32; 16];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t46[j], 7u32);
						t47[j] = t49;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
				} else {
					let t50 = splat64(x1 as usize as u64);
					t44 = i5fc9e3d704c246fd(l, lid0, t43, t50, x9, 7u32);
				}
				x10 = t44;
				let t51: R<1> = R([vceqq_u32(x10[0], t4[0])]);
				let mut t52 = Z1;
				let t53: R<1> = R([vandq_u32(t43[0], t51[0])]);
				let t54: R<1> = R([vbicq_u32(t43[0], t51[0])]);
				{
					t52 = R([vbslq_u32(t53[0], t4[0], t52[0])]);
				}
				if any(&t54) {
					let t55: R<1>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let mut t58 = [0u32; 16];
						let mut t59 = t56;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t57[j], 4u32);
							t58[j] = t60;
						}
						t55 = core::mem::transmute::<[u32; 16], R<1>>(t58);
					} else {
						let t61 = splat64(x1 as usize as u64);
						t55 = i5fc9e3d704c246fd(l, lid0, t54, t61, x10, 4u32);
					}
					t52 = R([vbslq_u32(t54[0], t55[0], t52[0])]);
				}
				x11 = t52;
				let t62: R<1> = R([vceqq_u32(x11[0], t4[0])]);
				let t63: R<1> = R([vshlq_u32(x11[0], vdupq_n_s32(-3))]);
				let t64 = splat(x5);
				let t65: R<1> = R([vcneq_u32(t63[0], t64[0])]);
				let t66: R<1> = R([vorrq_u32(t62[0], t65[0])]);
				let t67: R<1> = R([vandq_u32(t43[0], t66[0])]);
				{
					let t68 = splat(4294967292u32);
					res = R([vbslq_u32(t67[0], t68[0], res[0])]);
					live = R([vbicq_u32(live[0], t67[0])]);
				}
			}
			if any(&live) {
				let t69: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
				res = R([vbslq_u32(live[0], t69[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i530c0a62a65041a1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>) {
	let mut x9: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x7 = if5adf496533b22be(l, lid0, live, x0);
	let t0 = Z1;
	x8 = i5eb6b67aede8ef98(l, lid0, live, x2, x3, t0);
	x9 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x9);
		let t3: R<1> = R([vcltq_u32(t2[0], x7[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4: R<1>;
		if ((x9) == (3u32)) {
			t4 = t0;
		} else {
			let t5: R<1>;
			let t6 = bits(&t1);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t9 = [0u32; 16];
				let mut t10 = t6;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], x9);
					t9[j] = t11;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t9);
			} else {
				let t12 = splat(x9);
				t5 = i5eb6b67aede8ef98(l, lid0, t1, x0, x1, t12);
			}
			let t13: R<1> = R([t5[0]]);
			let t14 = x0 + cat_w(t13, Z1);
			t4 = lda_u32(t14, t1);
		}
		let t15 = splat(4u32.wrapping_mul(x9));
		let t16: R<1> = R([vaddq_u32(x8[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x2 + cat_w(t17, Z1);
		sta_u32(t18, t1, t4);
		let t19: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t20 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t21 = splat(2u32);
	let t22 = i5eb6b67aede8ef98(l, lid0, live, x0, x1, t21);
	let t23: R<1> = R([t22[0]]);
	let t24 = x0 + cat_w(t23, Z1);
	let t25 = lda_u32(t24, live);
	let t26: R<1> = R([vmulq_u32(t25[0], x4[0])]);
	let t27 = splat(8u32);
	let t28: R<1> = R([vaddq_u32(x8[0], t27[0])]);
	let t29: R<1> = R([t28[0]]);
	let t30 = x2 + cat_w(t29, Z1);
	sta_u32(t30, live, t26);
	let t31 = splat(4294967295u32);
	let t32: R<1> = R([vcneq_u32(x5[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		let t34 = splat(4u32);
		let t35: R<1> = R([vaddq_u32(t34[0], x5[0])]);
		let t36: R<1> = R([vmulq_u32(t34[0], t35[0])]);
		let t37: R<1> = R([vaddq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([t37[0]]);
		let t39 = x2 + cat_w(t38, Z1);
		sta_u32(t39, t33, x6);
	}
}

/// `consolidate_ranges_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i532640195bdb3c78(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53284a6378676c6b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 16] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z1;
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z1;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 16];
	let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x1_0);
	let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x1_8);
	for j in 0..16 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[16 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..16 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53585cee7c91da08(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = iec8b658c75863f83(l, lid0, live, t5, t4, t6);
	let t7 = i89467fc391a1afe0(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8: R<1> = R([vceqq_u32(t7[0], x9[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = i6b371e870e33c626(l, lid0, t9, t17, x13);
		}
		let t18: R<1>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = i6b371e870e33c626(l, lid0, t9, t24, x8);
		}
		let t25: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		t10 = R([vbslq_u32(t9[0], t25[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<1>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = i6b371e870e33c626(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35: R<1> = R([vcltq_u32(t34[0], t27[0])]);
		let t36: R<1> = R([vandq_u32(t35[0], x14[0])]);
		t26 = R([vandq_u32(t26[0], t36[0])]);
		if !any(&t26) { break; }
		let t37 = i5a7e119ffee1786d(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i5a7e119ffee1786d(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = R([vbslq_u32(t26[0], t39[0], x14[0])]);
		let t40: R<1> = R([vandq_u32(t26[0], live[0])]);
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `wv_flips`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i543ed304e06db929(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: i32) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = i9b718872bf565273(l, lid0, live, t2, x1);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 120);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t10 = i5fc9e3d704c246fd(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 120);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(t18);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t24 = [0u32; 16];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = ifd67e1f15500f152(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		let mut t31: R<1> = t29;
		if any(&t30) {
			let t32 = ifd67e1f15500f152(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33: R<1> = R([vceqq_u32(t32[0], x3[0])]);
			t31 = R([vbslq_u32(t30[0], t33[0], t31[0])]);
		}
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_enckeys`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i544f36563616e609(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z1; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z2; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x3 = R([vandq_u32(t8[0], vdupq_n_u32(1u32))]);
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 192);
	let mut t11x = [0u32; 16];
	let mut t11y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(16 * r), t10[r]); }
	for j in 0..16 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	x4 = R([vshlq_u32(t12[0], vdupq_n_s32(-1))]);
	let t13 = i2a78c601d071267b(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = R([vmulq_u32(x2[0], t14[0])]);
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	x7 = i64966da535ac2d9c(l, lid0, live, t17, t18);
	let t19: R<1> = R([vcgeq_u32(x6[0], x7[0])]);
	let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
	{
		live = R([vbicq_u32(live[0], t20[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		x8 = ic4e88a4ea6684409(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
		let t26 = ic4e88a4ea6684409(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = i183e8f1f6f98dd0f(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29: R<1> = R([vcgtq_u32(x6[0], t21[0])]);
		let mut t30 = Z2;
		let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
		let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
		if any(&t31) {
			let t33: R<1> = R([vsubq_u32(x6[0], t24[0])]);
			let t34 = ic4e88a4ea6684409(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t34[r], t30[r])));
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t35[r], t30[r])));
		}
		x12 = t30;
		let t36 = i657546445d0f8f16(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i80c55c8148687ae7(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39: R<1> = R([vcltq_u32(x16[0], x7[0])]);
			t38 = R([vandq_u32(t38[0], t39[0])]);
			if !any(&t38) { break; }
			x17 = ic4e88a4ea6684409(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z2;
			let t42: R<1> = R([vandq_u32(t38[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(t38[0], t40[0])]);
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t42[0], x17[r], t41[r])));
			}
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t43[0], x10[r], t41[r])));
			}
			x10 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t41[r], x10[r])));
			let t44 = lt64s(x11, x17);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t38[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t38[0], t44[0])]);
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], x17[r], t45[r])));
			}
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], x11[r], t45[r])));
			}
			x11 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t45[r], x11[r])));
			let t48: R<1> = R([vceqq_u32(x16[0], t21[0])]);
			let t49 = ne64(x17, x12);
			let t50: R<1> = R([vorrq_u32(t48[0], t49[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(t38[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(t38[0], t50[0])]);
			{
				t51 = R([vbslq_u32(t52[0], t24[0], t51[0])]);
			}
			{
				t51 = R([vbslq_u32(t53[0], t21[0], t51[0])]);
			}
			let t54: R<1> = R([vaddq_u32(x15[0], t51[0])]);
			x15 = R([vbslq_u32(t38[0], t54[0], x15[0])]);
			x12 = x17;
			let t55 = i5e7c29f44399daed(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 16];
			let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x13_0);
			let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x13_8);
			for j in 0..16 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[16 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[16 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = i758dadcbe5322c05(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t61[r], x13_0[r])));
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t63[r], x13_8[r])));
			let mut t64 = [[0u8; 16]; 16];
			let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x14_0);
			let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x14_8);
			for j in 0..16 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[16 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[16 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i9fcda57586b7a1b7(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t69[r], x14_0[r])));
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t71[r], x14_8[r])));
			let t72: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t73: R<1> = R([vaddq_u32(x16[0], t24[0])]);
			let t74 = x16;
			x16 = t73;
		}
		x19 = ibb7674d75d83d8a0(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t75, 192);
		let t77: R<1> = R([x19[0]]);
		let t78 = t76 + cat_w(t77, Z1);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t79, 192);
		let t81 = splat(8u32);
		let t82: R<1> = R([vaddq_u32(x19[0], t81[0])]);
		let t83: R<1> = R([t82[0]]);
		let t84 = t80 + cat_w(t83, Z1);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t85, 192);
		let t87 = splat(16u32);
		let t88: R<1> = R([vaddq_u32(x19[0], t87[0])]);
		let t89: R<1> = R([t88[0]]);
		let t90 = t86 + cat_w(t89, Z1);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t91, 192);
		let t93 = splat(24u32);
		let t94: R<1> = R([vaddq_u32(x19[0], t93[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96 = t92 + cat_w(t95, Z1);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t97, 192);
		let t99 = splat(32u32);
		let t100: R<1> = R([vaddq_u32(x19[0], t99[0])]);
		let t101: R<1> = R([t100[0]]);
		let t102 = t98 + cat_w(t101, Z1);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t103, 192);
		let t105 = splat(40u32);
		let t106: R<1> = R([vaddq_u32(x19[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t104 + cat_w(t107, Z1);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t109, 192);
		let t111 = splat(56u32);
		let t112: R<1> = R([vaddq_u32(x19[0], t111[0])]);
		let t113: R<1> = R([t112[0]]);
		let t114 = t110 + cat_w(t113, Z1);
		sta_u32(t114, live, x15);
	}
}

/// `wv_xval`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5477cc3cb43eecfd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3: R<1> = R([x1[0]]);
	let t4 = t2 + cat_w(t3, Z1);
	let t5 = lda_u32(t4, live);
	let t6 = splat(2u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let mut t8 = Z2;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	if any(&t9) {
		let t11 = ix_on(t9, t0);
		let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
		let t13 = splat(4u32);
		let t14: R<1> = R([vaddq_u32(x1[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t12 + cat_w(t15, Z1);
		let t17 = lda_u32(t16, t9);
		let t18 = i8de374545849a17f(l, lid0, t9, x0b, x0i, t17);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t18[r], t8[r])));
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
		let t21: R<2>;
		let t22 = bits(&t10);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t25 = [0u32; 32];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[16 + j] = (t28 >> 32) as u32;
			}
			t21 = core::mem::transmute::<[u32; 32], R<2>>(t25);
		} else {
			t21 = i6b87902b078cd66c(l, lid0, t10, t20, x1);
		}
		t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t21[r], t8[r])));
	}
	res = t8;
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54cd4115f7e83a6a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ie70256970ca01312(l, lid0, live, x0, x1, x2);
	let t0 = ib237630f2c2650c3(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `src_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54ce8d1602b191d5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `row_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54fe8f3013de9a2d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	x5 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = i034dcc8d62770ea2(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i6573ee1fbea3ba0b(l, lid0, t0, x0b, x0i, x3, t5);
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


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower_fn`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1308bc634c93d00(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: &mut R<1>, x8: &mut R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x26: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x32, mut x33, mut x34] = [Z1; 21];
	let [mut x9, mut x10, mut x11, mut x31] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x9 = ic7a29c5649eb8755(l, lid0, live, x0, x6);
	x10 = i23e7bf80acfcc569(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(5u32);
	x11 = ida951a5a039503cf(l, lid0, live, t0, t1, x6, t2);
	x12 = i2435627b751929a8(l, lid0, live, x0, x4, x5, x9, x10);
	let t3 = splat(4294967295u32);
	x15 = t3;
	let t4 = i4ab4b43ceac89595(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x12, &mut x13, &mut x14);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = splat64(x1 as usize as u64);
		let t9 = ie75f4026f261450c(l, lid0, t6, t8, x11, x12, x13, x14, &mut x15);
		t5 = R([vbslq_u32(t6[0], t9[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x16 = t5;
	let t10: R<1> = R([vceqq_u32(x16[0], t3[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	if any(&t11) {
		let t12 = Z1;
		let t13: R<1> = R([vceqq_u32(x12[0], t12[0])]);
		let mut t14 = Z1;
		let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
		let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
		{
			t14 = R([vbslq_u32(t15[0], t12[0], t14[0])]);
		}
		{
			let t17 = splat(1u32);
			let t18: R<1> = R([vsubq_u32(x12[0], t17[0])]);
			t14 = R([vbslq_u32(t16[0], t18[0], t14[0])]);
		}
		let t19: R<1>;
		let t20 = bits(&t11);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
			let mut t23 = [0u32; 16];
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i2a83bac6d980d9bb(l, lid0, splat(u32::MAX), x1, ((t21[16 + j] as u64) << 32 | t21[j] as u64) as i64, t22[j]);
				t23[j] = t25;
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			let t26 = splat64(x1 as usize as u64);
			t19 = ie1aa1416320a313f(l, lid0, t11, t26, x11, t14);
		}
		let t27: R<1> = R([vceqq_u32(t19[0], t3[0])]);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t11[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t11[0], t27[0])]);
		{
			let t31 = splat(10u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			let t32 = splat(11u32);
			t28 = R([vbslq_u32(t30[0], t32[0], t28[0])]);
		}
		res = R([vbslq_u32(t11[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t33 = splat(1u32);
		x17 = R([vsubq_u32(x12[0], t33[0])]);
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
			let mut t37 = [0u32; 16];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i2ff0bb08fdfb6826(l, lid0, splat(u32::MAX), x1, t36[j]);
				t37[j] = if t39 { u32::MAX } else { 0 };
			}
			t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
		} else {
			let t40 = splat64(x1 as usize as u64);
			t34 = if8216ae3a36ffdfc(l, lid0, live, t40, x15);
		}
		x18 = t34;
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
			let mut t44 = [0u32; 16];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i4c5607e976bd8cb0(l, lid0, splat(u32::MAX), x1, t43[j]);
				t44[j] = t46;
			}
			t41 = core::mem::transmute::<[u32; 16], R<1>>(t44);
		} else {
			t41 = i8325e7d25dbae902(l, lid0, live, x1, x15);
		}
		x19 = t41;
		x20 = x17;
		x21 = splat(528u32);
		x22 = x17;
		let t47 = Z1;
		let t48: R<1> = R([vcneq_u32(x16[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
		{
			let t50: R<1> = R([vaddq_u32(t33[0], x16[0])]);
			let t51: R<1>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let t54 = core::mem::transmute::<R<1>, [u32; 16]>(t50);
				let mut t55 = [0u32; 16];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i0497aa5f31fe3e14(l, lid0, splat(u32::MAX), x1, t53[j], t54[j]);
					t55[j] = t57;
				}
				t51 = core::mem::transmute::<[u32; 16], R<1>>(t55);
			} else {
				let t58 = splat64(x1 as usize as u64);
				t51 = ifd3afb788f5e3f41(l, lid0, t49, t58, x15, t50);
			}
			x23 = t51;
			let t59: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
			let t60 = splat(255u32);
			let t61: R<1> = R([vandq_u32(t59[0], t60[0])]);
			x19 = R([vbslq_u32(t49[0], t61[0], x19[0])]);
			let t62: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t63 = splat(15u32);
			let t64: R<1> = R([vandq_u32(t62[0], t63[0])]);
			x20 = R([vbslq_u32(t49[0], t64[0], x20[0])]);
			let t65: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((20u32 & 31) as i32)))]);
			x21 = R([vbslq_u32(t49[0], t65[0], x21[0])]);
			let t66: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))]);
			let t67: R<1> = R([vandq_u32(t66[0], t63[0])]);
			let t68: R<1>;
			let t69 = bits(&t49);
			if t69.count_ones() <= 2 {
				let t70 = core::mem::transmute::<R<1>, [u32; 16]>(t67);
				let t71 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
				let mut t72 = [0u32; 16];
				let mut t73 = t69;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), t70[j], t71[j] != 0);
					t72[j] = t74;
				}
				t68 = core::mem::transmute::<[u32; 16], R<1>>(t72);
			} else {
				t68 = i64bf722434a89e9e(l, lid0, t49, t67, x18);
			}
			x22 = R([vbslq_u32(t49[0], t68[0], x22[0])]);
		}
		let t75 = splat(4u32);
		let t76: R<1> = R([vmulq_u32(t75[0], x3[0])]);
		let t77: R<1> = R([vaddq_u32(x2[0], t76[0])]);
		let t78 = splat(9u32);
		let t79 = words1(t77);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80: R<1> = R([x11[0]]);
		let t81: R<1> = R([vaddq_u32(x3[0], t33[0])]);
		let t82: R<1> = R([vmulq_u32(t75[0], t81[0])]);
		let t83: R<1> = R([vaddq_u32(x2[0], t82[0])]);
		let t84 = words1(t83);
		stj_u32(live, t80, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85: R<1> = R([vaddq_u32(x20[0], t33[0])]);
		let t86 = splat(2u32);
		let t87: R<1> = R([vaddq_u32(x3[0], t86[0])]);
		let t88: R<1> = R([vmulq_u32(t75[0], t87[0])]);
		let t89: R<1> = R([vaddq_u32(x2[0], t88[0])]);
		let t90 = words1(t89);
		stj_u32(live, t85, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(3u32);
		let t92: R<1> = R([vaddq_u32(x3[0], t91[0])]);
		let t93: R<1> = R([vmulq_u32(t75[0], t92[0])]);
		let t94: R<1> = R([vaddq_u32(x2[0], t93[0])]);
		let t95 = words1(t94);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		let t96: R<1> = R([x9[0]]);
		let t97: R<1> = R([vaddq_u32(x3[0], t75[0])]);
		let t98: R<1> = R([vmulq_u32(t75[0], t97[0])]);
		let t99: R<1> = R([vaddq_u32(x2[0], t98[0])]);
		let t100 = words1(t99);
		stj_u32(live, t96, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101: R<1> = R([x10[0]]);
		let t102: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		let t103: R<1> = R([vmulq_u32(t75[0], t102[0])]);
		let t104: R<1> = R([vaddq_u32(x2[0], t103[0])]);
		let t105 = words1(t104);
		stj_u32(live, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let t106 = splat(6u32);
		let t107: R<1> = R([vaddq_u32(x3[0], t106[0])]);
		let t108: R<1> = R([vmulq_u32(t75[0], t107[0])]);
		let t109: R<1> = R([vaddq_u32(x2[0], t108[0])]);
		let t110 = words1(t109);
		stj_u32(live, t3, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
		let t111 = splat(7u32);
		let t112: R<1> = R([vaddq_u32(x3[0], t111[0])]);
		let t113: R<1> = R([vmulq_u32(t75[0], t112[0])]);
		let t114: R<1> = R([vaddq_u32(x2[0], t113[0])]);
		let t115 = words1(t114);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
		x24 = t3;
		x25 = t47;
		x26 = 0u32;
		let mut t116 = live;
		loop {
			let t117 = splat(x26);
			let t118: R<1> = R([vcleq_u32(t117[0], x20[0])]);
			t116 = R([vandq_u32(t116[0], t118[0])]);
			if !any(&t116) { break; }
			let t119 = splat(8u32);
			let t120: R<1> = R([vaddq_u32(x3[0], t119[0])]);
			let t121 = splat(4u32.wrapping_mul(x26));
			x27 = R([vaddq_u32(t120[0], t121[0])]);
			let t122: R<1> = R([vmulq_u32(t75[0], x27[0])]);
			let t123: R<1> = R([vaddq_u32(x2[0], t122[0])]);
			let t124 = words1(t123);
			stj_u32(t116, t47, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(x26);
			let t126: R<1> = R([vceqq_u32(t125[0], x20[0])]);
			let mut t127 = Z1;
			let t128: R<1> = R([vandq_u32(t116[0], t126[0])]);
			let t129: R<1> = R([vbicq_u32(t116[0], t126[0])]);
			{
				t127 = R([vbslq_u32(t128[0], t3[0], t127[0])]);
			}
			{
				let t130: R<1> = R([vshlq_u32(x21[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x26) & 31) as i32)))]);
				let t131 = splat(15u32);
				let t132: R<1> = R([vandq_u32(t130[0], t131[0])]);
				t127 = R([vbslq_u32(t129[0], t132[0], t127[0])]);
			}
			x28 = t127;
			x29 = t111;
			x30 = t47;
			let t133 = splat64(0i64 as u64);
			x31 = t133;
			let t134 = splat(15u32);
			let t135: R<1> = R([vcneq_u32(x28[0], t134[0])]);
			let t136: R<1> = R([vandq_u32(t116[0], t135[0])]);
			if any(&t136) {
				let t137 = splat(x26);
				let t138: R<1> = R([vceqq_u32(t137[0], x20[0])]);
				let mut t139 = Z1;
				let t140: R<1> = R([vandq_u32(t136[0], t138[0])]);
				let t141: R<1> = R([vbicq_u32(t136[0], t138[0])]);
				{
					t139 = R([vbslq_u32(t140[0], x22[0], t139[0])]);
				}
				if any(&t141) {
					let t142 = splat(14u32);
					let t143: R<1> = R([vceqq_u32(x28[0], t142[0])]);
					let mut t144 = Z1;
					let t145: R<1> = R([vandq_u32(t141[0], t143[0])]);
					let t146: R<1> = R([vbicq_u32(t141[0], t143[0])]);
					{
						t144 = R([vbslq_u32(t145[0], x17[0], t144[0])]);
					}
					if any(&t146) {
						let t147: R<1>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
							let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
							let mut t151 = [0u32; 16];
							let mut t152 = t148;
							while t152 != 0 {
								let j = t152.trailing_zeros() as usize;
								t152 &= t152 - 1;
								let t153 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), t149[j], t150[j] != 0);
								t151[j] = t153;
							}
							t147 = core::mem::transmute::<[u32; 16], R<1>>(t151);
						} else {
							t147 = i64bf722434a89e9e(l, lid0, t146, x28, x18);
						}
						t144 = R([vbslq_u32(t146[0], t147[0], t144[0])]);
					}
					t139 = R([vbslq_u32(t141[0], t144[0], t139[0])]);
				}
				x32 = t139;
				let t154 = splat64(x1 as usize as u64);
				x33 = i4b4eb20aa41e3678(l, lid0, t136, x0, t154, x4, x5, x6, x32);
				let t155: R<1> = R([vceqq_u32(x33[0], t3[0])]);
				let mut t156 = Z1;
				let t157: R<1> = R([vandq_u32(t136[0], t155[0])]);
				let t158: R<1> = R([vbicq_u32(t136[0], t155[0])]);
				{
					t156 = R([vbslq_u32(t157[0], t47[0], t156[0])]);
				}
				if any(&t158) {
					let t159 = cat_w(lo(x33), Z1);
					let t160 = i88963862ee3f2f85(l, lid0, t158, x0, x4, t159, &mut x31);
					t156 = R([vbslq_u32(t158[0], t160[0], t156[0])]);
				}
				x29 = R([vbslq_u32(t136[0], t156[0], x29[0])]);
				let t161: R<1> = R([vceqq_u32(x33[0], t3[0])]);
				let t162: R<1> = R([vandq_u32(t136[0], t161[0])]);
				{
					x31 = R(core::array::from_fn(|r| vbslq_u32(t162[0], t133[r], x31[r])));
				}
			}
			let t163: R<1> = R([vceqq_u32(x29[0], t33[0])]);
			let t164: R<1> = R([vandq_u32(t116[0], t163[0])]);
			if any(&t164) {
				let t165: R<1>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
					let t169 = core::mem::transmute::<R<2>, [u32; 32]>(x31);
					let mut t170 = [0u32; 16];
					let mut t171 = t166;
					while t171 != 0 {
						let j = t171.trailing_zeros() as usize;
						t171 &= t171 - 1;
						let t172 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t167[j], t168[j], ((t169[16 + j] as u64) << 32 | t169[j] as u64) as i64);
						t170[j] = t172;
					}
					t165 = core::mem::transmute::<[u32; 16], R<1>>(t170);
				} else {
					t165 = ib4ba6d4e10d9f135(l, lid0, t164, x1, x2, x27, x31);
				}
				x34 = t165;
				let t173: R<1> = R([vcneq_u32(x34[0], t3[0])]);
				let t174: R<1> = R([vandq_u32(t164[0], t173[0])]);
				if any(&t174) {
					x29 = R([vbslq_u32(t174[0], t86[0], x29[0])]);
					let t175: R<1> = R([vaddq_u32(x34[0], t33[0])]);
					let t176: R<1> = R([vmulq_u32(t75[0], t175[0])]);
					let t177: R<1> = R([vaddq_u32(x2[0], t176[0])]);
					let t178 = ix_on(t174, t177);
					let t179 = ld_u32(x1 as *const u8, t178, 1);
					x30 = R([vbslq_u32(t174[0], t179[0], x30[0])]);
				}
				let t180: R<1> = R([vbicq_u32(t164[0], t173[0])]);
				if any(&t180) {
					let t181 = splat(x26);
					let t182: R<1> = R([vceqq_u32(t181[0], x20[0])]);
					let t183: R<1> = R([vandq_u32(t180[0], t182[0])]);
					if any(&t183) {
						x24 = R([vbslq_u32(t183[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0], x24[0])]);
						let t184: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0], t33[0])]);
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t183[0], t184[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
						let t185: R<1>;
						let t186 = bits(&t183);
						if t186.count_ones() <= 2 {
							let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let mut t188 = [0u32; 16];
							let mut t189 = t186;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t187[j], 253u32, 0u32);
								t188[j] = t190;
							}
							t185 = core::mem::transmute::<[u32; 16], R<1>>(t188);
						} else {
							let t191 = splat(253u32);
							t185 = i0ccbb6aa19eaf48c(l, lid0, t183, x24, t191, 0u32);
						}
						x30 = R([vbslq_u32(t183[0], t185[0], x30[0])]);
					}
					let t192: R<1> = R([vbicq_u32(t180[0], t182[0])]);
					{
						let t193 = splat(11u32);
						res = R([vbslq_u32(t192[0], t193[0], res[0])]);
						live = R([vbicq_u32(live[0], t192[0])]);
					}
				}
			}
			let t194: R<1> = R([vbicq_u32(t116[0], t163[0])]);
			if any(&t194) {
				let t195: R<1> = R([vceqq_u32(x29[0], t106[0])]);
				let t196: R<1> = R([vandq_u32(t194[0], t195[0])]);
				if any(&t196) {
					let t197 = splat(x26);
					let t198: R<1> = R([vcneq_u32(t197[0], x20[0])]);
					let t199: R<1> = R([vandq_u32(t196[0], t198[0])]);
					{
						let t200 = splat(11u32);
						res = R([vbslq_u32(t199[0], t200[0], res[0])]);
						live = R([vbicq_u32(live[0], t199[0])]);
					}
				}
				let t201: R<1> = R([vbicq_u32(t194[0], t195[0])]);
				if any(&t201) {
					let t202: R<1> = R([vceqq_u32(x29[0], t47[0])]);
					let t203: R<1> = R([vandq_u32(t201[0], t202[0])]);
					{
						res = R([vbslq_u32(t203[0], t119[0], res[0])]);
						live = R([vbicq_u32(live[0], t203[0])]);
					}
				}
			}
			let t204: R<1> = R([vandq_u32(t116[0], live[0])]);
			if any(&t204) {
				let t205: R<1> = R([vceqq_u32(x29[0], t86[0])]);
				let t206: R<1> = R([vceqq_u32(x29[0], t75[0])]);
				let t207: R<1> = R([vorrq_u32(t205[0], t206[0])]);
				let t208: R<1> = R([vceqq_u32(x29[0], t2[0])]);
				let t209: R<1> = R([vorrq_u32(t207[0], t208[0])]);
				let t210: R<1> = R([vceqq_u32(x29[0], t111[0])]);
				let t211: R<1> = R([vorrq_u32(t209[0], t210[0])]);
				let t212: R<1> = R([vandq_u32(t204[0], t211[0])]);
				{
					let t213 = splat(1u32.wrapping_shl(x26 as u32));
					let t214: R<1> = R([vorrq_u32(x25[0], t213[0])]);
					x25 = R([vbslq_u32(t212[0], t214[0], x25[0])]);
				}
				let t215: R<1> = R([vmulq_u32(t75[0], x27[0])]);
				let t216: R<1> = R([vaddq_u32(x2[0], t215[0])]);
				let t217 = words1(t216);
				stj_u32(t204, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218: R<1> = R([vaddq_u32(x27[0], t33[0])]);
				let t219: R<1> = R([vmulq_u32(t75[0], t218[0])]);
				let t220: R<1> = R([vaddq_u32(x2[0], t219[0])]);
				let t221 = words1(t220);
				stj_u32(t204, x30, |j| (x1 as *mut u8).add(t221[j] as usize * 1));
				let t222: R<1> = R([x31[0]]);
				let t223: R<1> = R([vaddq_u32(x27[0], t86[0])]);
				let t224: R<1> = R([vmulq_u32(t75[0], t223[0])]);
				let t225: R<1> = R([vaddq_u32(x2[0], t224[0])]);
				let t226 = words1(t225);
				stj_u32(t204, t222, |j| (x1 as *mut u8).add(t226[j] as usize * 1));
				let t227 = shr64(x31, 32u64 as u32);
				let t228: R<1> = R([t227[0]]);
				let t229: R<1> = R([vaddq_u32(x27[0], t91[0])]);
				let t230: R<1> = R([vmulq_u32(t75[0], t229[0])]);
				let t231: R<1> = R([vaddq_u32(x2[0], t230[0])]);
				let t232 = words1(t231);
				stj_u32(t204, t228, |j| (x1 as *mut u8).add(t232[j] as usize * 1));
			}
			let t233: R<1> = R([vandq_u32(t116[0], live[0])]);
			let t234 = x26;
			x26 = x26.wrapping_add(1u32);
			t116 = R([vandq_u32(t116[0], live[0])]);
		}
		if any(&live) {
			let t235: R<1> = R([vaddq_u32(x3[0], t106[0])]);
			let t236: R<1> = R([vmulq_u32(t75[0], t235[0])]);
			let t237: R<1> = R([vaddq_u32(x2[0], t236[0])]);
			let t238 = words1(t237);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
			let t239: R<1> = R([vaddq_u32(x3[0], t111[0])]);
			let t240: R<1> = R([vmulq_u32(t75[0], t239[0])]);
			let t241: R<1> = R([vaddq_u32(x2[0], t240[0])]);
			let t242 = words1(t241);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
			let t243 = splat(8u32);
			let t244: R<1> = R([vaddq_u32(x3[0], t243[0])]);
			let t245: R<1> = R([vaddq_u32(x20[0], t33[0])]);
			let t246: R<1> = R([vmulq_u32(t75[0], t245[0])]);
			let t247: R<1> = R([vaddq_u32(t244[0], t246[0])]);
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t247[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
			res = R([vbslq_u32(live[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if14266e6fc0f62f6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 312);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 312);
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
		let t16 = ia66d6ef2c1d76293(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 312);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 312);
			let t24 = i0f2cd3b1e331355e(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i81ec57fa4bfb0930(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_built`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if14a59ed93051a92(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>, x4: &mut R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4: R<2>;
		let t5 = bits(&t3);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t9 = [0u32; 32];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ib64e11055bf1d23f(l, lid0, splat(u32::MAX), x0, t6[j], (t7[16 + j] as u64) << 32 | t7[j] as u64, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[16 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			t4 = id23c44b6fea2fad5(l, lid0, t3, x0, x1, x2, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x5 = t0;
		x6 = x1;
		let mut t12 = live;
		loop {
			let t13 = splat(4294967295u32);
			let t14: R<1> = R([vcneq_u32(x6[0], t13[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = splat64(x0 as usize as u64);
			let t16 = ibec9f87b41358bac(l, lid0, t12, t15, x6);
			let t17 = x5 + splat64(1u64);
			x5 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], x5[r])));
			let t18: R<1>;
			let t19 = bits(&t12);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t22 = [0u32; 16];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t25 = ib057a6b042aa3e15(l, lid0, splat(u32::MAX), t24, (t20[16 + j] as u64) << 32 | t20[j] as u64, t21[j]);
					t22[j] = if t25 { u32::MAX } else { 0 };
				}
				t18 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				t18 = i75f82dbb6edbf28d(l, lid0, t12, t16.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t26: R<1> = R([vmvnq_u32(t18[0])]);
			let t27: R<1> = R([vandq_u32(t12[0], t26[0])]);
			if any(&t27) {
				let t28 = iota(0u32);
				let t29 = ix_on(t27, t28);
				let t30 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t29, 80);
				let t31 = ix_on(t27, t28);
				let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t31, 80);
				let t33: R<1> = R([vsubq_u32(t30[0], t32[0])]);
				let t34: R<1> = R([t33[0]]);
				let t35 = (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] + cat_w(t34, Z1);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t27[0], t35[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
			}
			let t36 = iota(0u32);
			let t37 = ix_on(t12, t36);
			x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t37, 80);
			let t38: R<1> = R([vandq_u32(t12[0], live[0])]);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], x5[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_digests_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1f3ec74c3230737(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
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
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = id6527c2488aacb83(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = i9f1df5d194b99a0f(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ib27b4457c0149f1e(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	ief79ac77f65381b6(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1f8246af0055d1d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	let t3 = ibec9f87b41358bac(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 200));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23: R<1> = R([vbicq_u32(live[0], t22[0])]);
	let mut t24: R<1> = t22;
	if any(&t23) {
		let t25 = ix_on(t23, t0);
		let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
		let mut t30: R<1> = t28;
		if any(&t29) {
			let t31 = ix_on(t29, t0);
			let t32 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t31, 200);
			let t33 = splat(4294967295u32);
			let t34: R<1> = R([vceqq_u32(t32[0], t33[0])]);
			t30 = R([vbslq_u32(t29[0], t34[0], t30[0])]);
		}
		t24 = R([vbslq_u32(t23[0], t30[0], t24[0])]);
	}
	let t35: R<1> = R([vandq_u32(live[0], t24[0])]);
	{
		live = R([vbicq_u32(live[0], t35[0])]);
	}
	if any(&live) {
		let t36 = ix_on(live, t6);
		let t37 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t36, 80);
		let t38: R<1> = R([vtstq_u32(t37[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		if any(&t39) {
			let t40 = ix_on(t39, t0);
			let t41 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t40, 200);
			let t42 = Z1;
			let t43: R<1> = R([vceqq_u32(t41[0], t42[0])]);
			let t44: R<1> = R([vandq_u32(t39[0], t43[0])]);
			{
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			let t45: R<1> = R([vandq_u32(t39[0], live[0])]);
			if any(&t45) {
				let t46: R<1>;
				let t47 = bits(&t45);
				if t47.count_ones() <= 2 {
					let mut t48 = [0u32; 16];
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t48[j] = t50;
					}
					t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				} else {
					let t51: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t52: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = splat64(x0b as usize as u64) + t53;
					let t55 = cat_w(lo(t54), hi(t54));
					t46 = i046cb95311d890c8(l, lid0, t45, t55, t42);
				}
				let t56 = splat(16u32);
				let t57: R<1> = R([vcltq_u32(t46[0], t56[0])]);
				let mut t58 = Z2;
				let t59: R<1> = R([vandq_u32(t45[0], t57[0])]);
				let t60: R<1> = R([vbicq_u32(t45[0], t57[0])]);
				if any(&t59) {
					let t61 = ix_on(t59, t6);
					let t62 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t61, 80);
					let t63: R<1>;
					let t64 = bits(&t59);
					if t64.count_ones() <= 2 {
						let mut t65 = [0u32; 16];
						let mut t66 = t64;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t65[j] = t67;
						}
						t63 = core::mem::transmute::<[u32; 16], R<1>>(t65);
					} else {
						let t68: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t69: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = splat64(x0b as usize as u64) + t70;
						let t72 = cat_w(lo(t71), hi(t71));
						t63 = i046cb95311d890c8(l, lid0, t59, t72, t42);
					}
					let t73 = splat(8u32);
					let t74: R<1> = R([vmulq_u32(t73[0], t63[0])]);
					let t75 = splat(648u32);
					let t76: R<1> = R([vaddq_u32(t75[0], t74[0])]);
					let t77: R<1> = R([t76[0]]);
					let t78 = t62 + cat_w(t77, Z1);
					let t79 = lda_u64(t78, t59);
					t58 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t79[r], t58[r])));
				}
				{
					let t80 = splat64(0u64);
					t58 = R(core::array::from_fn(|r| vbslq_u32(t60[0], t80[r], t58[r])));
				}
				x3 = t58;
				let t81 = eq64(x3, splat64(0u64));
				let t82: R<1> = R([vandq_u32(t45[0], t81[0])]);
				{
					live = R([vbicq_u32(live[0], t82[0])]);
				}
				let t83: R<1> = R([vandq_u32(t45[0], live[0])]);
				if any(&t83) {
					let t84 = ix_on(t83, t6);
					let t85 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t84, 80);
					let t86 = t85 + splat64(632u64);
					x4 = lda_u32(t86, t83);
					let t87 = splat(3u32);
					let t88 = words1(t0);
					stj_u32(t83, t87, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t88[j] as usize * 200));
					let t89: R<2>;
					let t90 = bits(&t83);
					if t90.count_ones() <= 2 {
						let t91 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
						let t92 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t93 = [0u32; 32];
						let mut t94 = t90;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t91[16 + j] as u64) << 32 | t91[j] as u64, t92[j]);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[16 + j] = (t96 >> 32) as u32;
						}
						t89 = core::mem::transmute::<[u32; 32], R<2>>(t93);
					} else {
						t89 = ib078bf246a262a09(l, lid0, t83, x3, x4);
					}
					let t97 = words1(t0);
					stj_u64(t83, t89, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t97[j] as usize * 200));
					let t98 = ix_on(t83, t6);
					let t99 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t98, 80);
					let t100: R<2>;
					let t101 = bits(&t83);
					if t101.count_ones() <= 2 {
						let mut t102 = [0u32; 32];
						let mut t103 = t101;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t105: u64 = t104 as u64;
							t102[j] = t105 as u32;
							t102[16 + j] = (t105 >> 32) as u32;
						}
						t100 = core::mem::transmute::<[u32; 32], R<2>>(t102);
					} else {
						let t106: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t107: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t108 = cat_w(lo(t106), lo(t107));
						let t109 = splat64(x0b as usize as u64) + t108;
						let t110 = cat_w(lo(t109), hi(t109));
						t100 = ib7ea59d01a9d09cb(l, lid0, t83, t110, 0u32);
					}
					let t111: R<1>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<2>, [u32; 32]>(t100);
						let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t115 = [0u32; 16];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t113[16 + j] as u64) << 32 | t113[j] as u64) as i64, t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 16], R<1>>(t115);
					} else {
						t111 = i3e5aa0d5c66006d2(l, lid0, t83, t100, x4);
					}
					let t118 = splat(4u32);
					let t119: R<1> = R([vmulq_u32(t118[0], t111[0])]);
					let t120: R<1> = R([t119[0]]);
					let t121 = x3 + cat_w(t120, Z1);
					let t122 = t99 + t121;
					let t123 = lda_u32(t122, t83);
					let t124 = words1(t0);
					stj_u32(t83, t123, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t124[j] as usize * 200));
					let t125 = words1(t0);
					stj_u32(t83, t42, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t125[j] as usize * 200));
					live = R([vbicq_u32(live[0], t83[0])]);
				}
			}
		}
		if any(&live) {
			let t126 = ix_on(live, t0);
			let t127 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t126, 200);
			let t128 = Z1;
			let t129: R<1> = R([vcneq_u32(t127[0], t128[0])]);
			let t130: R<1> = R([vandq_u32(live[0], t129[0])]);
			let mut t131: R<1> = t129;
			if any(&t130) {
				let t132: R<1>;
				let t133 = bits(&t130);
				if t133.count_ones() <= 2 {
					let t134 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t135 = [0u32; 16];
					let mut t136 = t133;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t134[j]);
						t135[j] = if t137 { u32::MAX } else { 0 };
					}
					t132 = core::mem::transmute::<[u32; 16], R<1>>(t135);
				} else {
					t132 = ifd59683f8bd56678(l, lid0, t130, x0b, x0i, x1);
				}
				let t138: R<1> = R([vmvnq_u32(t132[0])]);
				t131 = R([vbslq_u32(t130[0], t138[0], t131[0])]);
			}
			let t139: R<1> = R([vandq_u32(live[0], t131[0])]);
			if any(&t139) {
				let t140 = ix_on(t139, t0);
				let t141 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t140, 200);
				let t142 = words1(t0);
				stj_u32(t139, t141, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t142[j] as usize * 200));
				live = R([vbicq_u32(live[0], t139[0])]);
			}
			if any(&live) {
				let t143 = ia6c874b816af299b(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t144: R<1> = R([vandq_u32(live[0], t143[0])]);
				{
					live = R([vbicq_u32(live[0], t144[0])]);
				}
				if any(&live) {
					let t145 = ix_on(live, t0);
					let t146 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t145, 200);
					let t147: R<1> = R([vceqq_u32(t146[0], t128[0])]);
					let t148: R<1> = R([vandq_u32(live[0], t147[0])]);
					{
						live = R([vbicq_u32(live[0], t148[0])]);
					}
					if any(&live) {
						x5 = t128;
						let mut t149 = live;
						loop {
							let t150 = ix_on(t149, t0);
							let t151 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t150, 200);
							let t152: R<1> = R([vcltq_u32(x5[0], t151[0])]);
							let t153: R<1> = R([vandq_u32(t149[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t155, 80);
								let t157: R<1> = R([vcltq_u32(x5[0], t156[0])]);
								t154 = R([vbslq_u32(t153[0], t157[0], t154[0])]);
							}
							let t158: R<1> = R([vandq_u32(t149[0], t154[0])]);
							let mut t159: R<1> = t154;
							if any(&t158) {
								let t160 = ix_on(t158, t6);
								let t161 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t160, 80);
								let t162: R<1> = R([x5[0]]);
								let t163 = t161 + cat_w(t162, Z1);
								let t164 = lda_u8(t163, t158);
								let t165: R<1>;
								let t166 = bits(&t158);
								if t166.count_ones() <= 2 {
									let t167 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
									let mut t168 = [0u32; 16];
									let mut t169 = t166;
									while t169 != 0 {
										let j = t169.trailing_zeros() as usize;
										t169 &= t169 - 1;
										let t170 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t167[j]);
										t168[j] = t170;
									}
									t165 = core::mem::transmute::<[u32; 16], R<1>>(t168);
								} else {
									let t171: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t172: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t173 = cat_w(lo(t171), lo(t172));
									let t174 = splat64(x0b as usize as u64) + t173;
									let t175 = cat_w(lo(t174), hi(t174));
									t165 = i046cb95311d890c8(l, lid0, t158, t175, x5);
								}
								let t176: R<1> = R([vceqq_u32(t164[0], t165[0])]);
								t159 = R([vbslq_u32(t158[0], t176[0], t159[0])]);
							}
							t149 = R([vandq_u32(t149[0], t159[0])]);
							if !any(&t149) { break; }
							let t177 = x5;
							x5 = R([vsubq_u32(x5[0], t149[0])]);
						}
						x6 = 0u32;
						let mut t178 = live;
						loop {
							let mut t179 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t180 = ix_on(t178, t0);
								let t181 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t180, 200);
								t179 = R([vcltq_u32(x5[0], t181[0])]);
							}
							t178 = R([vandq_u32(t178[0], t179[0])]);
							if !any(&t178) { break; }
							let mut t182 = Z1;
							let mut t183 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t184 = ix_on(t178, t0);
								let t185 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t184, 200);
								let t186 = splat(1u32);
								t183 = R([vceqq_u32(t185[0], t186[0])]);
							}
							let t187: R<1> = R([vandq_u32(t178[0], t183[0])]);
							let mut t188: R<1> = t183;
							if any(&t187) {
								let t189 = ix_on(t187, t6);
								let t190 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t189, 80);
								let t191 = ne64(t190, splat64(0u64));
								t188 = R([vbslq_u32(t187[0], t191[0], t188[0])]);
							}
							let t192: R<1> = R([vandq_u32(t178[0], t188[0])]);
							let mut t193: R<1> = t188;
							if any(&t192) {
								let t194 = ix_on(t192, t6);
								let t195 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t194, 80);
								let t196: R<1> = R([vcneq_u32(t195[0], t16[0])]);
								t193 = R([vbslq_u32(t192[0], t196[0], t193[0])]);
							}
							let t197: R<1> = R([vandq_u32(t178[0], t193[0])]);
							if any(&t197) {
								let t198 = ix_on(t197, t6);
								let t199 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t198, 80);
								let t200: R<1>;
								let t201 = bits(&t197);
								if t201.count_ones() <= 2 {
									let mut t202 = [0u32; 16];
									let mut t203 = t201;
									while t203 != 0 {
										let j = t203.trailing_zeros() as usize;
										t203 &= t203 - 1;
										let t204 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t202[j] = t204;
									}
									t200 = core::mem::transmute::<[u32; 16], R<1>>(t202);
								} else {
									let t205: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t206: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t207 = cat_w(lo(t205), lo(t206));
									let t208 = splat64(x0b as usize as u64) + t207;
									let t209 = cat_w(lo(t208), hi(t208));
									t200 = i046cb95311d890c8(l, lid0, t197, t209, t128);
								}
								let t210: R<2>;
								let t211 = bits(&t197);
								if t211.count_ones() <= 2 {
									let t212 = core::mem::transmute::<R<2>, [u32; 32]>(t199);
									let t213 = core::mem::transmute::<R<1>, [u32; 16]>(t200);
									let mut t214 = [0u32; 32];
									let mut t215 = t211;
									while t215 != 0 {
										let j = t215.trailing_zeros() as usize;
										t215 &= t215 - 1;
										let t216 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t212[16 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8, t213[j]);
										let t217: u64 = t216 as usize as u64;
										t214[j] = t217 as u32;
										t214[16 + j] = (t217 >> 32) as u32;
									}
									t210 = core::mem::transmute::<[u32; 32], R<2>>(t214);
								} else {
									t210 = i227c51ba3514b5aa(l, lid0, t197, t199, t200);
								}
								x7 = t210;
								let t218 = addrs_w(x7, t197);
								let t219 = ne64(x7, splat64(0u64));
								let t220: R<1> = R([vandq_u32(t197[0], t219[0])]);
								if any(&t220) {
									let t221: R<2>;
									let t222 = bits(&t220);
									if t222.count_ones() <= 2 {
										let mut t223 = [0u32; 32];
										let mut t224 = t222;
										while t224 != 0 {
											let j = t224.trailing_zeros() as usize;
											t224 &= t224 - 1;
											let t225 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t226: u64 = t225 as u64;
											t223[j] = t226 as u32;
											t223[16 + j] = (t226 >> 32) as u32;
										}
										t221 = core::mem::transmute::<[u32; 32], R<2>>(t223);
									} else {
										let t227: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
										let t228: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
										let t229 = cat_w(lo(t227), lo(t228));
										let t230 = splat64(x0b as usize as u64) + t229;
										let t231 = cat_w(lo(t230), hi(t230));
										t221 = ib7ea59d01a9d09cb(l, lid0, t220, t231, 0u32);
									}
									let t232 = icba029c2629288b7(l, lid0, t220, x7, t221);
									let t233 = ix_on(t220, t6);
									let t234 = ld_u32((t232.as_ptr() as *const u8) as *const u8, t233, 8);
									x8_0 = R([vbslq_u32(t220[0], t234[0], x8_0[0])]);
									let t235 = ix_on(t220, t6);
									let t236 = ld_u32((t232.as_ptr() as *const u8).wrapping_add(4) as *const u8, t235, 8);
									x8_4 = R([vbslq_u32(t220[0], t236[0], x8_4[0])]);
									let t237 = splat(5u32);
									let t238 = words1(t0);
									stj_u32(t220, t237, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t238[j] as usize * 200));
									let t239 = x7 + splat64(136u64);
									let t240: [usize; 16] = core::array::from_fn(|j| t218[j].wrapping_add(136u64 as u64 as usize));
									let t241 = ix_on(t220, t6);
									let t242 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t241, 80);
									let t243 = t239 - t242;
									let t244: u64 = 1i64 as u64;
									let t245 = splat(t244 as u32);
									let t246 = splat((t244 >> 32) as u32);
									let (mut t247xl, mut t247xh, mut t247yl, mut t247yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
									vst1q_u32(t247xl.as_mut_ptr().add(0), t243[0]); vst1q_u32(t247xh.as_mut_ptr().add(0), t243[1]); vst1q_u32(t247yl.as_mut_ptr().add(0), t245[0]); vst1q_u32(t247yh.as_mut_ptr().add(0), t246[0]);
									for j in 0..16 { let q = (((t247xh[j] as u64) << 32 | t247xl[j] as u64) as i64).checked_div(((t247yh[j] as u64) << 32 | t247yl[j] as u64) as i64).unwrap_or(0) as u64; t247xl[j] = q as u32; t247xh[j] = (q >> 32) as u32; }
									let t248: R<1> = R([vld1q_u32(t247xl.as_ptr().add(0))]);
									let t249: R<1> = R([vld1q_u32(t247xh.as_ptr().add(0))]);
									let t250 = cat_w(t248, t249);
									let t251: R<1> = R([t250[0]]);
									let t252 = words1(t0);
									stj_u32(t220, t251, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t252[j] as usize * 200));
									let t253 = words1(t0);
									stj_u32(t220, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t253[j] as usize * 200));
									let t254 = words1(t0);
									stj_u32(t220, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t254[j] as usize * 200));
									live = R([vbicq_u32(live[0], t220[0])]);
								}
							}
							let t255: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t182[0])]);
							if any(&t255) {
								x9 = 0u32;
								let t256: R<1>;
								let t257 = bits(&t255);
								if t257.count_ones() <= 2 {
									let mut t258 = [0u32; 16];
									let mut t259 = t257;
									while t259 != 0 {
										let j = t259.trailing_zeros() as usize;
										t259 &= t259 - 1;
										let t260: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t261 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t260);
										t258[j] = t261;
									}
									t256 = core::mem::transmute::<[u32; 16], R<1>>(t258);
								} else {
									t256 = i1d154bedb7f4de09(l, lid0, t255, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t256;
								let mut t262 = t255;
								loop {
									let t263 = splat(x9);
									let t264: R<1> = R([vcltq_u32(t263[0], x10[0])]);
									t262 = R([vandq_u32(t262[0], t264[0])]);
									if !any(&t262) { break; }
									let mut t265 = Z1;
									let t266: R<2>;
									let t267 = bits(&t262);
									if t267.count_ones() <= 2 {
										let mut t268 = [0u32; 32];
										let mut t269 = t267;
										while t269 != 0 {
											let j = t269.trailing_zeros() as usize;
											t269 &= t269 - 1;
											let t270: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t271 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t270, x9);
											let t272: u64 = t271 as usize as u64;
											t268[j] = t272 as u32;
											t268[16 + j] = (t272 >> 32) as u32;
										}
										t266 = core::mem::transmute::<[u32; 32], R<2>>(t268);
									} else {
										t266 = i8c672693af5a6bcf(l, lid0, t262, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t266;
									let t273 = addrs_w(x11, t262);
									let t274 = x11 + splat64(0u64);
									let t275: [usize; 16] = core::array::from_fn(|j| t273[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t275[j] as *const u8) as *const u8);
									let t276 = x11 + splat64(4u64);
									let t277: [usize; 16] = core::array::from_fn(|j| t273[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t277[j] as *const u8) as *const u8);
									let t278: R<1>;
									if ((x6) == (0u32)) {
										let t279: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t280: R<1> = R([vandq_u32(t262[0], t279[0])]);
										let mut t281: R<1> = t279;
										if any(&t280) {
											let t282 = ix_on(t280, t0);
											let t283 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t282, 200);
											let t284: R<1> = R([vcgeq_u32(x12[0], t283[0])]);
											t281 = R([vbslq_u32(t280[0], t284[0], t281[0])]);
										}
										t278 = R([vshrq_n_u32::<31>(t281[0])]);
									} else {
										let t285: R<1> = R([vceqq_u32(x13[0], t128[0])]);
										let t286: R<1> = R([vandq_u32(t262[0], t285[0])]);
										let mut t287: R<1> = t285;
										if any(&t286) {
											let t288 = ix_on(t286, t0);
											let t289 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t288, 200);
											let t290: R<1> = R([vceqq_u32(x12[0], t289[0])]);
											t287 = R([vbslq_u32(t286[0], t290[0], t287[0])]);
										}
										t278 = R([vshrq_n_u32::<31>(t287[0])]);
									}
									x14 = R([vtstq_u32(t278[0], t278[0])]);
									x15 = 0u32;
									let mut t291 = t262;
									loop {
										let t292 = ix_on(t291, t0);
										let t293 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t292, 200);
										let t294 = splat(x15);
										let t295: R<1> = R([vcltq_u32(t294[0], t293[0])]);
										let t296: R<1> = R([vandq_u32(t295[0], x14[0])]);
										t291 = R([vandq_u32(t291[0], t296[0])]);
										if !any(&t291) { break; }
										let t297: R<1>;
										let t298 = bits(&t291);
										if t298.count_ones() <= 2 {
											let t299 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
											let mut t300 = [0u32; 16];
											let mut t301 = t298;
											while t301 != 0 {
												let j = t301.trailing_zeros() as usize;
												t301 &= t301 - 1;
												let t302 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t299[16 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, x15);
												t300[j] = t302;
											}
											t297 = core::mem::transmute::<[u32; 16], R<1>>(t300);
										} else {
											let t303 = splat(x15);
											t297 = i71630803d8011a34(l, lid0, t291, x11, t303);
										}
										let t304: R<1>;
										let t305 = bits(&t291);
										if t305.count_ones() <= 2 {
											let mut t306 = [0u32; 16];
											let mut t307 = t305;
											while t307 != 0 {
												let j = t307.trailing_zeros() as usize;
												t307 &= t307 - 1;
												let t308 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t306[j] = t308;
											}
											t304 = core::mem::transmute::<[u32; 16], R<1>>(t306);
										} else {
											let t309: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t310: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t311 = cat_w(lo(t309), lo(t310));
											let t312 = splat64(x0b as usize as u64) + t311;
											let t313 = cat_w(lo(t312), hi(t312));
											let t314 = splat(x15);
											t304 = i046cb95311d890c8(l, lid0, t291, t313, t314);
										}
										let t315: R<1> = R([vceqq_u32(t297[0], t304[0])]);
										x14 = R([vbslq_u32(t291[0], t315[0], x14[0])]);
										let t316: R<1> = R([vandq_u32(t291[0], live[0])]);
										let t317 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t318: R<1> = R([vmvnq_u32(x14[0])]);
									let t319: R<1> = R([vandq_u32(t262[0], t318[0])]);
									if any(&t319) {
										t265 = R([vorrq_u32(t265[0], t319[0])]);
									}
									let t320: R<1> = R([vbicq_u32(vandq_u32(t262[0], live[0]), t265[0])]);
									if any(&t320) {
										if ((x6) == (0u32)) {
											let t321 = splat(4u32);
											let t322 = words1(t0);
											stj_u32(t320, t321, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t322[j] as usize * 200));
											let t323: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t324: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t325 = cat_w(lo(t323), lo(t324));
											let t326 = splat64(x0b as usize as u64) + t325;
											let t327 = cat_w(lo(t326), hi(t326));
											id00cf34b44780337(l, lid0, t320, t327, x11);
											live = R([vbicq_u32(live[0], t320[0])]);
										}
										let t328: R<1> = R([vbicq_u32(vandq_u32(t320[0], live[0]), t265[0])]);
										if any(&t328) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t329 = t328;
											loop {
												let t330 = ix_on(t329, t0);
												let t331 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t330, 200);
												let t332 = splat(x17);
												let t333: R<1> = R([vcltq_u32(t332[0], t331[0])]);
												t329 = R([vandq_u32(t329[0], t333[0])]);
												if !any(&t329) { break; }
												let t334 = ix_on(t329, t6);
												let t335 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t334, 80);
												let t336: R<2>;
												let t337 = bits(&t329);
												if t337.count_ones() <= 2 {
													let mut t338 = [0u32; 32];
													let mut t339 = t337;
													while t339 != 0 {
														let j = t339.trailing_zeros() as usize;
														t339 &= t339 - 1;
														let t340 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t341: u64 = t340 as u64;
														t338[j] = t341 as u32;
														t338[16 + j] = (t341 >> 32) as u32;
													}
													t336 = core::mem::transmute::<[u32; 32], R<2>>(t338);
												} else {
													let t342: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
													let t343: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
													let t344 = cat_w(lo(t342), lo(t343));
													let t345 = splat64(x0b as usize as u64) + t344;
													let t346 = cat_w(lo(t345), hi(t345));
													t336 = ib7ea59d01a9d09cb(l, lid0, t329, t346, x17);
												}
												let t347: R<2>;
												let t348 = bits(&t329);
												if t348.count_ones() <= 2 {
													let t349 = core::mem::transmute::<R<2>, [u32; 32]>(t335);
													let t350 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
													let t351 = core::mem::transmute::<R<2>, [u32; 32]>(t336);
													let mut t352 = [0u32; 32];
													let mut t353 = t348;
													while t353 != 0 {
														let j = t353.trailing_zeros() as usize;
														t353 &= t353 - 1;
														let t354 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t349[16 + j] as u64) << 32 | t349[j] as u64) as usize as *const u8, 0u32, (t350[16 + j] as u64) << 32 | t350[j] as u64, (t351[16 + j] as u64) << 32 | t351[j] as u64);
														let t355: u64 = t354;
														t352[j] = t355 as u32;
														t352[16 + j] = (t355 >> 32) as u32;
													}
													t347 = core::mem::transmute::<[u32; 32], R<2>>(t352);
												} else {
													t347 = i9746db4fcee249a6(l, lid0, t329, t335, 0u32, x16, t336);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t329[0], t347[r], x16[r])));
												let t356: R<1> = R([vandq_u32(t329[0], live[0])]);
												let t357 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t358 = ix_on(t328, t6);
											let t359 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t358, 80);
											let t360: R<2>;
											let t361 = bits(&t328);
											if t361.count_ones() <= 2 {
												let t362 = core::mem::transmute::<R<2>, [u32; 32]>(t359);
												let t363 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
												let mut t364 = [0u32; 32];
												let mut t365 = t361;
												while t365 != 0 {
													let j = t365.trailing_zeros() as usize;
													t365 &= t365 - 1;
													let t366 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t362[16 + j] as u64) << 32 | t362[j] as u64) as usize as *const u8, 0u32, x9, (t363[16 + j] as u64) << 32 | t363[j] as u64);
													let t367: u64 = t366;
													t364[j] = t367 as u32;
													t364[16 + j] = (t367 >> 32) as u32;
												}
												t360 = core::mem::transmute::<[u32; 32], R<2>>(t364);
											} else {
												t360 = ic27d7adb93d375ca(l, lid0, t328, t359, 0u32, x9, x16);
											}
											x18 = t360;
											let t368 = splat(1u32);
											let t369 = words1(t0);
											stj_u32(t328, t368, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t369[j] as usize * 200));
											let t370 = splat(x9);
											let t371 = words1(t0);
											stj_u32(t328, t370, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t371[j] as usize * 200));
											let t372 = shr64(x18, 32u64 as u32);
											let t373: R<1> = R([t372[0]]);
											let t374 = words1(t0);
											stj_u32(t328, t373, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t374[j] as usize * 200));
											let t375 = ix_on(t328, t0);
											let t376 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t375, 200);
											let t377: R<1> = R([x18[0]]);
											let t378: R<1> = R([vaddq_u32(t376[0], t377[0])]);
											let t379 = words1(t0);
											stj_u32(t328, t378, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t379[j] as usize * 200));
											live = R([vbicq_u32(live[0], t328[0])]);
										}
									}
									let t380: R<1> = R([vandq_u32(t262[0], live[0])]);
									let t381 = x9;
									x9 = x9.wrapping_add(1u32);
									t262 = R([vandq_u32(t262[0], live[0])]);
								}
							}
							let t382: R<1> = R([vandq_u32(t178[0], live[0])]);
							let t383 = x6;
							x6 = x6.wrapping_add(1u32);
							t178 = R([vandq_u32(t178[0], live[0])]);
						}
						if any(&live) {
							let t384: R<1> = R([vceqq_u32(x5[0], t128[0])]);
							let t385: R<1> = R([vandq_u32(live[0], t384[0])]);
							{
								live = R([vbicq_u32(live[0], t385[0])]);
							}
							if any(&live) {
								let t386 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t386, 80);
								let t387 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t387, 80);
								let mut t388 = live;
								loop {
									let t389: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t388 = R([vandq_u32(t388[0], t389[0])]);
									if !any(&t388) { break; }
									let t390: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t390[0], vdupq_n_s32(-1))]);
									let t391: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t392: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t393 = cat_w(lo(t391), lo(t392));
									let t394 = splat64(x0b as usize as u64) + t393;
									let t395 = cat_w(lo(t394), hi(t394));
									let t396 = i20874525e34f04d3(l, lid0, t388, t395, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t397 = splat(0i32 as u32);
									let t398: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t396[0]), vreinterpretq_s32_u32(t397[0]))]);
									let t399: R<1> = R([vandq_u32(t388[0], t398[0])]);
									{
										let t400 = splat(1u32);
										let t401: R<1> = R([vaddq_u32(x21[0], t400[0])]);
										x19 = R([vbslq_u32(t399[0], t401[0], x19[0])]);
									}
									let t402: R<1> = R([vbicq_u32(t388[0], t398[0])]);
									{
										x20 = R([vbslq_u32(t402[0], x21[0], x20[0])]);
									}
								}
								let t403 = words1(t0);
								stj_u32(live, t128, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t403[j] as usize * 200));
								let t404 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t404[j] as usize * 200));
								let t405 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t405[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}

/// `clif_f16_size`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if231fbe045eed7da(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = id3957cb2441e3f89(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x3[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<1> = R([t6[0]]);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic4e8f11043595ce3(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t8 = i1ffe33dbef75b232(l, lid0, t5, t7, t0);
		}
		t3 = R([vbslq_u32(t5[0], t8[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if23550165d1ebab4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i27be4764e6ca6a8d(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = ibec9f87b41358bac(l, lid0, t2, x0, x3);
		let t5 = id5019798cab85063(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if25b9c76dd020968(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [[u8; 24]; 16] {
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	x2_0 = 0usize as *const u8;
	let t0 = Z1;
	x2_8 = t0;
	x2_12 = t0;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (x0 as *const *const u8).read_unaligned();
	x2_8 = i5e202994b1a6b4eb(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	x2_12 = i7ac1909f15436403(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	x2_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 16];
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	for j in 0..16 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `enc_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2634ec365ca9988(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x4 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = bits(&t3);
			if t4.count_ones() <= 2 {
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut x0_j: *const u8 = ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8;
					let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut x1_j: u32 = t7[j];
					let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut x2_j: u32 = t8[j];
					let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut x3_j: bool = t9[j] != 0;
					let mut x4_j: u32 = x4;
					loop {
						let t10: u32;
						if ((x1_j) < (8u32)) {
							t10 = x1_j;
						} else {
							t10 = 8u32;
						}
						if !(x4_j < t10) { break; }
						let mut t11: bool = x3_j;
						if !t11 {
							t11 = ((x0_j.wrapping_add((48u32.wrapping_add(x4_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x2_j;
						}
						x3_j = t11;
						let t12 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t13 = words1(x3);
					t13[j] = if x3_j { u32::MAX } else { 0 };
					x3 = regs1(t13);
				}
				break;
			}
			let t14 = splat(8u32);
			let t15: R<1> = R([vcltq_u32(x1[0], t14[0])]);
			let mut t16 = Z1;
			let t17: R<1> = R([vandq_u32(t3[0], t15[0])]);
			let t18: R<1> = R([vbicq_u32(t3[0], t15[0])]);
			{
				t16 = R([vbslq_u32(t17[0], x1[0], t16[0])]);
			}
			{
				t16 = R([vbslq_u32(t18[0], t14[0], t16[0])]);
			}
			let t19 = splat(x4);
			let t20: R<1> = R([vcltq_u32(t19[0], t16[0])]);
			t3 = R([vandq_u32(t3[0], t20[0])]);
			if !any(&t3) { break; }
			let t21: R<1> = R([vbicq_u32(t3[0], x3[0])]);
			let mut t22: R<1> = x3;
			if any(&t21) {
				let t23 = x0 + splat64(48u32.wrapping_add(x4) as u64);
				let t24 = lda_u8(t23, t21);
				let t25: R<1> = R([vceqq_u32(t24[0], x2[0])]);
				t22 = R([vbslq_u32(t21[0], t25[0], t22[0])]);
			}
			x3 = R([vbslq_u32(t3[0], t22[0], x3[0])]);
			let t26: R<1> = R([vandq_u32(t3[0], live[0])]);
			let t27 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t28: R<1> = R([vmvnq_u32(x3[0])]);
		let mut t29 = Z1;
		let t30: R<1> = R([vandq_u32(live[0], t28[0])]);
		let t31: R<1> = R([vbicq_u32(live[0], t28[0])]);
		{
			let t32 = splat(2u32);
			t29 = R([vbslq_u32(t30[0], t32[0], t29[0])]);
		}
		{
			let t33 = x0 + splat64(48u64);
			let t34 = lda_u8(t33, t31);
			let t35: R<1> = R([vceqq_u32(t34[0], t0[0])]);
			let mut t36 = Z1;
			let t37: R<1> = R([vandq_u32(t31[0], t35[0])]);
			let t38: R<1> = R([vbicq_u32(t31[0], t35[0])]);
			{
				let t39 = splat(1u32);
				t36 = R([vbslq_u32(t37[0], t39[0], t36[0])]);
			}
			{
				t36 = R([vbslq_u32(t38[0], t0[0], t36[0])]);
			}
			t29 = R([vbslq_u32(t31[0], t36[0], t29[0])]);
		}
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `pl_fold`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if268a358825c17a2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x36] = [Z1; 16];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x31, mut x32, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z2; 13];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(1704u32))]);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(16 * r))));
	} else {
		let mut t2 = Z1;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	let t9 = Z1;
	let t10 = words1(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12: R<1> = R([vaddq_u32(x6[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18: R<1> = R([vaddq_u32(x6[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21: R<1> = R([vaddq_u32(x6[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23: R<1> = R([vceqq_u32(x8[0], t9[0])]);
	let t24: R<1> = R([vbicq_u32(live[0], t23[0])]);
	let mut t25: R<1> = t23;
	if any(&t24) {
		let t26: R<1> = R([vmulq_u32(t11[0], x9[0])]);
		let t27 = splat(2592u32);
		let t28: R<1> = R([vaddq_u32(t27[0], t26[0])]);
		let t29 = splat(12u32);
		let t30: R<1> = R([vaddq_u32(t28[0], t29[0])]);
		let t31 = ix_on(t24, t30);
		let t32 = ld_u32(x1 as *const u8, t31, 1);
		let t33: R<1> = R([vcneq_u32(t32[0], t9[0])]);
		t25 = R([vbslq_u32(t24[0], t33[0], t25[0])]);
	}
	let t34: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		live = R([vbicq_u32(live[0], t34[0])]);
	}
	if any(&live) {
		let t35 = iota(x4);
		let t36 = i0f93c12ee5728394(l, lid0, live, x0, x1, x2, x3, t35, x6);
		let t37 = i7891e1f8175390e0(l, lid0, live, x3, x5, 0u32);
		x12 = ne64(t37, splat64(0u64));
		x13 = i7891e1f8175390e0(l, lid0, live, x3, x5, 1u32);
		x14 = splat64(0u64);
		let t38 = splat(48u32);
		x15 = R([vaddq_u32(x6[0], t38[0])]);
		x16 = 0u32;
		let mut t39 = live;
		loop {
			let t40 = splat(x16);
			let t41: R<1> = R([vcltq_u32(t40[0], x10[0])]);
			let t42 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
			let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
			t39 = R([vandq_u32(t39[0], t43[0])]);
			if !any(&t39) { break; }
			let t44: R<2>;
			let t45 = bits(&t39);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t47 = [0u32; 32];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t46[j], x16);
					let t50: u64 = t49;
					t47[j] = t50 as u32;
					t47[16 + j] = (t50 >> 32) as u32;
				}
				t44 = core::mem::transmute::<[u32; 32], R<2>>(t47);
			} else {
				t44 = i7891e1f8175390e0(l, lid0, t39, x3, x5, x16);
			}
			x17 = t44;
			let t51 = splat(680u32);
			let t52: R<1> = R([vaddq_u32(x5[0], t51[0])]);
			let t53 = splat(4u32.wrapping_mul(x16));
			let t54: R<1> = R([vaddq_u32(t52[0], t53[0])]);
			let t55 = ix_on(t39, t54);
			let t56 = ld_u32(x3 as *const u8, t55, 1);
			x18 = cat_w(lo(t56), Z1);
			let t57 = lt64(splat64(0u64), x17);
			let t58: R<1> = R([vandq_u32(t39[0], t57[0])]);
			if any(&t58) {
				let t59 = x17 + x18;
				let t60: R<2>;
				let t61 = bits(&t58);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
					let t63 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
					let mut t64 = [0u32; 32];
					let mut t65 = t61;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t62[16 + j] as u64) << 32 | t62[j] as u64, (t63[16 + j] as u64) << 32 | t63[j] as u64);
						let t67: u64 = t66;
						t64[j] = t67 as u32;
						t64[16 + j] = (t67 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 32], R<2>>(t64);
				} else {
					t60 = ifb0ed58d024ed8fa(l, lid0, t58, x14, t59);
				}
				x14 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t60[r], x14[r])));
				let t68: R<1> = R([vaddq_u32(x15[0], t11[0])]);
				let t69 = ix_on(t58, t68);
				let t70 = ld_u32(x1 as *const u8, t69, 1);
				x19 = sx64(t70);
				let t71: R<1> = R([vaddq_u32(x15[0], t14[0])]);
				let t72 = ix_on(t58, t71);
				let t73 = ld_u32(x1 as *const u8, t72, 1);
				x20 = sx64(t73);
				let t74 = splat(4294967295u32);
				x21 = t74;
				x22 = 0u32;
				let mut t75 = t58;
				loop {
					let t76 = iota(0u32);
					let t77 = ix_on(t75, t76);
					let t78 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t77, 64);
					let t79 = splat(x22);
					let t80: R<1> = R([vcltq_u32(t79[0], t78[0])]);
					let t81: R<1> = R([vceqq_u32(x21[0], t74[0])]);
					let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
					t75 = R([vandq_u32(t75[0], t82[0])]);
					if !any(&t75) { break; }
					let t83 = ix_on(t75, t76);
					let t84 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t83, 64);
					let t85 = ix_on(t75, t76);
					let t86 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t85, 64);
					let t87 = splat(x22);
					x23 = iad54ee88b72cd3bc(l, lid0, t75, x0, t84, t86, t87);
					let t88 = ic7a29c5649eb8755(l, lid0, t75, x0, x23);
					let t89 = eq64(t88, x19);
					let t90: R<1> = R([vandq_u32(t75[0], t89[0])]);
					let mut t91: R<1> = t89;
					if any(&t90) {
						let t92 = i23e7bf80acfcc569(l, lid0, t90, x0, x23);
						let t93 = eq64(t92, x20);
						t91 = R([vbslq_u32(t90[0], t93[0], t91[0])]);
					}
					let t94: R<1> = R([vandq_u32(t75[0], t91[0])]);
					{
						let t95 = splat(x22);
						x21 = R([vbslq_u32(t94[0], t95[0], x21[0])]);
					}
					let t96: R<1> = R([vandq_u32(t75[0], live[0])]);
					let t97 = x22;
					x22 = x22.wrapping_add(1u32);
				}
				let t98: R<1> = R([vcneq_u32(x21[0], t74[0])]);
				let t99: R<1> = R([vandq_u32(t58[0], t98[0])]);
				if any(&t99) {
					let t100: R<2>;
					let t101 = bits(&t99);
					if t101.count_ones() <= 2 {
						let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t103 = [0u32; 32];
						let mut t104 = t101;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t102[j], x16.wrapping_add(1u32));
							let t106: u64 = t105;
							t103[j] = t106 as u32;
							t103[16 + j] = (t106 >> 32) as u32;
						}
						t100 = core::mem::transmute::<[u32; 32], R<2>>(t103);
					} else {
						t100 = i7891e1f8175390e0(l, lid0, t99, x3, x5, x16.wrapping_add(1u32));
					}
					let t107: R<2>;
					let t108 = bits(&t99);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t100);
						let mut t110 = [0u32; 32];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t109[16 + j] as u64) << 32 | t109[j] as u64, 65536u64);
							let t113: u64 = t112;
							t110[j] = t113 as u32;
							t110[16 + j] = (t113 >> 32) as u32;
						}
						t107 = core::mem::transmute::<[u32; 32], R<2>>(t110);
					} else {
						let t114 = splat64(65536u64);
						t107 = i10d091c8a05d7d02(l, lid0, t99, t100, t114);
					}
					let (mut t115xl, mut t115xh, mut t115yl, mut t115yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
					vst1q_u32(t115xl.as_mut_ptr().add(0), t107[0]); vst1q_u32(t115xh.as_mut_ptr().add(0), t107[1]); vst1q_u32(t115yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t115yh.as_mut_ptr().add(0), x17[1]);
					for j in 0..16 { let q = (((t115xh[j] as u64) << 32 | t115xl[j] as u64) as u64).checked_div(((t115yh[j] as u64) << 32 | t115yl[j] as u64) as u64).unwrap_or(0) as u64; t115xl[j] = q as u32; t115xh[j] = (q >> 32) as u32; }
					let t116: R<1> = R([vld1q_u32(t115xl.as_ptr().add(0))]);
					let t117: R<1> = R([vld1q_u32(t115xh.as_ptr().add(0))]);
					let t118 = cat_w(t116, t117);
					let t119 = splat(936u32);
					let t120: R<1> = R([vaddq_u32(x5[0], t119[0])]);
					let t121 = splat(8u32);
					let t122: R<1> = R([vmulq_u32(t121[0], x21[0])]);
					let t123: R<1> = R([vaddq_u32(t120[0], t122[0])]);
					let t124 = words1(t123);
					stj_u64(t99, t118, |j| (x3 as *mut u8).add(t124[j] as usize * 1));
					let t125 = splat(28u32);
					let t126: R<1> = R([vaddq_u32(x15[0], t125[0])]);
					let t127 = ix_on(t99, t126);
					let t128 = ld_u32(x1 as *const u8, t127, 1);
					let t129 = splat(1448u32);
					let t130: R<1> = R([vaddq_u32(x5[0], t129[0])]);
					let t131 = splat(4u32);
					let t132: R<1> = R([vmulq_u32(t131[0], x21[0])]);
					let t133: R<1> = R([vaddq_u32(t130[0], t132[0])]);
					let t134 = words1(t133);
					stj_u32(t99, t128, |j| (x3 as *mut u8).add(t134[j] as usize * 1));
				}
			}
			let t135 = splat(8u32);
			let t136: R<1> = R([vaddq_u32(x15[0], t135[0])]);
			let t137 = ix_on(t39, t136);
			let t138 = ld_u32(x1 as *const u8, t137, 1);
			let t139 = splat(4u32);
			let t140: R<1> = R([vmulq_u32(t139[0], t138[0])]);
			let t141: R<1> = R([vaddq_u32(t135[0], t140[0])]);
			let t142: R<1> = R([vmulq_u32(t139[0], t141[0])]);
			x15 = R([vaddq_u32(x15[0], t142[0])]);
			let t143: R<1> = R([vandq_u32(t39[0], live[0])]);
			let t144 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		x24 = 0u32;
		let mut t145 = live;
		loop {
			let t146 = splat(1u32);
			let t147: R<1> = R([vaddq_u32(x10[0], t146[0])]);
			let t148 = splat(x24);
			let t149: R<1> = R([vcltq_u32(t148[0], t147[0])]);
			let t150 = splat(if x24 < 64u32 { u32::MAX } else { 0 });
			let t151: R<1> = R([vandq_u32(t149[0], t150[0])]);
			t145 = R([vandq_u32(t145[0], t151[0])]);
			if !any(&t145) { break; }
			let t152 = splat(424u32);
			let t153: R<1> = R([vaddq_u32(x5[0], t152[0])]);
			let t154 = splat(4u32.wrapping_mul(x24));
			let t155: R<1> = R([vaddq_u32(t153[0], t154[0])]);
			let t156 = words1(t155);
			stj_u32(t145, t9, |j| (x3 as *mut u8).add(t156[j] as usize * 1));
			let t157 = splat(680u32);
			let t158: R<1> = R([vaddq_u32(x5[0], t157[0])]);
			let t159 = splat(4u32.wrapping_mul(x24));
			let t160: R<1> = R([vaddq_u32(t158[0], t159[0])]);
			let t161 = words1(t160);
			stj_u32(t145, t9, |j| (x3 as *mut u8).add(t161[j] as usize * 1));
			let t162: R<1> = R([vandq_u32(t145[0], live[0])]);
			let t163 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t164: R<1> = R([vandq_u32(live[0], x12[0])]);
		{
			let t165: R<1> = R([x13[0]]);
			let t166 = splat(420u32);
			let t167: R<1> = R([vaddq_u32(x5[0], t166[0])]);
			let t168 = words1(t167);
			stj_u32(t164, t165, |j| (x3 as *mut u8).add(t168[j] as usize * 1));
			let t169 = splat(408u32);
			let t170: R<1> = R([vaddq_u32(x5[0], t169[0])]);
			let t171 = words1(t170);
			stj_u64(t164, x14, |j| (x3 as *mut u8).add(t171[j] as usize * 1));
		}
		let t172: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t173 = ix_on(live, t172);
		x25 = ld_u32(x3 as *const u8, t173, 1);
		x26 = t9;
		let t174: R<1> = R([vceqq_u32(x25[0], t9[0])]);
		let t175: R<1> = R([vandq_u32(live[0], t174[0])]);
		if any(&t175) {
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			let t176 = splat(4294967295u32);
			let t177: R<1> = R([vcneq_u32(x7[0], t176[0])]);
			let t178: R<1> = R([vandq_u32(t175[0], t177[0])]);
			if any(&t178) {
				let t179 = t36.as_ptr() as *const u8;
				let t180 = i7283e11475cf41d5(l, lid0, t178, x0, t179, 0u32, x7, &mut x28, &mut x29);
				let t181: R<1> = R([vcneq_u32(t180[0], t176[0])]);
				let t182: R<1> = R([vcneq_u32(x29[0], t176[0])]);
				let t183: R<1> = R([vandq_u32(t181[0], t182[0])]);
				let t184: R<1> = R([vcneq_u32(x29[0], x28[0])]);
				let t185: R<1> = R([vandq_u32(t183[0], t184[0])]);
				x27 = R([vbslq_u32(t178[0], t185[0], x27[0])]);
			}
			x30 = 0u32;
			let mut t186 = t175;
			loop {
				let t187 = iota(0u32);
				let t188 = ix_on(t186, t187);
				let t189 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t188, 64);
				let t190 = splat(x30);
				let t191: R<1> = R([vcltq_u32(t190[0], t189[0])]);
				let t192: R<1> = R([vmvnq_u32(x27[0])]);
				let t193: R<1> = R([vandq_u32(t191[0], t192[0])]);
				t186 = R([vandq_u32(t186[0], t193[0])]);
				if !any(&t186) { break; }
				let t194 = splat(x30);
				let t195: R<1> = R([vcneq_u32(t194[0], x7[0])]);
				let t196: R<1> = R([vandq_u32(t186[0], t195[0])]);
				let mut t197: R<1> = t195;
				if any(&t196) {
					let t198 = splat(x30);
					let t199 = ia276acdda163ef68(l, lid0, t196, x0, t36.as_ptr() as *const u8, 0u32, t198);
					t197 = R([vbslq_u32(t196[0], t199[0], t197[0])]);
				}
				let t200: R<1> = R([vandq_u32(t186[0], t197[0])]);
				let mut t201: R<1> = t197;
				if any(&t200) {
					let t202 = ic800f40ec6997c4b(l, lid0, t200, x0, t36.as_ptr() as *const u8, 0u32, x30);
					let t203 = lt64(splat64(0u64), t202);
					t201 = R([vbslq_u32(t200[0], t203[0], t201[0])]);
				}
				x27 = R([vbslq_u32(t186[0], t201[0], x27[0])]);
				let t204: R<1> = R([vandq_u32(t186[0], live[0])]);
				let t205 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			let t206: R<1> = R([vandq_u32(t175[0], x27[0])]);
			{
				let t207 = splat(1u32);
				x26 = R([vbslq_u32(t206[0], t207[0], x26[0])]);
			}
		}
		let t208: R<1> = R([vbicq_u32(live[0], t174[0])]);
		if any(&t208) {
			let t209 = splat(4u32);
			let t210: R<1> = R([vcneq_u32(x25[0], t209[0])]);
			let t211: R<1> = R([vandq_u32(t208[0], t210[0])]);
			if any(&t211) {
				let t212 = splat(408u32);
				let t213: R<1> = R([vaddq_u32(x5[0], t212[0])]);
				let t214 = ix_on(t211, t213);
				x31 = ld_u64(x3 as *const u8, t214, 1);
				let t215: R<1> = R([vaddq_u32(x5[0], t9[0])]);
				let t216 = ix_on(t211, t215);
				x32 = ld_u64(x3 as *const u8, t216, 1);
				let t217 = splat(420u32);
				let t218: R<1> = R([vaddq_u32(x5[0], t217[0])]);
				let t219 = ix_on(t211, t218);
				let t220 = ld_u32(x3 as *const u8, t219, 1);
				x33 = cat_w(lo(t220), Z1);
				let t221 = lt64(splat64(1u64), x33);
				let mut t222 = Z2;
				let t223: R<1> = R([vandq_u32(t211[0], t221[0])]);
				let t224: R<1> = R([vbicq_u32(t211[0], t221[0])]);
				{
					t222 = R(core::array::from_fn(|r| vbslq_u32(t223[0], x33[r], t222[r])));
				}
				{
					let t225 = splat64(1u64);
					t222 = R(core::array::from_fn(|r| vbslq_u32(t224[0], t225[r], t222[r])));
				}
				let t226: R<2>;
				let t227 = bits(&t211);
				if t227.count_ones() <= 2 {
					let t228 = core::mem::transmute::<R<2>, [u32; 32]>(x32);
					let t229 = core::mem::transmute::<R<2>, [u32; 32]>(t222);
					let mut t230 = [0u32; 32];
					let mut t231 = t227;
					while t231 != 0 {
						let j = t231.trailing_zeros() as usize;
						t231 &= t231 - 1;
						let t232 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t228[16 + j] as u64) << 32 | t228[j] as u64, (t229[16 + j] as u64) << 32 | t229[j] as u64);
						let t233: u64 = t232;
						t230[j] = t233 as u32;
						t230[16 + j] = (t233 >> 32) as u32;
					}
					t226 = core::mem::transmute::<[u32; 32], R<2>>(t230);
				} else {
					t226 = i10d091c8a05d7d02(l, lid0, t211, x32, t222);
				}
				x34 = t226;
				let t234 = lt64(splat64(1u64), x31);
				let mut t235 = Z2;
				let t236: R<1> = R([vandq_u32(t211[0], t234[0])]);
				let t237: R<1> = R([vbicq_u32(t211[0], t234[0])]);
				{
					t235 = R(core::array::from_fn(|r| vbslq_u32(t236[0], x31[r], t235[r])));
				}
				{
					let t238 = splat64(1u64);
					t235 = R(core::array::from_fn(|r| vbslq_u32(t237[0], t238[r], t235[r])));
				}
				x35 = t235;
				x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x37 = 0u32;
				let mut t239 = t211;
				loop {
					let t240 = iota(0u32);
					let t241 = ix_on(t239, t240);
					let t242 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t241, 64);
					let t243 = splat(x37);
					let t244: R<1> = R([vcltq_u32(t243[0], t242[0])]);
					t239 = R([vandq_u32(t239[0], t244[0])]);
					if !any(&t239) { break; }
					let mut t245 = Z1;
					let t246 = splat(x37);
					let t247 = ia276acdda163ef68(l, lid0, t239, x0, t36.as_ptr() as *const u8, 0u32, t246);
					let t248: R<1> = R([vmvnq_u32(t247[0])]);
					let t249: R<1> = R([vandq_u32(t239[0], t248[0])]);
					if any(&t249) {
						t245 = R([vorrq_u32(t245[0], t249[0])]);
					}
					let t250: R<1> = R([vbicq_u32(vandq_u32(t239[0], live[0]), t245[0])]);
					if any(&t250) {
						let t251 = splat(152u32);
						let t252: R<1> = R([vaddq_u32(x5[0], t251[0])]);
						let t253 = splat(4u32.wrapping_mul(x37));
						let t254: R<1> = R([vaddq_u32(t252[0], t253[0])]);
						let t255 = ix_on(t250, t254);
						let t256 = ld_u32(x3 as *const u8, t255, 1);
						x38 = cat_w(lo(t256), Z1);
						x39 = ic800f40ec6997c4b(l, lid0, t250, x0, t36.as_ptr() as *const u8, 0u32, x37);
						let t257 = lt64(splat64(0u64), x38);
						let t258 = lt64(x38, x39);
						let t259: R<1> = R([vandq_u32(t257[0], t258[0])]);
						let t260: R<1> = R([vandq_u32(t250[0], t259[0])]);
						{
							let t261: R<2>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = core::mem::transmute::<R<2>, [u32; 32]>(x35);
								let t264 = core::mem::transmute::<R<2>, [u32; 32]>(x39);
								let mut t265 = [0u32; 32];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t263[16 + j] as u64) << 32 | t263[j] as u64, (t264[16 + j] as u64) << 32 | t264[j] as u64);
									let t268: u64 = t267;
									t265[j] = t268 as u32;
									t265[16 + j] = (t268 >> 32) as u32;
								}
								t261 = core::mem::transmute::<[u32; 32], R<2>>(t265);
							} else {
								t261 = i10d091c8a05d7d02(l, lid0, t260, x35, x39);
							}
							let (mut t269xl, mut t269xh, mut t269yl, mut t269yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
							vst1q_u32(t269xl.as_mut_ptr().add(0), t261[0]); vst1q_u32(t269xh.as_mut_ptr().add(0), t261[1]); vst1q_u32(t269yl.as_mut_ptr().add(0), x38[0]); vst1q_u32(t269yh.as_mut_ptr().add(0), x38[1]);
							for j in 0..16 { let q = (((t269xh[j] as u64) << 32 | t269xl[j] as u64) as u64).checked_div(((t269yh[j] as u64) << 32 | t269yl[j] as u64) as u64).unwrap_or(0) as u64; t269xl[j] = q as u32; t269xh[j] = (q >> 32) as u32; }
							let t270: R<1> = R([vld1q_u32(t269xl.as_ptr().add(0))]);
							let t271: R<1> = R([vld1q_u32(t269xh.as_ptr().add(0))]);
							let t272 = cat_w(t270, t271);
							x35 = R(core::array::from_fn(|r| vbslq_u32(t260[0], t272[r], x35[r])));
						}
						let t273 = eq64(x31, splat64(0u64));
						let t274: R<1> = R([vandq_u32(t250[0], t273[0])]);
						let mut t275: R<1> = t273;
						if any(&t274) {
							let t276 = splat(88u32);
							let t277: R<1> = R([vaddq_u32(x5[0], t276[0])]);
							let t278 = splat(x37);
							let t279: R<1> = R([vaddq_u32(t277[0], t278[0])]);
							let t280 = ix_on(t274, t279);
							let t281 = ld_u8(x3 as *const u8, t280, 1);
							let t282: R<1> = R([vcneq_u32(t281[0], t9[0])]);
							t275 = R([vbslq_u32(t274[0], t282[0], t275[0])]);
						}
						let t283 = lt64(splat64(1u64), x38);
						let mut t284 = Z2;
						let t285: R<1> = R([vandq_u32(t250[0], t283[0])]);
						let t286: R<1> = R([vbicq_u32(t250[0], t283[0])]);
						{
							t284 = R(core::array::from_fn(|r| vbslq_u32(t285[0], x38[r], t284[r])));
						}
						{
							let t287 = splat64(1u64);
							t284 = R(core::array::from_fn(|r| vbslq_u32(t286[0], t287[r], t284[r])));
						}
						let t288 = splat64(2u64) * t284;
						let t289 = ge64(x39, t288);
						let t290: R<1> = R([vandq_u32(t275[0], t289[0])]);
						let t291: R<1> = R([vandq_u32(t250[0], t290[0])]);
						{
							let t292 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x36 = R([vbslq_u32(t291[0], t292[0], x36[0])]);
						}
					}
					let t293: R<1> = R([vandq_u32(t239[0], live[0])]);
					let t294 = x37;
					x37 = x37.wrapping_add(1u32);
				}
				let t295: R<1> = R([vandq_u32(t211[0], x12[0])]);
				let mut t296: R<1> = x12;
				if any(&t295) {
					let t297 = lt64(x34, splat64(250u64));
					let t298 = ge64(x31, splat64(250u64));
					let t299: R<1> = R([vandq_u32(t297[0], t298[0])]);
					let t300: R<1> = R([vbicq_u32(t295[0], t299[0])]);
					let mut t301: R<1> = t299;
					if any(&t300) {
						let t302: R<2>;
						let t303 = bits(&t300);
						if t303.count_ones() <= 2 {
							let t304 = core::mem::transmute::<R<2>, [u32; 32]>(x34);
							let mut t305 = [0u32; 32];
							let mut t306 = t303;
							while t306 != 0 {
								let j = t306.trailing_zeros() as usize;
								t306 &= t306 - 1;
								let t307 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), 8u64, (t304[16 + j] as u64) << 32 | t304[j] as u64);
								let t308: u64 = t307;
								t305[j] = t308 as u32;
								t305[16 + j] = (t308 >> 32) as u32;
							}
							t302 = core::mem::transmute::<[u32; 32], R<2>>(t305);
						} else {
							let t309 = splat64(8u64);
							t302 = i10d091c8a05d7d02(l, lid0, t300, t309, x34);
						}
						let t310 = lt64(t302, x31);
						t301 = R([vbslq_u32(t300[0], t310[0], t301[0])]);
					}
					t296 = R([vbslq_u32(t295[0], t301[0], t296[0])]);
				}
				let t311: R<1> = R([vandq_u32(t211[0], t296[0])]);
				{
					let t312 = splat(2u32);
					x26 = R([vbslq_u32(t311[0], t312[0], x26[0])]);
				}
				let t313: R<1> = R([vbicq_u32(t211[0], t296[0])]);
				{
					let t314 = ge64(x35, splat64(250u64));
					let t315: R<1> = R([vorrq_u32(t314[0], x36[0])]);
					let t316: R<1> = R([vandq_u32(t313[0], t315[0])]);
					{
						let t317 = splat(1u32);
						x26 = R([vbslq_u32(t316[0], t317[0], x26[0])]);
					}
				}
			}
		}
		let t318: R<1> = R([vaddq_u32(x5[0], t7[0])]);
		let t319 = words1(t318);
		stj_u32(live, x26, |j| (x3 as *mut u8).add(t319[j] as usize * 1));
	}
}

/// `phase_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if27881de5437507b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, arg5: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x3.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x10: [R<1>; 16] = [Z1; 16];
	let mut x12 = [0u8; 24];
	let mut x13 = [0u8; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x17_48: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x20] = [Z1; 4];
	let mut live = k;
	if !any(&live) { return; }
	x6 = icc6aaa53443cdadb(l, lid0, live, x0);
	x7 = i31094903b6b44f74(l, lid0, live, x1);
	x8 = ibb398414e703c345(l, lid0, live, x1);
	x9 = x7.wrapping_sub(x8);
	x11 = 0u32;
	loop {
		if !(x11 < x6) { break; }
		let t0: u32;
		if (((((a0.wrapping_add((((32u32).wrapping_add(x11)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 65540u32;
		}
		let t1 = x11 as usize;
		let t2 = splat(t0);
		x10[t1] = R([vbslq_u32(live[0], t2[0], x10[t1][0])]);
		let t3 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	if any(&live) { core::ptr::write_bytes((x12.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x12.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(8u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(4u32);
	if any(&live) { core::ptr::write_bytes((x13.as_mut_ptr() as *const u8) as *mut u8, 0, 8); }
	((x13.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32);
	let t4 = (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32;
	x14 = icd345cb3451b7fbe(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t4, x8);
	x15 = i0fdfb96c5c9fe228(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 6u32, 0u32, x7);
	x16 = i0fdfb96c5c9fe228(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 2u32, 0u32, x9);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vceqq_u32(x14[0], t5[0])]);
	let t7: R<1> = R([vceqq_u32(x15[0], t5[0])]);
	let t8: R<1> = R([vorrq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vceqq_u32(x16[0], t5[0])]);
	let t10: R<1> = R([vorrq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		if ((a1) != (4294967295u32)) {
			let t12 = iccf92246b536d40a(l, lid0, live, a2, a1);
			x17_48 = (t12.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			let t13 = i23fa898e87babca6(l, lid0, live, a2, a1);
			ic7a97ec65ebd02c0(l, lid0, live, x2, x14, a1, (t13.wrapping_add(336usize) as *const u64).read_unaligned() as u32, x17_48);
		}
		let t14 = i7e18a80d14e51ea7(l, lid0, live, x0);
		let t15 = i7b338fba2b1669bf(l, lid0, live, x2, arg5, 1u32, x14, (t14.as_ptr() as *const u32).read_unaligned(), 1i32 != 0);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vbicq_u32(live[0], t16[0])]);
		let mut t18: R<1> = t16;
		if any(&t17) {
			let t19 = i7b338fba2b1669bf(l, lid0, t17, x2, arg5, 1u32, x15, 0u32, 0i32 != 0);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
		}
		let t21: R<1> = R([vbicq_u32(live[0], t18[0])]);
		let mut t22: R<1> = t18;
		if any(&t21) {
			let t23 = i7b338fba2b1669bf(l, lid0, t21, x2, arg5, 1u32, x16, 0u32, 0i32 != 0);
			let t24: R<1> = R([vmvnq_u32(t23[0])]);
			t22 = R([vbslq_u32(t21[0], t24[0], t22[0])]);
		}
		let t25: R<1> = R([vandq_u32(live[0], t22[0])]);
		{
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			x18 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
			let mut t26 = splat(if !x18 { u32::MAX } else { 0 });
			if (!(x18)) {
				let t27 = splat(x8);
				let t28 = i02d7e72dc89d77a3(l, lid0, live, x2, arg5, 1u32, x14, t27);
				t26 = R([vmvnq_u32(t28[0])]);
			}
			let t29: R<1> = R([vbicq_u32(live[0], t26[0])]);
			let mut t30: R<1> = t26;
			if any(&t29) {
				let t31 = splat(x9);
				let t32 = i02d7e72dc89d77a3(l, lid0, t29, x2, arg5, 1u32, x16, t31);
				let t33: R<1> = R([vmvnq_u32(t32[0])]);
				t30 = R([vbslq_u32(t29[0], t33[0], t30[0])]);
			}
			let t34: R<1> = R([vandq_u32(live[0], t30[0])]);
			{
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			if any(&live) {
				(x2.wrapping_add(320usize) as *mut u64).write_unaligned(240u64);
				(x2.wrapping_add(328usize) as *mut u32).write_unaligned(811155788u32);
				(x2.wrapping_add(332usize) as *mut u32).write_unaligned(1u32);
				let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
				let t36 = bits(&live);
				if t36 != 0 { let j = 31 - t36.leading_zeros() as usize; (x2.wrapping_add(336usize) as *mut u64).write_unaligned((t35[j] as usize).wrapping_mul(1) as u64); }
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let t38 = bits(&live);
				if t38 != 0 { let j = 31 - t38.leading_zeros() as usize; (x2.wrapping_add(344usize) as *mut u64).write_unaligned((t37[j] as usize).wrapping_mul(1) as u64); }
				let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
				let t40 = bits(&live);
				if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; (x2.wrapping_add(352usize) as *mut u64).write_unaligned((t39[j] as usize).wrapping_mul(1) as u64); }
				x19 = 360u32;
				loop {
					if !(x19 < 432u32) { break; }
					(x2.wrapping_add((x19 as u64) as usize) as *mut u32).write_unaligned(0u32);
					x19 = x19.wrapping_add(4u32);
				}
				if x18 {
					x20 = i9245b2e305742275(l, lid0, live, x0, x2, x8, arg5);
					let t41: R<1> = R([vceqq_u32(x20[0], t5[0])]);
					let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
					{
						live = R([vbicq_u32(live[0], t42[0])]);
					}
					if any(&live) {
						let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let t44 = bits(&live);
						if t44 != 0 { let j = 31 - t44.leading_zeros() as usize; (x2.wrapping_add(392usize) as *mut u64).write_unaligned((t43[j] as usize).wrapping_mul(1) as u64); }
					}
				}
				if any(&live) {
					let t45 = i13d2d51d43a9d28e(l, lid0, live, arg5, x4, a3 as u64);
				}
			}
		}
	}
}

/// `layer_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if298084b9426c423(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = x0.wrapping_add((x0.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x2 = (x0.wrapping_add(444usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(392usize) as *const u64).read_unaligned() == 0u64;
	}
	if t0 {
		res = i33913ec16f0e851f(l, lid0, live, x1);
		return res;
	}
	let t1 = ie713fe6cb41d6eb5(l, lid0, live, x1);
	let t2: u32;
	if ((x2) == (2u32)) {
		t2 = 4u32;
	} else {
		t2 = 4u32;
	}
	res = t1.wrapping_add((x0.wrapping_add((x0.wrapping_add(392usize) as *const u64).read_unaligned() as usize).wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned());
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2b148b56e0cd067(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = i1949ce74b563d1ed(l, lid0, live, x0, x1, 3u32);
	x4 = i232915115eac4db6(l, lid0, live, x0, x1, 4u32, x2.wrapping_shr(7u32 as u32));
	let t0 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, x4, (x2 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32)).wrapping_mul(x3), 8u32);
	let t1 = i23d466352d98c3fc(l, lid0, live, x3);
	res = t0 & t1;
	return res;
}

/// `enc_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2bb1c37882e3a77(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `enc_forms`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2c422ceed10c308(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 192);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t5, 192);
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
			let t13 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t12, 192);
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
				t14 = if2634ec365ca9988(l, lid0, t11, x1, t13, x2);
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
		let t30 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t29, 192);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t31, 192);
		let t33: R<1> = R([vaddq_u32(t30[0], t32[0])]);
		let t34: R<1> = R([vcgeq_u32(x2[0], t33[0])]);
		let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
		let mut t36: R<1> = t34;
		if any(&t35) {
			let t37 = ix_on(t35, t0);
			let t38 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t37, 192);
			let t39: R<1> = R([vsubq_u32(x2[0], t38[0])]);
			let t40 = ix_on(t35, t0);
			let t41 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t40, 192);
			let t42: R<1> = R([vsubq_u32(t39[0], t41[0])]);
			let t43 = ix_on(t35, t0);
			let t44 = ld_u32(x0b.wrapping_add(76u64 as usize) as *const u8, t43, 192);
			let t45: R<1> = R([vcgeq_u32(t42[0], t44[0])]);
			t36 = R([vbslq_u32(t35[0], t45[0], t36[0])]);
		}
		let t46: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t47 = Z1;
			res = R([vbslq_u32(t46[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], t46[0])]);
		}
		if any(&live) {
			let t48 = splat(1u32);
			res = R([vbslq_u32(live[0], t48[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2f2803e12d54078(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i59910934b130bc4e(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], t0[0])]);
	let t3 = splat(336u32);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `merge_encsum_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2feb1099515fe2a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11 = id6527c2488aacb83(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = id47e4bae4f3c2c62(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i82108b1895bf7a76(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `xt_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if30408cf27e725f7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<1>, x5b: *const u8, x5i: u32) -> [[u8; 120]; 16] {
	let mut live = k;
	let mut res: [[u8; 120]; 16] = [[0u8; 120]; 16];
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat64(x1 as usize as u64);
	let t2 = splat64(x3 as usize as u64);
	let t3 = splat(4294967295u32);
	let t4 = Z1;
	let t5 = ib6a06f86d1c997e7(l, lid0, live, t0, t1, x2, t2, x4, x5b, x5i, t3, t3, t4, t4, t4, t3);
	for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `sk_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if322c36acae7367f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(32u32);
	let t1: R<1> = R([vmulq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vcltq_u32(x1[0], t0[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], t0[0], t3[0])]);
	}
	let t6: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t7 = splat(1u32);
	res = R([vsubq_u32(t6[0], t7[0])]);
	return res;
}

/// `rel_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if34c62a603e7e2dc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iae1f517d99912b43(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

/// `wave_filter_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if352d85262c0d3d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `merge_seal_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if35e1a0d8dddc37a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_pscan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if382b2afcdb58f9f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11_0, mut x11_4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	x6 = i31094903b6b44f74(l, lid0, splat(u32::MAX), x0);
	let t0 = Z1;
	x7 = t0;
	x8 = 0u32;
	loop {
		if !(x8 < x6) { break; }
		x9 = x2.wrapping_add(x8);
		let t1 = iota(x9);
		let t2 = splat(x6);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let t6: R<1>;
			if (4u32) == 4u32 && ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(16 * r))));
			} else {
				let mut t8 = Z1;
				if ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t12 = ix_on(t3, t11);
					t8 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x10 = t4;
		let t13 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t14 = iota(0u32);
		x11_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x11_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x9) as u64 + 15) <= u32::MAX as u64 && ((x9) as u64) >= ((x6) as u64)) {
		} else if ((x9) as u64 + 15) < ((x6) as u64) {
			let t15: R<1> = R([vcneq_u32(x10[0], t0[0])]);
			{
				let t16: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
				let t17 = splat(4u32);
				let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
				let t19 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
				let t20: R<1> = R([vaddq_u32(t19[0], t18[0])]);
				let t21 = words1(t20);
				stj_u32(t15, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t21[j] as usize * 1));
			}
			let t22: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
			let t23: R<1> = R([vaddq_u32(t22[0], x10[0])]);
			let t24 = splat(1u32);
			let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t27 = words1(t26);
			stjf_u32(t25, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
		} else {
			let t28 = splat(x6);
			let t29: R<1> = R([vcltq_u32(t1[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
			{
				let t31: R<1> = R([vcneq_u32(x10[0], t0[0])]);
				let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
				{
					let t33: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
					let t34 = splat(4u32);
					let t35: R<1> = R([vmulq_u32(t34[0], t33[0])]);
					let t36 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
					let t37: R<1> = R([vaddq_u32(t36[0], t35[0])]);
					let t38 = words1(t37);
					stj_u32(t32, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t38[j] as usize * 1));
				}
				let t39: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
				let t40: R<1> = R([vaddq_u32(t39[0], x10[0])]);
				let t41 = splat(1u32);
				let t42: R<1> = R([vsubq_u32(t40[0], t41[0])]);
				let t43: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
				let t44 = words1(t43);
				stj_u32(t30, t42, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t44[j] as usize * 1));
			}
		}
		x7 = R([vaddq_u32(x7[0], x11_4[0])]);
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 15))) {
		return;
	} else {
		let t45 = iota(x2);
		let t46: R<1> = R([vcneq_u32(t45[0], t0[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		{
			live = R([vbicq_u32(live[0], t47[0])]);
		}
		if any(&live) {
			let t48 = splat(4u32);
			let t49: R<1> = R([vmulq_u32(t48[0], x7[0])]);
			let t50 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
			let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
			let t52 = splat(x6);
			let t53 = words1(t51);
			stj_u32(live, t52, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t53[j] as usize * 1));
			let t54 = bits(&live);
			if t54 != 0 {
			    let j = 31 - t54.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(20usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x7)[j]);
			}
			let t55: R<1>;
			let t56 = bits(&live);
			let mut t57 = [0u32; 16];
			let mut t58 = t56;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = ib8f6ffb1bfcd4b89(l, lid0, splat(u32::MAX), x1);
				t57[j] = t59;
			}
			t55 = core::mem::transmute::<[u32; 16], R<1>>(t57);
			let t60 = i02d7e72dc89d77a3(l, lid0, live, x1, arg5, 1u32, t55, x7);
		}
	}
}


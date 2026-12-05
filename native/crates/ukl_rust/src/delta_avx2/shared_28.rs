//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d9ac6d1417fc9cf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x36 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x33, mut x34, mut x35, mut x37, mut x38] = [Z1; 14];
	let mut x29 = Z2;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16: R<1> = R([vshlq_u32(t15[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x19 = iaab80d2482503645(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z1;
			let t22 = i5eb6b67aede8ef98(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			let t26 = splat(x17);
			x20 = if5c1a8d9aa4812fb(l, lid0, live, t25, t24, t26);
			x21 = (x16.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t30 = ie9b6294900e29a40(l, lid0, live, arg1, t27, t28, 5u32, x18, 2u32, t29);
			let t31 = splat64(x15 as usize as u64);
			let t32 = splat(2u32);
			let t33 = i5eb6b67aede8ef98(l, lid0, live, t31, t0, t32);
			let t34 = ix_on(live, t33);
			x23 = ld_u32(x15 as *const u8, t34, 1);
			let t35 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x17);
			let t36 = splat(4294967295u32);
			x24 = R([vcneq_u32(t35[0], t36[0])]);
			x25 = i3c9670dfa41a49a7(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t37 = i10a0ae737ff1b0db(l, lid0, live, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25);
			let t38 = splat(x21);
			x26 = R([vandq_u32(t37[0], t38[0])]);
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x28 = 0u32;
			let mut t39 = live;
			let mut t40 = Z1;
			loop {
				let t41 = splat(if x28 <= x21 { u32::MAX } else { 0 });
				t39 = R([vandq_u32(vbicq_u32(t39[0], t40[0]), t41[0])]);
				if !any(&t39) { break; }
				let t42 = splat(16u32);
				let t43: R<1> = R([vmulq_u32(t42[0], x26[0])]);
				let t44: R<1> = R([t43[0]]);
				let t45 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t44, Z1);
				x29 = cat_w(lo(t45), hi(t45));
				let t46 = addrs_w(x29, t39);
				let t47: R<1>;
				let t48 = bits(&t39);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
					let mut t50 = [0u32; 8];
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8);
						t50[j] = t52;
					}
					t47 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t47 = i37864869d0862691(l, lid0, t39, x29);
				}
				x30 = t47;
				let t53: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t54: R<1> = R([vandq_u32(t39[0], t53[0])]);
				{
					let t55 = iota(x10.wrapping_add(1u32));
					let t56 = ifa235788f3a6c942(l, lid0, t54, x29, t21, t55);
					x30 = R([vbslq_u32(t54[0], t56[0], x30[0])]);
				}
				let t57: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t58: R<1> = R([vandq_u32(t39[0], t57[0])]);
				if any(&t58) {
					let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x27 = R([vbslq_u32(t58[0], t59[0], x27[0])]);
					let t60: R<1>;
					let t61 = bits(&t58);
					if t61.count_ones() <= 2 {
						let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
						let mut t63 = [0u32; 8];
						let mut t64 = t61;
						while t64 != 0 {
							let j = t64.trailing_zeros() as usize;
							t64 &= t64 - 1;
							let t65 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t62[j]);
							t63[j] = t65;
						}
						t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
					} else {
						t60 = ibd061457d81b382a(l, lid0, t58, x16, x26);
					}
					x31 = t60;
					x32 = 0u32;
					let mut t66 = t58;
					loop {
						let t67: R<1>;
						let t68 = bits(&t66);
						if t68.count_ones() <= 2 {
							let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let mut t70 = [0u32; 8];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t69[j]);
								t70[j] = t72;
							}
							t67 = core::mem::transmute::<[u32; 8], R<1>>(t70);
						} else {
							let t73 = splat64(x11 as usize as u64);
							t67 = i6b371e870e33c626(l, lid0, t66, t73, x20);
						}
						let t74 = splat(x32);
						let t75: R<1> = R([vcltq_u32(t74[0], t67[0])]);
						t66 = R([vandq_u32(t66[0], t75[0])]);
						if !any(&t66) { break; }
						let t76 = i23165820efd882c8(l, lid0, t66, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x32);
						let t77 = splat(8u32.wrapping_mul(x32));
						let t78: R<1> = R([vaddq_u32(x31[0], t77[0])]);
						let t79 = words1(t78);
						stj_u64(t66, t76, |j| (x16 as *mut u8).add(t79[j] as usize * 1));
						let t80: R<1> = R([vandq_u32(t66[0], live[0])]);
						let t81 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					t40 = R([vorrq_u32(t40[0], t58[0])]);
				}
				let t82: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				if any(&t82) {
					let t83 = splat(1u32);
					let t84: R<1> = R([vsubq_u32(x30[0], t83[0])]);
					let t85 = i37290ccb20a28427(l, lid0, t82, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25, t84, x17, x18);
					let t86: R<1> = R([vandq_u32(t82[0], t85[0])]);
					if any(&t86) {
						t40 = R([vorrq_u32(t40[0], t86[0])]);
					}
					let t87: R<1> = R([vbicq_u32(vandq_u32(t82[0], live[0]), t40[0])]);
					if any(&t87) {
						let t88: R<1> = R([vaddq_u32(x26[0], t83[0])]);
						let t89 = splat(x21);
						let t90: R<1> = R([vandq_u32(t88[0], t89[0])]);
						x26 = R([vbslq_u32(t87[0], t90[0], x26[0])]);
					}
				}
				let t91: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				let t92 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t93: R<1> = R([vandq_u32(live[0], x24[0])]);
			{
				let t94 = splat(4u32);
				let t95: R<1> = R([vmulq_u32(t94[0], x26[0])]);
				let t96 = splat(1u32);
				let t97: R<1> = R([vaddq_u32(t95[0], t96[0])]);
				let t98: R<1> = R([vmulq_u32(t94[0], t97[0])]);
				let t99: R<1> = R([t98[0]]);
				let t100 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t99, Z1);
				let t101 = cat_w(lo(t100), hi(t100));
				let t102 = i6f740536c8e71488(l, lid0, t93, t101, x23);
				x33 = R([vbslq_u32(t93[0], x27[0], x33[0])]);
			}
			let t103: R<1> = R([vbicq_u32(live[0], x24[0])]);
			if any(&t103) {
				let t104 = splat(2147483647u32);
				x34 = R([vandq_u32(x25[0], t104[0])]);
				let t105 = splat(x18.wrapping_mul(8u32));
				let t106: R<1> = R([vaddq_u32(t105[0], x34[0])]);
				let t107: R<1>;
				let t108 = bits(&t103);
				if t108.count_ones() <= 2 {
					let t109 = core::mem::transmute::<R<1>, [u32; 8]>(t106);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t109[j]);
						t110[j] = if t112 { u32::MAX } else { 0 };
					}
					t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
				} else {
					let t113 = splat64(x14 as usize as u64);
					t107 = i34384edc517d1117(l, lid0, t103, t113, t106);
				}
				x35 = t107;
				let t114: R<1> = R([vandq_u32(t103[0], x35[0])]);
				if any(&t114) {
					let t115 = splat(4u32);
					let t116: R<1> = R([vmulq_u32(t115[0], x26[0])]);
					let t117: R<1> = R([vaddq_u32(t116[0], t32[0])]);
					let t118: R<1> = R([vmulq_u32(t115[0], t117[0])]);
					let t119 = i1a4c5116f07a9cd5(l, lid0, t114, arg0, x11, x14, t30.as_ptr(), x15, x10);
					let t120: R<1> = R([t119[0]]);
					let t121: R<1> = R([vsubq_u32(t36[0], t120[0])]);
					let t122: R<1> = R([t118[0]]);
					let t123 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t122, Z1);
					let t124 = cat_w(lo(t123), hi(t123));
					let t125 = i44b6f6fa60418a4c(l, lid0, t114, t124, t121);
				}
				let t126: R<1> = R([vmvnq_u32(x27[0])]);
				let t127: R<1> = R([vandq_u32(t103[0], t126[0])]);
				{
					let t128 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x33 = R([vbslq_u32(t127[0], t128[0], x33[0])]);
				}
				let t129: R<1> = R([vbicq_u32(t103[0], t126[0])]);
				if any(&t129) {
					let t130: R<1> = R([vandq_u32(t129[0], x35[0])]);
					let mut t131: R<1> = x35;
					if any(&t130) {
						let t132 = splat(if (t30.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						t131 = R([vbslq_u32(t130[0], t132[0], t131[0])]);
					}
					let t133: R<1> = R([vandq_u32(t129[0], t131[0])]);
					if any(&t133) {
						x37 = i011677240d182fee(l, lid0, t133, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x36.as_mut_ptr() as *const u8, 0u32);
						let t134 = splat64(arg0 as usize as u64);
						let t135 = splat64(x14 as usize as u64);
						x38 = i3af8102230ee64f8(l, lid0, t133, t134, t135, t30.as_ptr(), x34, x36.as_mut_ptr() as *const u8, 0u32, x37);
						let t136 = splat(0i32 as u32);
						let t137: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t136[0]))]);
						let t138: R<1> = R([vandq_u32(t133[0], t137[0])]);
						{
							let t139: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							x33 = R([vbslq_u32(t138[0], t139[0], x33[0])]);
						}
						let t140: R<1> = R([vbicq_u32(t133[0], t137[0])]);
						if any(&t140) {
							let t141: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							let t142: R<1> = R([vandq_u32(t140[0], t141[0])]);
							if any(&t142) {
								let t143: R<1> = R([vceqq_u32(x19[0], t36[0])]);
								let t144: R<1> = R([vbicq_u32(t142[0], t143[0])]);
								let mut t145: R<1> = t143;
								if any(&t144) {
									let t146 = ifcad37b5d6b3c46f(l, lid0, t144, arg0, x14, x16, x26, x37, x19);
									let t147: R<1> = R([vceqq_u32(t146[0], t36[0])]);
									t145 = R([vbslq_u32(t144[0], t147[0], t145[0])]);
								}
								x33 = R([vbslq_u32(t142[0], t145[0], x33[0])]);
							}
							let t148: R<1> = R([vbicq_u32(t140[0], t141[0])]);
							if any(&t148) {
								let t149 = splat(2147483648u32);
								let t150: R<1> = R([vandq_u32(x38[0], t149[0])]);
								let t151: R<1> = R([vceqq_u32(t150[0], t21[0])]);
								let t152: R<1> = R([vandq_u32(t148[0], t151[0])]);
								let mut t153: R<1> = t151;
								if any(&t152) {
									let t154: R<2>;
									let t155 = bits(&t152);
									if t155.count_ones() <= 2 {
										let t156 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
										let mut t157 = [0u32; 16];
										let mut t158 = t155;
										while t158 != 0 {
											let j = t158.trailing_zeros() as usize;
											t158 &= t158 - 1;
											let t159 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, t30.as_ptr(), t156[j]);
											let t160: u64 = t159 as usize as u64;
											t157[j] = t160 as u32;
											t157[8 + j] = (t160 >> 32) as u32;
										}
										t154 = core::mem::transmute::<[u32; 16], R<2>>(t157);
									} else {
										let t161 = splat64(arg0 as usize as u64);
										t154 = i88c3c4bed7b97d71(l, lid0, t152, t161, t30.as_ptr(), x34);
									}
									let t162 = splat(268435455u32);
									let t163: R<1> = R([vandq_u32(x38[0], t162[0])]);
									let t164 = splat(1u32);
									let t165: R<1> = R([vsubq_u32(t163[0], t164[0])]);
									let t166: R<1>;
									let t167 = bits(&t152);
									if t167.count_ones() <= 2 {
										let t168 = core::mem::transmute::<R<2>, [u32; 16]>(t154);
										let t169 = core::mem::transmute::<R<1>, [u32; 8]>(t165);
										let mut t170 = [0u32; 8];
										let mut t171 = t167;
										while t171 != 0 {
											let j = t171.trailing_zeros() as usize;
											t171 &= t171 - 1;
											let t172 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t168[8 + j] as u64) << 32 | t168[j] as u64) as usize as *const u8, t169[j]);
											t170[j] = t172 as u32;
										}
										t166 = core::mem::transmute::<[u32; 8], R<1>>(t170);
									} else {
										t166 = i1c16358baa90b734(l, lid0, t152, t154, t165);
									}
									let t173: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t166[0]), vreinterpretq_s32_u32(t136[0]))]);
									t153 = R([vbslq_u32(t152[0], t173[0], t153[0])]);
								}
								x33 = R([vbslq_u32(t148[0], t153[0], x33[0])]);
							}
						}
					}
					let t174: R<1> = R([vbicq_u32(t129[0], t131[0])]);
					if any(&t174) {
						let t175: R<1> = R([vceqq_u32(x19[0], t36[0])]);
						let t176: R<1> = R([vbicq_u32(t174[0], t175[0])]);
						let mut t177: R<1> = t175;
						if any(&t176) {
							let t178: R<1>;
							let t179 = bits(&t176);
							if t179.count_ones() <= 2 {
								let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t181 = [0u32; 8];
								let mut t182 = t179;
								while t182 != 0 {
									let j = t182.trailing_zeros() as usize;
									t182 &= t182 - 1;
									let t183 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t180[j]);
									t181[j] = t183;
								}
								t178 = core::mem::transmute::<[u32; 8], R<1>>(t181);
							} else {
								let t184 = splat64(x11 as usize as u64);
								t178 = i6b371e870e33c626(l, lid0, t176, t184, x20);
							}
							let t185 = ifcad37b5d6b3c46f(l, lid0, t176, arg0, x14, x16, x26, t178, x19);
							let t186: R<1> = R([vcneq_u32(t185[0], t36[0])]);
							let t187 = splat(0i32 as u32);
							let t188: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t187[0]))]);
							let t189: R<1> = R([vshrq_n_u32::<31>(t186[0])]);
							let t190: R<1> = R([vshrq_n_u32::<31>(t188[0])]);
							let t191: R<1> = R([vceqq_u32(t189[0], t190[0])]);
							t177 = R([vbslq_u32(t176[0], t191[0], t177[0])]);
						}
						x33 = R([vbslq_u32(t174[0], t177[0], x33[0])]);
					}
				}
			}
			let t192: R<1> = R([vmvnq_u32(x33[0])]);
			let t193: R<1> = R([vandq_u32(live[0], t192[0])]);
			{
				let t194: R<1>;
				let t195 = bits(&t193);
				if t195.count_ones() <= 2 {
					let mut t196 = [0u32; 8];
					let mut t197 = t195;
					while t197 != 0 {
						let j = t197.trailing_zeros() as usize;
						t197 &= t197 - 1;
						let t198 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t196[j] = t198;
					}
					t194 = core::mem::transmute::<[u32; 8], R<1>>(t196);
				} else {
					let t199 = splat64(x15 as usize as u64);
					t194 = i5eb6b67aede8ef98(l, lid0, t193, t199, t0, t12);
				}
				let t200 = splat(1879048191u32);
				let t201 = words1(t194);
				stj_u32(t193, t200, |j| (x15 as *mut u8).add(t201[j] as usize * 1));
			}
		}
	}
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

/// `rr_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e537d4a55a254d5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: *const u8) -> [u8; 176] {
	let mut x7 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = core::mem::transmute::<R<2>, [u32; 16]>(t0);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t1[8 + j] as u64) << 32 | t1[j] as u64) as u64 as usize as *const u8); }
	let t3 = x2 + x3;
	let t4 = core::mem::transmute::<R<2>, [u32; 16]>(t3);
	let t5 = bits(&live);
	if t5 != 0 { let j = 31 - t5.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as u64 as usize as *const u8); }
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
	let t7 = bits(&live);
	if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	((x7.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	let t8: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	let t9 = splat64(t8 as usize as u64);
	let t10 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(40usize) as usize as u64);
	ifbc44c644352c743(l, lid0, live, t9, x4, t10);
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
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

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80ebbc824f838156(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80f35e8c9bf26cd2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 32], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i08091ebc6283c1e4(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810d938260f55650(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `phase_bloom_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8112210e92a1cc94(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, arg5: *const u8) {
    let a0: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	x4 = 0u32;
	x5 = ic2fb3db72f4cba9e(l, lid0, live, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i05d2dbd38ed457a9(l, lid0, splat(u32::MAX), a0);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
		} else {
			let t7 = i05d2dbd38ed457a9(l, lid0, t0, a0);
			t2 = splat(t7);
		}
		x6 = t2;
		x7 = ifbf29e6a87ce9f48(l, lid0, t0, arg5, 1u32, 64u32, 64u32);
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x6[0])]);
		let t10 = splat(64u32);
		x8 = i54fb8c1b97ac96db(l, lid0, t0, arg5, 1u32, t9, t10);
		let t11 = splat(4294967295u32);
		let t12: R<1> = R([vceqq_u32(x7[0], t11[0])]);
		let t13: R<1> = R([vceqq_u32(x8[0], t11[0])]);
		let t14: R<1> = R([vorrq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t16) {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t18[j], t19[j], t20[j], 8u32);
				}
			} else {
				i2fda202160dbcb07(l, lid0, t16, x1, x7, x8, x6, 8u32);
			}
			let t22: R<1>;
			let t23 = bits(&t16);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i9868e50c257ca2a9(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
					t24[j] = t26;
				}
				t22 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				let t27 = i9868e50c257ca2a9(l, lid0, t16, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
				t22 = splat(t27);
			}
			let t28: R<1> = R([vmulq_u32(t8[0], t22[0])]);
			let t29 = splat(400u32);
			let t30: R<1> = R([vaddq_u32(t29[0], t28[0])]);
			let t31 = cat_w(lo(x7), Z1);
			let t32 = words1(t30);
			stj_u64(t16, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
		}
		let t33: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t34 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
}

/// `cache_is_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811c2976aac694ba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = iedeb92724043aa38(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `merge_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8121c0e569c48492(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6399917cc34b4fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6399917cc34b4fba(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_memo_counts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8127d746dd807508(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x4) >= (64u32)) {
		return;
	}
	x6 = 0u32;
	't0: loop {
		if !(x6 < x3) { break; }
		't1: {
			let t2 = ida1ddee9d697f8f3(l, lid0, live, x1, x6, 3u32);
			x7 = (x1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned();
			let t3 = ida1ddee9d697f8f3(l, lid0, live, x1, x6, 0u32);
			x8 = (x1.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned();
			let mut t4: bool = x7.wrapping_shr(28u32 as u32) != x5;
			if !t4 {
				t4 = x8 == 4294967295u32;
			}
			if t4 {
				break 't1;
			}
			x9 = 336u32.wrapping_add(1704u32.wrapping_mul(x8)).wrapping_add(4u32.wrapping_mul(x4));
			x10 = (x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *const u32).read_unaligned();
			let t5: u32;
			if ((x10) == (4294967295u32)) {
				t5 = x10;
			} else {
				t5 = x10.wrapping_add(1u32);
			}
			(x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *mut u32).write_unaligned(t5);
			let t6 = i72c8acca3779576b(l, lid0, live, x0, x1, x6, x4);
			if !(t6) {
				x11 = ((x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_add((x7 & 268435455u32) as u64);
				let t7: u32;
				if ((x11) > (4294967295u64)) {
					t7 = 4294967295u32;
				} else {
					t7 = x11 as u32;
				}
				(x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *mut u32).write_unaligned(t7);
			}
		}
		let t8 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `entry_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i812924939c0dbe85(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x1) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814a10425bec4c3e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x5 = (x3 as *const u64).read_unaligned().wrapping_shr((x4 as u64) as u32);
	let mut t0: bool = x4 != 0u32;
	if t0 {
		t0 = x4.wrapping_add(x2.wrapping_mul(8u32)) > 64u32;
	}
	let t1: u64;
	if t0 {
		t1 = x5 | (x3.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned().wrapping_shl((64u32.wrapping_sub(x4) as u64) as u32);
	} else {
		t1 = x5;
	}
	res = t1;
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i815e5bf706f34dcf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 32], x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i80f35e8c9bf26cd2(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = i520bea07eedeb4b5(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `enc_slope`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8173a8c2b63de0e2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x3_0, mut x3_8] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(0i64 as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = i26eb9fbcfa37d8df(l, lid0, live, x1);
		let t5 = i26eb9fbcfa37d8df(l, lid0, live, x0);
		let t6 = iea16b1e97f0ac810(l, lid0, live, t4.as_ptr() as *const u8, 0u32, t5.as_ptr() as *const u8, 0u32);
		let t7 = iota(0u32);
		let t8 = ix_on(live, t7);
		x3_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t8, 16);
		let t9 = ix_on(live, t7);
		x3_8 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 16);
		x4 = lt64s(x3_8, splat64(0i64 as u64));
		let t10 = i0c3af27f6c67a55e(l, lid0, live, 0i64);
		let mut t11 = [[0u8; 16]; 8];
		let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
		let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
		for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
		let t14 = i434faa4ceb7b98e4(l, lid0, live, t10.as_ptr(), t11.as_ptr() as *const u8, 0u32);
		let mut t15 = [[0u8; 16]; 8];
		let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
		let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
		for j in 0..8 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[8 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		let t18 = i927d5541c11323ba(l, lid0, live, x4, t14.as_ptr() as *const u8, 0u32, t15.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t7);
		x3_0 = ld_u64((t18.as_ptr() as *const u8) as *const u8, t19, 16);
		let t20 = ix_on(live, t7);
		x3_8 = ld_u64((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 16);
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(x2[0], t21[0])]);
		x5 = cat_w(lo(t22), Z1);
		x6 = shl64(x3_0, 16u64 as u32);
		x7 = shr64(x3_0, 48u64 as u32);
		let (mut t23xl, mut t23xh, mut t23yl, mut t23yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t23xl.as_mut_ptr().add(0), x7[0]); vst1q_u32(t23xh.as_mut_ptr().add(0), x7[1]); vst1q_u32(t23yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t23yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t23xh[j] as u64) << 32 | t23xl[j] as u64) as u64).checked_rem(((t23yh[j] as u64) << 32 | t23yl[j] as u64) as u64).unwrap_or(0) as u64; t23xl[j] = q as u32; t23xh[j] = (q >> 32) as u32; }
		let t24: R<1> = R([vld1q_u32(t23xl.as_ptr().add(0))]);
		let t25: R<1> = R([vld1q_u32(t23xh.as_ptr().add(0))]);
		x8 = cat_w(t24, t25);
		let t26 = shl64(x8, 32u64 as u32);
		let t27 = shr64(x6, 32u64 as u32);
		x9 = t26 | t27;
		let (mut t28xl, mut t28xh, mut t28yl, mut t28yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t28xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t28xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t28yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t28yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t28xh[j] as u64) << 32 | t28xl[j] as u64) as u64).checked_div(((t28yh[j] as u64) << 32 | t28yl[j] as u64) as u64).unwrap_or(0) as u64; t28xl[j] = q as u32; t28xh[j] = (q >> 32) as u32; }
		let t29: R<1> = R([vld1q_u32(t28xl.as_ptr().add(0))]);
		let t30: R<1> = R([vld1q_u32(t28xh.as_ptr().add(0))]);
		x10 = cat_w(t29, t30);
		let (mut t31xl, mut t31xh, mut t31yl, mut t31yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t31xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t31xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t31yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t31yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t31xh[j] as u64) << 32 | t31xl[j] as u64) as u64).checked_rem(((t31yh[j] as u64) << 32 | t31yl[j] as u64) as u64).unwrap_or(0) as u64; t31xl[j] = q as u32; t31xh[j] = (q >> 32) as u32; }
		let t32: R<1> = R([vld1q_u32(t31xl.as_ptr().add(0))]);
		let t33: R<1> = R([vld1q_u32(t31xh.as_ptr().add(0))]);
		x8 = cat_w(t32, t33);
		let t34 = shl64(x8, 32u64 as u32);
		let t35 = splat(4294967295u32);
		let t36: R<1> = R([vandq_u32(x6[0], t35[0])]);
		x9 = t34 | cat_w(t36, Z1);
		let t37 = shl64(x10, 32u64 as u32);
		let (mut t38xl, mut t38xh, mut t38yl, mut t38yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t38xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t38xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t38yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t38yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t38xh[j] as u64) << 32 | t38xl[j] as u64) as u64).checked_div(((t38yh[j] as u64) << 32 | t38yl[j] as u64) as u64).unwrap_or(0) as u64; t38xl[j] = q as u32; t38xh[j] = (q >> 32) as u32; }
		let t39: R<1> = R([vld1q_u32(t38xl.as_ptr().add(0))]);
		let t40: R<1> = R([vld1q_u32(t38xh.as_ptr().add(0))]);
		let t41 = cat_w(t39, t40);
		x11 = t37 | t41;
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], x4[0])]);
		{
			let t45 = splat64(0u64) - x11;
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		{
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], x11[r], t42[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_runs_shape_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8173ce7b6f0c2fdd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `row_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i819528f556838ca1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
		let t4 = ie6dfbb56dc12d7be(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i4dd560d257a0a1c8(l, lid0, t0, x0b, x0i, x3, t5);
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

/// `po_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81c36b6e394ba550(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>) -> [[u8; 48]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4 = [[0u8; 48]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x15] = [Z1; 9];
	let [mut x10, mut x14, mut x16, mut x17] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 48));
	let t3 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t3[j] as usize * 48));
	let t4 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t4[j] as usize * 48));
	let t5 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t5[j] as usize * 48));
	let t6 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t6[j] as usize * 48));
	let t7 = Z1;
	let t8 = words1(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t8[j] as usize * 48));
	let t9 = words1(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t9[j] as usize * 48));
	x5 = ic27d4607e2807d12(l, lid0, live, x0, x1b, x1i, x2);
	x8 = i077cabb9e89bb899(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x6);
	let t10 = iota(x1i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t11, 64);
	let t13 = ix_on(live, t10);
	let t14 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t13, 64);
	let t15 = splat(1448u32);
	let t16: R<1> = R([vaddq_u32(t14[0], t15[0])]);
	let t17 = splat(4u32);
	let t18: R<1> = R([vmulq_u32(t17[0], x2[0])]);
	let t19: R<1> = R([vaddq_u32(t16[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t12 + cat_w(t20, Z1);
	let t22 = lda_u32(t21, live);
	x9 = R([vceqq_u32(t22[0], x8[0])]);
	let t23 = ix_on(live, t10);
	let t24 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t23, 64);
	let t25 = ix_on(live, t10);
	let t26 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
	let t27 = splat(936u32);
	let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
	let t29 = splat(8u32);
	let t30: R<1> = R([vmulq_u32(t29[0], x2[0])]);
	let t31: R<1> = R([vaddq_u32(t28[0], t30[0])]);
	let t32: R<1> = R([t31[0]]);
	let t33 = t24 + cat_w(t32, Z1);
	x10 = lda_u64(t33, live);
	let t34 = i4101e55c92d2002a(l, lid0, live, x0, x1b, x1i, x2);
	let t35: R<1> = R([vmvnq_u32(t34[0])]);
	let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
	let mut t37: R<1> = t35;
	if any(&t36) {
		let t38 = ix_on(t36, t10);
		let t39 = ld_u64(x1b as *const u8, t38, 64);
		let t40 = i5b65cb2bea72bf11(l, lid0, t36, x0, x1b, x1i, x2);
		let t41: R<1>;
		let t42 = bits(&t36);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i15b9cca403967a14(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64);
				t45[j] = if t47 { u32::MAX } else { 0 };
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
		} else {
			t41 = idcceaf92065c5570(l, lid0, t36, t39, t40);
		}
		t37 = R([vbslq_u32(t36[0], t41[0], t37[0])]);
	}
	let t48: R<1> = R([vandq_u32(live[0], t37[0])]);
	if any(&t48) {
		let t49 = splat(1u32);
		let t50 = words1(t1);
		stj_u32(t48, t49, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t50[j] as usize * 48));
		let mut t51 = Z2;
		let t52: R<1> = R([vandq_u32(t48[0], x9[0])]);
		let t53: R<1> = R([vbicq_u32(t48[0], x9[0])]);
		{
			let t54 = lt64(x10, splat64(65536u64));
			let mut t55 = Z2;
			let t56: R<1> = R([vandq_u32(t52[0], t54[0])]);
			let t57: R<1> = R([vbicq_u32(t52[0], t54[0])]);
			{
				t55 = R(core::array::from_fn(|r| vbslq_u32(t56[0], x10[r], t55[r])));
			}
			{
				let t58 = splat64(65536u64);
				t55 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t58[r], t55[r])));
			}
			t51 = R(core::array::from_fn(|r| vbslq_u32(t52[0], t55[r], t51[r])));
		}
		{
			let t59 = splat64(65536u64);
			t51 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t59[r], t51[r])));
		}
		let t60 = words1(t1);
		stj_u64(t48, t51, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t60[j] as usize * 48));
		let mut t61 = Z1;
		let t62: R<1> = R([vandq_u32(t48[0], x9[0])]);
		let t63: R<1> = R([vbicq_u32(t48[0], x9[0])]);
		{
			let t64 = splat(7u32);
			t61 = R([vbslq_u32(t62[0], t64[0], t61[0])]);
		}
		{
			let t65 = splat(5u32);
			t61 = R([vbslq_u32(t63[0], t65[0], t61[0])]);
		}
		let t66 = splat(128u32);
		let t67: R<1> = R([vorrq_u32(t61[0], t66[0])]);
		let t68 = words1(t1);
		stj_u32(t48, t67, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t68[j] as usize * 48));
		let t69 = ix_on(t48, t1);
		let t70 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t69, 48);
		let t71 = words1(t1);
		stj_u64(t48, t70, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t71[j] as usize * 48));
		let t72 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
		for j in 0..8 { if t72[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t48[0])]);
	}
	if any(&live) {
		let t73 = i2c82f3592de7c642(l, lid0, live, x0, x1b, x1i, x2, &mut x11, &mut x12);
		let t74 = splat(4294967295u32);
		let t75: R<1> = R([vceqq_u32(t73[0], t74[0])]);
		let t76: R<1> = R([vandq_u32(live[0], t75[0])]);
		let mut t77: R<1> = t75;
		if any(&t76) {
			let t78 = ix_on(t76, t10);
			let t79 = ld_u64(x1b as *const u8, t78, 64);
			let t80 = i8f6355b96b825c8d(l, lid0, t76, x0, x1b, x1i, x2);
			let t81 = ic27d4607e2807d12(l, lid0, t76, x0, x1b, x1i, x2);
			let t82: R<1>;
			let t83 = bits(&t76);
			if t83.count_ones() <= 2 {
				let t84 = core::mem::transmute::<R<2>, [u32; 16]>(t79);
				let t85 = core::mem::transmute::<R<2>, [u32; 16]>(t80);
				let t86 = core::mem::transmute::<R<1>, [u32; 8]>(t81);
				let mut t87 = [0u32; 8];
				let mut t88 = t83;
				while t88 != 0 {
					let j = t88.trailing_zeros() as usize;
					t88 &= t88 - 1;
					let t89 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, ((t85[8 + j] as u64) << 32 | t85[j] as u64) as i64, t86[j]);
					t87[j] = t89;
				}
				t82 = core::mem::transmute::<[u32; 8], R<1>>(t87);
			} else {
				t82 = if1a36b5535dd44a3(l, lid0, t76, t79, t80, t81);
			}
			let t90: R<1> = R([vcneq_u32(t82[0], t74[0])]);
			t77 = R([vbslq_u32(t76[0], t90[0], t77[0])]);
		}
		let t91: R<1> = R([vandq_u32(live[0], t77[0])]);
		{
			let t92 = core::mem::transmute::<R<1>, [u32; 8]>(t91);
			for j in 0..8 { if t92[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t91[0])]);
		}
		if any(&live) {
			let t93: R<1> = R([vcneq_u32(x12[0], t74[0])]);
			let mut t94 = Z1;
			let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
			let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
			{
				t94 = R([vbslq_u32(t95[0], x12[0], t94[0])]);
			}
			{
				t94 = R([vbslq_u32(t96[0], x11[0], t94[0])]);
			}
			x13 = t94;
			x14 = i1bd796c3afc4e9c0(l, lid0, live, x5, x8, &mut x7);
			let t97 = splat(1u32);
			let t98 = words1(t1);
			stj_u32(live, t97, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t98[j] as usize * 48));
			let t99: R<2>;
			let t100 = bits(&live);
			if t100.count_ones() <= 2 {
				let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
				let mut t102 = [0u32; 16];
				let mut t103 = t100;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic6f8f23f7f0abda2(l, lid0, splat(u32::MAX), a0, t101[j], 0u64, 0u32);
					t102[j] = vgetq_lane_u32::<0>(t104[0]);
					t102[8 + j] = vgetq_lane_u32::<0>(t104[1]);
				}
				t99 = core::mem::transmute::<[u32; 16], R<2>>(t102);
			} else {
				t99 = i4c23f5bc7560cfbc(l, lid0, live, a0, x13, t0, t7);
			}
			let t105 = words1(t1);
			stj_u64(live, t99, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t105[j] as usize * 48));
			let t106: R<2>;
			let t107 = bits(&live);
			if t107.count_ones() <= 2 {
				let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
				let t109 = core::mem::transmute::<R<2>, [u32; 16]>(x14);
				let t110 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t111 = [0u32; 16];
				let mut t112 = t107;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t114 = ia0044b14cb931f7a(l, lid0, a0, t108[j], (t109[8 + j] as u64) << 32 | t109[j] as u64, t110[j], t113);
					t111[j] = vgetq_lane_u32::<0>(t114[0]);
					t111[8 + j] = vgetq_lane_u32::<0>(t114[1]);
				}
				t106 = core::mem::transmute::<[u32; 16], R<2>>(t111);
			} else {
				t106 = i95fe3b9963b97dfc(l, lid0, live, a0, x13, x14, x7, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
			}
			let t115 = words1(t1);
			stj_u64(live, t106, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t115[j] as usize * 48));
			let t116 = i4101e55c92d2002a(l, lid0, live, x0, x1b, x1i, x2);
			let t117: R<1> = R([vmvnq_u32(t116[0])]);
			let t118: R<1> = R([vandq_u32(live[0], t117[0])]);
			if any(&t118) {
				let t119 = splat64(65536u64);
				let t120 = words1(t1);
				stj_u64(t118, t119, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t120[j] as usize * 48));
				let t121 = splat(5u32);
				let t122 = words1(t1);
				stj_u32(t118, t121, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t122[j] as usize * 48));
				let t123: R<1> = R([vandq_u32(t118[0], x9[0])]);
				{
					let t124 = lt64(x10, splat64(65536u64));
					let mut t125 = Z2;
					let t126: R<1> = R([vandq_u32(t123[0], t124[0])]);
					let t127: R<1> = R([vbicq_u32(t123[0], t124[0])]);
					{
						t125 = R(core::array::from_fn(|r| vbslq_u32(t126[0], x10[r], t125[r])));
					}
					{
						t125 = R(core::array::from_fn(|r| vbslq_u32(t127[0], t119[r], t125[r])));
					}
					let t128 = words1(t1);
					stj_u64(t123, t125, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t128[j] as usize * 48));
					let t129 = splat(7u32);
					let t130 = words1(t1);
					stj_u32(t123, t129, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t130[j] as usize * 48));
				}
				let t131 = ix_on(t118, t1);
				let t132 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t131, 48);
				let t133 = splat(128u32);
				let t134: R<1> = R([vorrq_u32(t132[0], t133[0])]);
				let t135 = words1(t1);
				stj_u32(t118, t134, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t135[j] as usize * 48));
				let t136 = ix_on(t118, t1);
				let t137 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t136, 48);
				let t138 = words1(t1);
				stj_u64(t118, t137, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t138[j] as usize * 48));
				let t139 = core::mem::transmute::<R<1>, [u32; 8]>(t118);
				for j in 0..8 { if t139[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t118[0])]);
			}
			if any(&live) {
				let t140 = ix_on(live, t1);
				let t141 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t140, 48);
				x16 = i41967de0898a3080(l, lid0, live, x0, x1b, x1i, x2, x13, x8, t141, &mut x15);
				let mut t142 = Z2;
				let t143: R<1> = R([vandq_u32(live[0], x9[0])]);
				let t144: R<1> = R([vbicq_u32(live[0], x9[0])]);
				{
					t142 = R(core::array::from_fn(|r| vbslq_u32(t143[0], x10[r], t142[r])));
				}
				{
					t142 = R(core::array::from_fn(|r| vbslq_u32(t144[0], x16[r], t142[r])));
				}
				let t145 = words1(t1);
				stj_u64(live, t142, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t145[j] as usize * 48));
				let mut t146 = Z1;
				let t147: R<1> = R([vandq_u32(live[0], x9[0])]);
				let t148: R<1> = R([vbicq_u32(live[0], x9[0])]);
				{
					let t149 = splat(7u32);
					t146 = R([vbslq_u32(t147[0], t149[0], t146[0])]);
				}
				{
					t146 = R([vbslq_u32(t148[0], x15[0], t146[0])]);
				}
				let t150 = words1(t1);
				stj_u32(live, t146, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t150[j] as usize * 48));
				let t151: R<1> = R([vcneq_u32(x6[0], t7[0])]);
				let t152: R<1> = R([vandq_u32(live[0], t151[0])]);
				if any(&t152) {
					let t153 = ix_on(t152, t1);
					let t154 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t153, 48);
					let t155 = lt64(splat64(65536u64), t154);
					let t156: R<1> = R([vandq_u32(t152[0], t155[0])]);
					{
						let t157 = splat64(65536u64);
						let t158 = words1(t1);
						stj_u64(t156, t157, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t158[j] as usize * 48));
					}
					let t159 = ix_on(t152, t1);
					let t160 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t159, 48);
					let t161 = splat(128u32);
					let t162: R<1> = R([vorrq_u32(t160[0], t161[0])]);
					let t163 = words1(t1);
					stj_u32(t152, t162, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t163[j] as usize * 48));
				}
				let t164 = ix_on(live, t1);
				let t165 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t164, 48);
				let t166 = words1(t1);
				stj_u64(live, t165, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t166[j] as usize * 48));
				let t167: R<1> = R([vcneq_u32(x6[0], t7[0])]);
				let mut t168 = Z2;
				let t169: R<1> = R([vandq_u32(live[0], t167[0])]);
				let t170: R<1> = R([vbicq_u32(live[0], t167[0])]);
				{
					let t171 = splat64(18446744073709551615u64);
					t168 = R(core::array::from_fn(|r| vbslq_u32(t169[0], t171[r], t168[r])));
				}
				if any(&t170) {
					let t172 = i77be88313065ee69(l, lid0, t170, x0, x1b, x1i, x2, x3, x16);
					t168 = R(core::array::from_fn(|r| vbslq_u32(t170[0], t172[r], t168[r])));
				}
				x17 = t168;
				let t173 = ne64(x17, splat64(18446744073709551615u64));
				let t174: R<1> = R([vandq_u32(live[0], t173[0])]);
				{
					let t175 = words1(t1);
					stj_u64(t174, x17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t175[j] as usize * 48));
				}
				let t176 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t176[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `sk_labels_begin`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81cd153d6211179d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `wv_compare`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8228aa2bb06dde08(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if ((x0) == (0u32)) {
		res = x1 == x2;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1 != x2;
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 < x2;
		return res;
	}
	if ((x0) == (3u32)) {
		res = x1 <= x2;
		return res;
	}
	if ((x0) == (4u32)) {
		res = x1 > x2;
		return res;
	}
	res = x1 >= x2;
	return res;
}

/// `ukl_sg_sum`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82364be371bf28a3(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ifdfcf46e126f7f02(l, lid0, live, x0);
	return res;
}

/// `semi_change_semi_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8278172e1fa3d781(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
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
	let t15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i790f786760347c58(l, lid0, arg0, arg2, 1i32 != 0, t15, t16, t17, x9, x10, arg8, arg8_x7);
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i828c124575596902(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i8026420230558169(l, lid0, live, x0, x1, x2);
	let t1 = i37ae1cf35897c937(l, lid0, live, x0, t0);
	res = i40203ab05b57a920(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `packed_perm`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82c196956b6d4d35(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 40u32, 8u32);
	x2 = x0.wrapping_add((t0 as u64) as usize);
	x3 = 0u32;
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	't1: loop {
		if !(x3 < x4) { break; }
		if (((x2.wrapping_add((((x3).wrapping_mul(200u32)) as u64) as usize).wrapping_add(0usize) as *const u32).read_unaligned()) == (x1)) {
			res = x2.wrapping_add((x3.wrapping_mul(200u32) as u64) as usize);
			return res;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 0u64 as u64 as usize as *const u8;
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i831277b73933cdc4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = addrs_w(x1, live);
	let t1 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t2 = x0 + splat64(12u64);
	let t3 = lda_u32(t2, live);
	let t4: R<1> = R([vcgeq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = addrs_w(x0, live);
		let t8 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
		let t9 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
		let t10 = t9;
		let t11 = splat(1u32);
		let t12: R<1> = R([vaddq_u32(t9[0], t11[0])]);
		sta_u32(x1, live, t12);
		let t13: R<1> = R([t10[0]]);
		let t14 = t8 + cat_w(t13, Z1);
		x3 = lda_u8(t14, live);
		let t15 = x0 + splat64(16u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(16u64 as u64 as usize));
		let t17 = ldj_u8(|j| (t16[j] as *const u8) as *const u8);
		let t18: R<1> = R([vceqzq_u32(t17[0])]);
		let t19 = splat(92u32);
		let t20: R<1> = R([vcneq_u32(x3[0], t19[0])]);
		let t21: R<1> = R([vorrq_u32(t18[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = splat(128u32);
			let t24: R<1> = R([vcltq_u32(x3[0], t23[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], t11[0], t25[0])]);
			}
			{
				let t28 = splat(224u32);
				let t29: R<1> = R([vcltq_u32(x3[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t27[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t27[0], t29[0])]);
				{
					let t33 = splat(2u32);
					t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
				}
				{
					let t34 = splat(240u32);
					let t35: R<1> = R([vcltq_u32(x3[0], t34[0])]);
					let mut t36 = Z1;
					let t37: R<1> = R([vandq_u32(t32[0], t35[0])]);
					let t38: R<1> = R([vbicq_u32(t32[0], t35[0])]);
					{
						let t39 = splat(3u32);
						t36 = R([vbslq_u32(t37[0], t39[0], t36[0])]);
					}
					{
						let t40 = splat(4u32);
						t36 = R([vbslq_u32(t38[0], t40[0], t36[0])]);
					}
					t30 = R([vbslq_u32(t32[0], t36[0], t30[0])]);
				}
				t25 = R([vbslq_u32(t27[0], t30[0], t25[0])]);
			}
			x4 = t25;
			sta_u32(x2, t22, x3);
			x5 = 1u32;
			let mut t41 = t22;
			loop {
				let t42 = splat(x5);
				let t43: R<1> = R([vcltq_u32(t42[0], x4[0])]);
				let t44: R<1> = R([vandq_u32(t41[0], t43[0])]);
				let mut t45: R<1> = t43;
				if any(&t44) {
					let t46 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
					let t47 = x0 + splat64(12u64);
					let t48: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
					let t49 = ldj_u32(|j| (t48[j] as *const u8) as *const u8);
					let t50: R<1> = R([vcltq_u32(t46[0], t49[0])]);
					t45 = R([vbslq_u32(t44[0], t50[0], t45[0])]);
				}
				t41 = R([vandq_u32(t41[0], t45[0])]);
				if !any(&t41) { break; }
				let t51 = lda_u32(x2, t41);
				let t52 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t53 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t54 = t53;
				let t55: R<1> = R([vaddq_u32(t53[0], t11[0])]);
				sta_u32(x1, t41, t55);
				let t56: R<1> = R([t54[0]]);
				let t57 = t52 + cat_w(t56, Z1);
				let t58 = lda_u8(t57, t41);
				let t59: R<1> = R([vshlq_u32(t58[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t60: R<1> = R([vorrq_u32(t51[0], t59[0])]);
				sta_u32(x2, t41, t60);
				let t61: R<1> = R([vandq_u32(t41[0], live[0])]);
				let t62 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t22[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		if any(&live) {
			let t63 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
			let t64 = x0 + splat64(12u64);
			let t65: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
			let t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
			let t67: R<1> = R([vcgeq_u32(t63[0], t66[0])]);
			let t68: R<1> = R([vandq_u32(live[0], t67[0])]);
			if any(&t68) {
				let t69: R<1>;
				let t70 = bits(&t68);
				if t70.count_ones() <= 2 {
					let t71 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t72 = [0u32; 8];
					let mut t73 = t70;
					while t73 != 0 {
						let j = t73.trailing_zeros() as usize;
						t73 &= t73 - 1;
						let t74 = i9b105ead89b217ab(l, lid0, 92u32, ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8);
						t72[j] = t74;
					}
					t69 = core::mem::transmute::<[u32; 8], R<1>>(t72);
				} else {
					t69 = i0502bd15824d4913(l, lid0, t68, t19, x2);
				}
				res = R([vbslq_u32(t68[0], t69[0], res[0])]);
				live = R([vbicq_u32(live[0], t68[0])]);
			}
			if any(&live) {
				let t75 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t76 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t77 = t76;
				let t78: R<1> = R([vaddq_u32(t76[0], t11[0])]);
				sta_u32(x1, live, t78);
				let t79: R<1> = R([t77[0]]);
				let t80 = t75 + cat_w(t79, Z1);
				x6 = lda_u8(t80, live);
				let t81 = R([vdupq_n_u32(6)]);
				let t82: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t81[0])]);
				let t83: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t82[0])]);
				let t84: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t83[0])]);
				let t85: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t84[0])]);
				let t86: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t85[0])]);
				let t87: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t86[0])]);
				let t88 = t87;
				't89: {
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], Z))]);
					if any(&t90) {
						let t91: R<1>;
						let t92 = bits(&t90);
						if t92.count_ones() <= 2 {
							let t93 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
							let mut t94 = [0u32; 8];
							let mut t95 = t92;
							while t95 != 0 {
								let j = t95.trailing_zeros() as usize;
								t95 &= t95 - 1;
								let t96 = i9b105ead89b217ab(l, lid0, 34u32, ((t93[8 + j] as u64) << 32 | t93[j] as u64) as usize as *const u8);
								t94[j] = t96;
							}
							t91 = core::mem::transmute::<[u32; 8], R<1>>(t94);
						} else {
							let t97 = splat(34u32);
							t91 = i0502bd15824d4913(l, lid0, t90, t97, x2);
						}
						res = R([vbslq_u32(t90[0], t91[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(1)))]);
					if any(&t98) {
						let t99: R<1>;
						let t100 = bits(&t98);
						if t100.count_ones() <= 2 {
							let t101 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
							let mut t102 = [0u32; 8];
							let mut t103 = t100;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i9b105ead89b217ab(l, lid0, 92u32, ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8);
								t102[j] = t104;
							}
							t99 = core::mem::transmute::<[u32; 8], R<1>>(t102);
						} else {
							t99 = i0502bd15824d4913(l, lid0, t98, t19, x2);
						}
						res = R([vbslq_u32(t98[0], t99[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
					let t105: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(2)))]);
					if any(&t105) {
						let t106: R<1>;
						let t107 = bits(&t105);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
							let mut t109 = [0u32; 8];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i9b105ead89b217ab(l, lid0, 10u32, ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8);
								t109[j] = t111;
							}
							t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
						} else {
							let t112 = splat(10u32);
							t106 = i0502bd15824d4913(l, lid0, t105, t112, x2);
						}
						res = R([vbslq_u32(t105[0], t106[0], res[0])]);
						live = R([vbicq_u32(live[0], t105[0])]);
					}
					let t113: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(3)))]);
					if any(&t113) {
						let t114: R<1>;
						let t115 = bits(&t113);
						if t115.count_ones() <= 2 {
							let t116 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
							let mut t117 = [0u32; 8];
							let mut t118 = t115;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = i9b105ead89b217ab(l, lid0, 9u32, ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8);
								t117[j] = t119;
							}
							t114 = core::mem::transmute::<[u32; 8], R<1>>(t117);
						} else {
							let t120 = splat(9u32);
							t114 = i0502bd15824d4913(l, lid0, t113, t120, x2);
						}
						res = R([vbslq_u32(t113[0], t114[0], res[0])]);
						live = R([vbicq_u32(live[0], t113[0])]);
					}
					let t121: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(4)))]);
					if any(&t121) {
						let t122: R<1>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let t124 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
							let mut t125 = [0u32; 8];
							let mut t126 = t123;
							while t126 != 0 {
								let j = t126.trailing_zeros() as usize;
								t126 &= t126 - 1;
								let t127 = i9b105ead89b217ab(l, lid0, 13u32, ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8);
								t125[j] = t127;
							}
							t122 = core::mem::transmute::<[u32; 8], R<1>>(t125);
						} else {
							let t128 = splat(13u32);
							t122 = i0502bd15824d4913(l, lid0, t121, t128, x2);
						}
						res = R([vbslq_u32(t121[0], t122[0], res[0])]);
						live = R([vbicq_u32(live[0], t121[0])]);
					}
					let t129: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(5)))]);
					if any(&t129) {
						let t130: R<1>;
						let t131 = bits(&t129);
						if t131.count_ones() <= 2 {
							let t132 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let t133 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
							let mut t134 = [0u32; 8];
							let mut t135 = t131;
							while t135 != 0 {
								let j = t135.trailing_zeros() as usize;
								t135 &= t135 - 1;
								let t136 = i7e8ff1caf6def2b8(l, lid0, ((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, ((t133[8 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8);
								t134[j] = t136;
							}
							t130 = core::mem::transmute::<[u32; 8], R<1>>(t134);
						} else {
							t130 = i9bd59c49467f5baf(l, lid0, t129, x0, x1);
						}
						x7 = R([vbslq_u32(t129[0], t130[0], x7[0])]);
						let t137 = splat(4294967295u32);
						let t138: R<1> = R([vceqq_u32(x7[0], t137[0])]);
						let mut t139 = Z1;
						let t140: R<1> = R([vandq_u32(t129[0], t138[0])]);
						let t141: R<1> = R([vbicq_u32(t129[0], t138[0])]);
						{
							t139 = R([vbslq_u32(t140[0], t137[0], t139[0])]);
						}
						if any(&t141) {
							let t142: R<1>;
							let t143 = bits(&t141);
							if t143.count_ones() <= 2 {
								let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
								let t145 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
								let mut t146 = [0u32; 8];
								let mut t147 = t143;
								while t147 != 0 {
									let j = t147.trailing_zeros() as usize;
									t147 &= t147 - 1;
									let t148 = i9b105ead89b217ab(l, lid0, t144[j], ((t145[8 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8);
									t146[j] = t148;
								}
								t142 = core::mem::transmute::<[u32; 8], R<1>>(t146);
							} else {
								t142 = i0502bd15824d4913(l, lid0, t141, x7, x2);
							}
							t139 = R([vbslq_u32(t141[0], t142[0], t139[0])]);
						}
						res = R([vbslq_u32(t129[0], t139[0], res[0])]);
						live = R([vbicq_u32(live[0], t129[0])]);
					}
					let t149: R<1> = R([vandq_u32(live[0], vcleq_u32(t88[0], vdupq_n_u32(6)))]);
					if any(&t149) {
						let t150 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
						let t151 = t150;
						let t152: R<1> = R([vsubq_u32(t150[0], t11[0])]);
						sta_u32(x1, t149, t152);
						let t153: R<1>;
						let t154 = bits(&t149);
						if t154.count_ones() <= 2 {
							let t155 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
							let mut t156 = [0u32; 8];
							let mut t157 = t154;
							while t157 != 0 {
								let j = t157.trailing_zeros() as usize;
								t157 &= t157 - 1;
								let t158 = i9b105ead89b217ab(l, lid0, 92u32, ((t155[8 + j] as u64) << 32 | t155[j] as u64) as usize as *const u8);
								t156[j] = t158;
							}
							t153 = core::mem::transmute::<[u32; 8], R<1>>(t156);
						} else {
							t153 = i0502bd15824d4913(l, lid0, t149, t19, x2);
						}
						res = R([vbslq_u32(t149[0], t153[0], res[0])]);
						live = R([vbicq_u32(live[0], t149[0])]);
					}
				}
			}
		}
	}
	res
}

/// `runs_sign`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i831f1dd950df02ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `ch_fn_f`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8325e7d25dbae902(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(1u32);
	let t2 = ifd3afb788f5e3f41(l, lid0, live, t0, x1, t1);
	let t3 = splat(255u32);
	res = R([vandq_u32(t2[0], t3[0])]);
	return res;
}


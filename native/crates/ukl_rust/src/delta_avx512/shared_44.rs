//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbd70777d0c2ae9e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x27: [R<1>; 6] = [Z1; 6];
	let mut x41 = [[0u8; 208]; 16];
	let mut x63 = [[0u8; 128]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x48: u32 = 0;
	let mut x50: u32 = 0;
	let mut x55: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x67: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x42, mut x43, mut x44, mut x51, mut x56, mut x60, mut x61, mut x62, mut x65] = [Z1; 23];
	let [mut x32, mut x33, mut x37, mut x40, mut x45, mut x46, mut x47, mut x49, mut x52, mut x53, mut x54, mut x57, mut x64, mut x66] = [Z2; 14];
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
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<1> = R([vshlq_u32(x17[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(6u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = i07d0154cb42a5f54(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = i922966a7114d56f3(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ic1ed42fd1b467e8a(l, lid0, live, x21);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z1;
				let t24 = i5eb6b67aede8ef98(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = i3268e3e4b94dcb0a(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = R([vandq_u32(x17[0], t29[0])]);
				let t30 = splat64(x11 as usize as u64);
				x24 = i6b371e870e33c626(l, lid0, live, t30, x22);
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ie9b6294900e29a40(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x21[0])]);
				let t37 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = ib5adf6aca5ead13e(l, lid0, live, x11, x22);
				let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
				if any(&t39) {
					let t40 = t34.as_ptr();
					x28 = if91651d71b610af2(l, lid0, t39, arg0, x11, x12, x13, x14, t40, x15, x16, t0, x18, x19, &mut x27);
					let t41 = splat(4294967295u32);
					let t42: R<1> = R([vceqq_u32(x28[0], t41[0])]);
					let t43: R<1> = R([vandq_u32(t39[0], t42[0])]);
					{
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t44: R<1> = R([vandq_u32(t39[0], live[0])]);
					if any(&t44) {
						let t45 = x27[1];
						let t46 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
						let t47 = i7bdb71eb5cab45d5(l, lid0, t44, x16, x28, t45, t46, &mut x29, &mut x32, &mut x30, &mut x33, &mut x31);
						let t48: R<1>;
						let t49 = bits(&t44);
						if t49.count_ones() <= 2 {
							let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
							let mut t51 = [0u32; 16];
							let mut t52 = t49;
							while t52 != 0 {
								let j = t52.trailing_zeros() as usize;
								t52 &= t52 - 1;
								let t53 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t50[j]);
								t51[j] = t53;
							}
							t48 = core::mem::transmute::<[u32; 16], R<1>>(t51);
						} else {
							t48 = i2566268ce603d243(l, lid0, t44, x16, x28);
						}
						let t54 = splat(9u32);
						let t55: R<1> = R([vaddq_u32(x27[1][0], t54[0])]);
						let t56 = splat(8u32);
						let t57: R<1> = R([vmulq_u32(t56[0], t55[0])]);
						let t58: R<1> = R([vaddq_u32(t48[0], t57[0])]);
						let t59 = ix_on(t44, t58);
						let t60 = ld_u64(x16 as *const u8, t59, 1);
						x34 = R([t60[0]]);
						let t61: R<1>;
						let t62 = bits(&t44);
						if t62.count_ones() <= 2 {
							let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
							let mut t64 = [0u32; 16];
							let mut t65 = t62;
							while t65 != 0 {
								let j = t65.trailing_zeros() as usize;
								t65 &= t65 - 1;
								let t66 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t63[j]);
								t64[j] = t66;
							}
							t61 = core::mem::transmute::<[u32; 16], R<1>>(t64);
						} else {
							t61 = i2566268ce603d243(l, lid0, t44, x16, x28);
						}
						x35 = t61;
						let t67: R<1>;
						let t68 = bits(&t44);
						if t68.count_ones() <= 2 {
							let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
							let mut t70 = [0u32; 16];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t69[j]);
								t70[j] = t72;
							}
							t67 = core::mem::transmute::<[u32; 16], R<1>>(t70);
						} else {
							t67 = i2566268ce603d243(l, lid0, t44, x16, x28);
						}
						let t73 = splat(10u32);
						let t74: R<1> = R([vaddq_u32(x27[1][0], t73[0])]);
						let t75: R<1> = R([vmulq_u32(t56[0], t74[0])]);
						let t76: R<1> = R([vaddq_u32(t67[0], t75[0])]);
						let t77 = ix_on(t44, t76);
						let t78 = ld_u64(x16 as *const u8, t77, 1);
						x36 = R([t78[0]]);
						let t79: R<1> = R([vcneq_u32(x34[0], t29[0])]);
						let t80: R<1> = R([vorrq_u32(x29[0], x30[0])]);
						let t81: R<1> = R([vandq_u32(t79[0], t80[0])]);
						let t82: R<1> = R([vandq_u32(t44[0], t81[0])]);
						if any(&t82) {
							let t83 = splat(5u32);
							let t84: R<1> = R([vaddq_u32(t83[0], x27[4][0])]);
							let t85 = ix_on(t82, t84);
							let t86 = arg1 as *const u32;
							let mut t87 = Z1;
							let t88 = words1(t85);
							t87 = ldj_u32(|j| t86.add(t88[j] as usize) as *const u8);
							let t89: R<2>;
							let t90 = bits(&t82);
							if t90.count_ones() <= 2 {
								let t91 = core::mem::transmute::<R<1>, [u32; 16]>(t87);
								let mut t92 = [0u32; 32];
								let mut t93 = t90;
								while t93 != 0 {
									let j = t93.trailing_zeros() as usize;
									t93 &= t93 - 1;
									let t94 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t91[j]);
									let t95: u64 = t94 as usize as u64;
									t92[j] = t95 as u32;
									t92[16 + j] = (t95 >> 32) as u32;
								}
								t89 = core::mem::transmute::<[u32; 32], R<2>>(t92);
							} else {
								let t96 = splat64(arg0 as usize as u64);
								t89 = i24e21c856eda1733(l, lid0, t82, t96, t87);
							}
							x37 = t89;
							let t97 = addrs_w(x37, t82);
							x38 = 0u32;
							loop {
								if !(x38 < 2u32) { break; }
								let mut t98 = Z1;
								let t99: R<1>;
								if ((x38) == (0u32)) {
									t99 = R([vshrq_n_u32::<31>(x29[0])]);
								} else {
									t99 = R([vshrq_n_u32::<31>(x30[0])]);
								}
								let t100: R<1> = R([vtstq_u32(t99[0], t99[0])]);
								let t101: R<1> = R([vmvnq_u32(t100[0])]);
								let t102: R<1> = R([vandq_u32(t82[0], t101[0])]);
								if any(&t102) {
									t98 = R([vorrq_u32(t98[0], t102[0])]);
								}
								let t103: R<1> = R([vbicq_u32(vandq_u32(t82[0], live[0]), t98[0])]);
								if any(&t103) {
									x39 = 0u32;
									let mut t104 = t103;
									loop {
										let t105 = splat(x39);
										let t106: R<1> = R([vcltq_u32(t105[0], x27[1][0])]);
										t104 = R([vandq_u32(t104[0], t106[0])]);
										if !any(&t104) { break; }
										let t107 = splat(8u32.wrapping_mul(x39));
										let t108: R<1> = R([vaddq_u32(x35[0], t107[0])]);
										let t109 = ix_on(t104, t108);
										let t110 = ld_u64(x16 as *const u8, t109, 1);
										let t111 = bits(&t104);
										if t111.count_ones() <= 2 {
											let t112 = core::mem::transmute::<R<2>, [u32; 32]>(x37);
											let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
											let t114 = core::mem::transmute::<R<2>, [u32; 32]>(t110);
											let mut t115 = t111;
											while t115 != 0 {
												let j = t115.trailing_zeros() as usize;
												t115 &= t115 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t112[16 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t113[j], x39, ((t114[16 + j] as u64) << 32 | t114[j] as u64) as i64);
											}
										} else {
											let t116 = splat(x39);
											ieada0311f9031904(l, lid0, t104, x37, x34, t116, t110);
										}
										let t117: R<1> = R([vandq_u32(t104[0], live[0])]);
										let t118 = x39;
										x39 = x39.wrapping_add(1u32);
									}
									let t119: R<2>;
									if ((x38) == (0u32)) {
										t119 = x32;
									} else {
										t119 = x33;
									}
									let t120 = bits(&t103);
									if t120.count_ones() <= 2 {
										let t121 = core::mem::transmute::<R<2>, [u32; 32]>(x37);
										let t122 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
										let t123 = core::mem::transmute::<R<1>, [u32; 16]>(x27[1]);
										let t124 = core::mem::transmute::<R<2>, [u32; 32]>(t119);
										let mut t125 = t120;
										while t125 != 0 {
											let j = t125.trailing_zeros() as usize;
											t125 &= t125 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t121[16 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], t123[j], ((t124[16 + j] as u64) << 32 | t124[j] as u64) as i64);
										}
									} else {
										ieada0311f9031904(l, lid0, t103, x37, x34, x27[1], t119);
									}
									let t126: i32;
									if ((x38) == (0u32)) {
										t126 = -1i32;
									} else {
										t126 = 1i32;
									}
									let t127 = splat(t126 as u32);
									i71ad8730d9fcc6f8(l, lid0, t103, x37, x34, t127);
									let t128 = x34;
									x34 = R([vsubq_u32(x34[0], t103[0])]);
								}
								let t129 = x38;
								x38 = x38.wrapping_add(1u32);
							}
						}
						let t130: R<1> = R([vcneq_u32(x36[0], t29[0])]);
						let t131: R<1> = R([vandq_u32(x31[0], t130[0])]);
						let t132: R<1> = R([vandq_u32(t44[0], t131[0])]);
						if any(&t132) {
							let t133: R<2>;
							let t134 = bits(&t132);
							if t134.count_ones() <= 2 {
								let mut t135 = [0u32; 32];
								let mut t136 = t134;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t138: u64 = t137 as usize as u64;
									t135[j] = t138 as u32;
									t135[16 + j] = (t138 >> 32) as u32;
								}
								t133 = core::mem::transmute::<[u32; 32], R<2>>(t135);
							} else {
								let t139 = i23fa898e87babca6(l, lid0, t132, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t133 = splat64(t139 as usize as u64);
							}
							x40 = t133;
							let t140 = addrs_w(x40, t132);
							let t141: R<1>;
							let t142 = bits(&t132);
							if t142.count_ones() <= 2 {
								let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x27[3]);
								let mut t144 = [0u32; 16];
								let mut t145 = t142;
								while t145 != 0 {
									let j = t145.trailing_zeros() as usize;
									t145 &= t145 - 1;
									let t146 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t143[j], 2u32);
									t144[j] = t146;
								}
								t141 = core::mem::transmute::<[u32; 16], R<1>>(t144);
							} else {
								let t147 = splat64(x14 as usize as u64);
								t141 = i5fc9e3d704c246fd(l, lid0, t132, t147, x27[3], 2u32);
							}
							let t148 = i19f3892c4b657dc4(l, lid0, t132, arg0, t141, x16, x35, x27[1]);
							let t149 = core::mem::transmute::<R<1>, [u32; 16]>(t132);
							for j in 0..16 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t150: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t151: R<1> = R([vaddq_u32(t150[0], t23[0])]);
							let t152 = splat(4u32);
							let t153: R<1> = R([vmulq_u32(t152[0], t151[0])]);
							let t154 = splat(480u32);
							let t155: R<1> = R([vaddq_u32(t154[0], t153[0])]);
							let t156: R<1> = R([t155[0]]);
							let t157 = x40 + cat_w(t156, Z1);
							sta_u32(t157, t132, x27[3]);
							let t158 = i096bc9f7df4d6733(l, lid0, t132, x41.as_mut_ptr() as *const u8, 0u32);
							let t159: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t160 = splat(1u32);
							let t161: R<1> = R([vaddq_u32(t159[0], t160[0])]);
							let t162: R<1> = R([vmulq_u32(t152[0], t161[0])]);
							let t163: R<1> = R([vaddq_u32(t154[0], t162[0])]);
							let t164: R<1> = R([t163[0]]);
							let t165 = x40 + cat_w(t164, Z1);
							sta_u32(t165, t132, t158);
							let t166: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t167 = splat(2u32);
							let t168: R<1> = R([vaddq_u32(t166[0], t167[0])]);
							let t169: R<1> = R([vmulq_u32(t152[0], t168[0])]);
							let t170: R<1> = R([vaddq_u32(t154[0], t169[0])]);
							let t171: R<1> = R([t170[0]]);
							let t172 = x40 + cat_w(t171, Z1);
							sta_u32(t172, t132, t23);
							let t173: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t174: R<1> = R([vaddq_u32(t173[0], t12[0])]);
							let t175: R<1> = R([vmulq_u32(t152[0], t174[0])]);
							let t176: R<1> = R([vaddq_u32(t154[0], t175[0])]);
							let t177: R<1> = R([t176[0]]);
							let t178 = x40 + cat_w(t177, Z1);
							sta_u32(t178, t132, t29);
							let t179: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t180: R<1> = R([vaddq_u32(t179[0], t152[0])]);
							let t181: R<1> = R([vmulq_u32(t152[0], t180[0])]);
							let t182: R<1> = R([vaddq_u32(t154[0], t181[0])]);
							let t183: R<1> = R([t182[0]]);
							let t184 = x40 + cat_w(t183, Z1);
							sta_u32(t184, t132, t23);
							let t185: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t186 = splat(5u32);
							let t187: R<1> = R([vaddq_u32(t185[0], t186[0])]);
							let t188: R<1> = R([vmulq_u32(t152[0], t187[0])]);
							let t189: R<1> = R([vaddq_u32(t154[0], t188[0])]);
							let t190: R<1> = R([t189[0]]);
							let t191 = x40 + cat_w(t190, Z1);
							sta_u32(t191, t132, t56);
							let t192: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t193: R<1> = R([vaddq_u32(t192[0], t16[0])]);
							let t194: R<1> = R([vmulq_u32(t152[0], t193[0])]);
							let t195: R<1> = R([vaddq_u32(t154[0], t194[0])]);
							let t196: R<1> = R([t195[0]]);
							let t197 = x40 + cat_w(t196, Z1);
							sta_u32(t197, t132, t23);
							let t198: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t199 = splat(7u32);
							let t200: R<1> = R([vaddq_u32(t198[0], t199[0])]);
							let t201: R<1> = R([vmulq_u32(t152[0], t200[0])]);
							let t202: R<1> = R([vaddq_u32(t154[0], t201[0])]);
							let t203: R<1> = R([t202[0]]);
							let t204 = x40 + cat_w(t203, Z1);
							sta_u32(t204, t132, t23);
						}
						live = R([vbicq_u32(live[0], t44[0])]);
					}
				}
				if any(&live) {
					let t205 = i4abf703d0837b218(l, lid0, live, x11, x22);
					let t206: R<1> = R([vandq_u32(live[0], t205[0])]);
					if any(&t206) {
						x42 = i39940f86b2c21ebc(l, lid0, t206, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
						let t207 = splat(1u32);
						x43 = R([vsubq_u32(x24[0], t207[0])]);
						let t208 = splat(4294967295u32);
						let t209: R<1> = R([vceqq_u32(x42[0], t208[0])]);
						let t210: R<1> = R([vceqq_u32(x23[0], t29[0])]);
						let t211: R<1> = R([vorrq_u32(t209[0], t210[0])]);
						let t212 = splat(268435454u32);
						let t213: R<1> = R([vceqq_u32(x23[0], t212[0])]);
						let t214: R<1> = R([vorrq_u32(t211[0], t213[0])]);
						let t215: R<1> = R([vandq_u32(t206[0], t214[0])]);
						{
							live = R([vbicq_u32(live[0], t215[0])]);
						}
						let t216: R<1> = R([vandq_u32(t206[0], live[0])]);
						if any(&t216) {
							let t217: R<1>;
							let t218 = bits(&t216);
							if t218.count_ones() <= 2 {
								let t219 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
								let mut t220 = [0u32; 16];
								let mut t221 = t218;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t219[j]);
									t220[j] = t222;
								}
								t217 = core::mem::transmute::<[u32; 16], R<1>>(t220);
							} else {
								t217 = ibd061457d81b382a(l, lid0, t216, x16, x42);
							}
							x44 = t217;
							let t223 = splat(8u32);
							let t224: R<1> = R([vmulq_u32(t223[0], x43[0])]);
							let t225: R<1> = R([vaddq_u32(x44[0], t224[0])]);
							let t226 = ix_on(t216, t225);
							x45 = ld_u64(x16 as *const u8, t226, 1);
							let t227: R<2>;
							let t228 = bits(&t216);
							if t228.count_ones() <= 2 {
								let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
								let mut t230 = [0u32; 32];
								let mut t231 = t228;
								while t231 != 0 {
									let j = t231.trailing_zeros() as usize;
									t231 &= t231 - 1;
									let t232 = i6b5f42f5580ce218(l, lid0, splat(u32::MAX), x16, t229[j]);
									let t233: u64 = t232 as u64;
									t230[j] = t233 as u32;
									t230[16 + j] = (t233 >> 32) as u32;
								}
								t227 = core::mem::transmute::<[u32; 32], R<2>>(t230);
							} else {
								t227 = i3428aa567cd1dffa(l, lid0, t216, x16, x42);
							}
							x46 = x45 + t227;
							let t234 = splat(5u32);
							let t235: R<1> = R([vaddq_u32(t234[0], x21[0])]);
							let t236 = ix_on(t216, t235);
							let t237 = arg1 as *const u32;
							let mut t238 = Z1;
							let t239 = words1(t236);
							t238 = ldj_u32(|j| t237.add(t239[j] as usize) as *const u8);
							let t240: R<2>;
							let t241 = bits(&t216);
							if t241.count_ones() <= 2 {
								let t242 = core::mem::transmute::<R<1>, [u32; 16]>(t238);
								let mut t243 = [0u32; 32];
								let mut t244 = t241;
								while t244 != 0 {
									let j = t244.trailing_zeros() as usize;
									t244 &= t244 - 1;
									let t245 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t242[j]);
									let t246: u64 = t245 as usize as u64;
									t243[j] = t246 as u32;
									t243[16 + j] = (t246 >> 32) as u32;
								}
								t240 = core::mem::transmute::<[u32; 32], R<2>>(t243);
							} else {
								let t247 = splat64(arg0 as usize as u64);
								t240 = i24e21c856eda1733(l, lid0, t216, t247, t238);
							}
							x47 = t240;
							let t248 = addrs_w(x47, t216);
							x48 = 0u32;
							loop {
								if !(x48 < 2u32) { break; }
								let mut t249 = Z1;
								let t250: R<2>;
								if ((x48) == (0u32)) {
									t250 = x45;
								} else {
									t250 = x46;
								}
								x49 = t250;
								let t251 = eq64(x49, splat64(0i64 as u64));
								let t252: R<1> = R([vandq_u32(t216[0], t251[0])]);
								if any(&t252) {
									t249 = R([vorrq_u32(t249[0], t252[0])]);
								}
								let t253: R<1> = R([vbicq_u32(vandq_u32(t216[0], live[0]), t249[0])]);
								if any(&t253) {
									x50 = 0u32;
									let mut t254 = t253;
									loop {
										let t255 = splat(x50);
										let t256: R<1> = R([vcltq_u32(t255[0], x43[0])]);
										t254 = R([vandq_u32(t254[0], t256[0])]);
										if !any(&t254) { break; }
										let t257 = splat(8u32.wrapping_mul(x50));
										let t258: R<1> = R([vaddq_u32(x44[0], t257[0])]);
										let t259 = ix_on(t254, t258);
										let t260 = ld_u64(x16 as *const u8, t259, 1);
										let t261 = bits(&t254);
										if t261.count_ones() <= 2 {
											let t262 = core::mem::transmute::<R<2>, [u32; 32]>(x47);
											let t263 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
											let t264 = core::mem::transmute::<R<2>, [u32; 32]>(t260);
											let mut t265 = t261;
											while t265 != 0 {
												let j = t265.trailing_zeros() as usize;
												t265 &= t265 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t262[16 + j] as u64) << 32 | t262[j] as u64) as usize as *const u8, t263[j], x50, ((t264[16 + j] as u64) << 32 | t264[j] as u64) as i64);
											}
										} else {
											let t266 = splat(x50);
											ieada0311f9031904(l, lid0, t254, x47, x23, t266, t260);
										}
										let t267: R<1> = R([vandq_u32(t254[0], live[0])]);
										let t268 = x50;
										x50 = x50.wrapping_add(1u32);
									}
									let t269 = bits(&t253);
									if t269.count_ones() <= 2 {
										let t270 = core::mem::transmute::<R<2>, [u32; 32]>(x47);
										let t271 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
										let t272 = core::mem::transmute::<R<1>, [u32; 16]>(x43);
										let t273 = core::mem::transmute::<R<2>, [u32; 32]>(x49);
										let mut t274 = t269;
										while t274 != 0 {
											let j = t274.trailing_zeros() as usize;
											t274 &= t274 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t270[16 + j] as u64) << 32 | t270[j] as u64) as usize as *const u8, t271[j], t272[j], ((t273[16 + j] as u64) << 32 | t273[j] as u64) as i64);
										}
									} else {
										ieada0311f9031904(l, lid0, t253, x47, x23, x43, x49);
									}
									let t275: i32;
									if ((x48) == (0u32)) {
										t275 = -1i32;
									} else {
										t275 = 1i32;
									}
									let t276 = splat(t275 as u32);
									i71ad8730d9fcc6f8(l, lid0, t253, x47, x23, t276);
									let t277 = x23;
									x23 = R([vsubq_u32(x23[0], t253[0])]);
								}
								let t278 = x48;
								x48 = x48.wrapping_add(1u32);
							}
							live = R([vbicq_u32(live[0], t216[0])]);
						}
					}
					if any(&live) {
						let t279 = i22d4d0b5a2ee8b7b(l, lid0, live, x11, x14, x15, t0, x18);
						let t280 = splat(4294967295u32);
						let t281: R<1> = R([vcneq_u32(t279[0], t280[0])]);
						let t282: R<1> = R([vandq_u32(live[0], t281[0])]);
						if any(&t282) {
							x51 = ia8c69384447097b8(l, lid0, t282, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
							let t283: R<1> = R([vceqq_u32(x51[0], t280[0])]);
							let t284: R<1> = R([vandq_u32(t282[0], t283[0])]);
							{
								live = R([vbicq_u32(live[0], t284[0])]);
							}
							let t285: R<1> = R([vandq_u32(t282[0], live[0])]);
							if any(&t285) {
								let t286 = splat(4u32);
								let t287: R<1> = R([vmulq_u32(t286[0], x51[0])]);
								let t288 = splat(2u32);
								let t289: R<1> = R([vaddq_u32(t287[0], t288[0])]);
								let t290: R<1> = R([vmulq_u32(t286[0], t289[0])]);
								let t291 = splat(384u32);
								let t292: R<1> = R([vaddq_u32(t291[0], t290[0])]);
								let t293 = ix_on(t285, t292);
								let t294 = ld_u32(x16 as *const u8, t293, 1);
								x52 = cat_w(lo(t294), Z1);
								let t295: R<1> = R([vmulq_u32(t286[0], x51[0])]);
								let t296 = splat(1u32);
								let t297: R<1> = R([vaddq_u32(t295[0], t296[0])]);
								let t298: R<1> = R([vmulq_u32(t286[0], t297[0])]);
								let t299: R<1> = R([vaddq_u32(t291[0], t298[0])]);
								let t300 = ix_on(t285, t299);
								let t301 = ld_u32(x16 as *const u8, t300, 1);
								let t302 = sx64(t301);
								x53 = x52 + t302;
								let t303: R<1> = R([vcneq_u32(x23[0], t29[0])]);
								let t304 = splat(268435454u32);
								let t305: R<1> = R([vcneq_u32(x23[0], t304[0])]);
								let t306: R<1> = R([vandq_u32(t303[0], t305[0])]);
								let t307: R<1> = R([vandq_u32(t285[0], t306[0])]);
								if any(&t307) {
									let t308 = splat(5u32);
									let t309: R<1> = R([vaddq_u32(t308[0], x21[0])]);
									let t310 = ix_on(t307, t309);
									let t311 = arg1 as *const u32;
									let mut t312 = Z1;
									let t313 = words1(t310);
									t312 = ldj_u32(|j| t311.add(t313[j] as usize) as *const u8);
									let t314: R<2>;
									let t315 = bits(&t307);
									if t315.count_ones() <= 2 {
										let t316 = core::mem::transmute::<R<1>, [u32; 16]>(t312);
										let mut t317 = [0u32; 32];
										let mut t318 = t315;
										while t318 != 0 {
											let j = t318.trailing_zeros() as usize;
											t318 &= t318 - 1;
											let t319 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t316[j]);
											let t320: u64 = t319 as usize as u64;
											t317[j] = t320 as u32;
											t317[16 + j] = (t320 >> 32) as u32;
										}
										t314 = core::mem::transmute::<[u32; 32], R<2>>(t317);
									} else {
										let t321 = splat64(arg0 as usize as u64);
										t314 = i24e21c856eda1733(l, lid0, t307, t321, t312);
									}
									x54 = t314;
									let t322 = addrs_w(x54, t307);
									x55 = 0u32;
									let mut t323 = t307;
									loop {
										let t324 = splat(x55);
										let t325: R<1> = R([vcltq_u32(t324[0], x24[0])]);
										t323 = R([vandq_u32(t323[0], t325[0])]);
										if !any(&t323) { break; }
										let t326 = splat(x55);
										let t327 = i75fb370e7473151a(l, lid0, t323, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t326);
										let t328 = bits(&t323);
										if t328.count_ones() <= 2 {
											let t329 = core::mem::transmute::<R<2>, [u32; 32]>(x54);
											let t330 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
											let t331 = core::mem::transmute::<R<2>, [u32; 32]>(t327);
											let mut t332 = t328;
											while t332 != 0 {
												let j = t332.trailing_zeros() as usize;
												t332 &= t332 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t329[16 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8, t330[j], x55, ((t331[16 + j] as u64) << 32 | t331[j] as u64) as i64);
											}
										} else {
											let t333 = splat(x55);
											ieada0311f9031904(l, lid0, t323, x54, x23, t333, t327);
										}
										let t334: R<1> = R([vandq_u32(t323[0], live[0])]);
										let t335 = x55;
										x55 = x55.wrapping_add(1u32);
									}
									let t336: R<1> = R([vandq_u32(t307[0], x26[0])]);
									if any(&t336) {
										let t337 = i8662e489b33fcd47(l, lid0, t336, arg0, x11, x14, t34.as_ptr(), x15, x10);
										let t338 = bits(&t336);
										if t338.count_ones() <= 2 {
											let t339 = core::mem::transmute::<R<2>, [u32; 32]>(x54);
											let t340 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
											let t341 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
											let t342 = core::mem::transmute::<R<2>, [u32; 32]>(t337);
											let mut t343 = t338;
											while t343 != 0 {
												let j = t343.trailing_zeros() as usize;
												t343 &= t343 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t339[16 + j] as u64) << 32 | t339[j] as u64) as usize as *const u8, t340[j], t341[j], ((t342[16 + j] as u64) << 32 | t342[j] as u64) as i64);
											}
										} else {
											ieada0311f9031904(l, lid0, t336, x54, x23, x24, t337);
										}
									}
									let t344 = eq64(x52, splat64(0i64 as u64));
									let mut t345 = Z1;
									let t346: R<1> = R([vandq_u32(t307[0], t344[0])]);
									let t347: R<1> = R([vbicq_u32(t307[0], t344[0])]);
									{
										let t348 = splat(1i32 as u32);
										t345 = R([vbslq_u32(t346[0], t348[0], t345[0])]);
									}
									{
										let t349 = splat((-1i32) as u32);
										t345 = R([vbslq_u32(t347[0], t349[0], t345[0])]);
									}
									i71ad8730d9fcc6f8(l, lid0, t307, x54, x23, t345);
								}
								let t350: R<1> = R([vmulq_u32(t286[0], x51[0])]);
								let t351: R<1> = R([vaddq_u32(t350[0], t12[0])]);
								let t352: R<1> = R([vmulq_u32(t286[0], t351[0])]);
								let t353: R<1> = R([vaddq_u32(t291[0], t352[0])]);
								let t354 = ix_on(t285, t353);
								x56 = ld_u32(x16 as *const u8, t354, 1);
								let t355 = eq64(x52, x53);
								let t356: R<1> = R([vceqq_u32(x56[0], t29[0])]);
								let t357: R<1> = R([vorrq_u32(t355[0], t356[0])]);
								let t358: R<1> = R([vandq_u32(t285[0], t357[0])]);
								{
									live = R([vbicq_u32(live[0], t358[0])]);
								}
								let t359: R<1> = R([vandq_u32(t285[0], live[0])]);
								if any(&t359) {
									let t360: R<1>;
									let t361 = bits(&t359);
									if t361.count_ones() <= 2 {
										let mut t362 = [0u32; 16];
										let mut t363 = t361;
										while t363 != 0 {
											let j = t363.trailing_zeros() as usize;
											t363 &= t363 - 1;
											let t364 = ia977ca34b0a15ae3(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
											t362[j] = vgetq_lane_u32::<0>(t364[0]);
										}
										t360 = core::mem::transmute::<[u32; 16], R<1>>(t362);
									} else {
										t360 = i22b0153a0c082419(l, lid0, t359, x11, x14, x15, x10, x18);
									}
									let t365 = splat(5u32);
									let t366: R<1> = R([vaddq_u32(t365[0], t360[0])]);
									let t367 = ix_on(t359, t366);
									let t368 = arg1 as *const u32;
									let mut t369 = Z1;
									let t370 = words1(t367);
									t369 = ldj_u32(|j| t368.add(t370[j] as usize) as *const u8);
									let t371: R<2>;
									let t372 = bits(&t359);
									if t372.count_ones() <= 2 {
										let t373 = core::mem::transmute::<R<1>, [u32; 16]>(t369);
										let mut t374 = [0u32; 32];
										let mut t375 = t372;
										while t375 != 0 {
											let j = t375.trailing_zeros() as usize;
											t375 &= t375 - 1;
											let t376 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t373[j]);
											let t377: u64 = t376 as usize as u64;
											t374[j] = t377 as u32;
											t374[16 + j] = (t377 >> 32) as u32;
										}
										t371 = core::mem::transmute::<[u32; 32], R<2>>(t374);
									} else {
										let t378 = splat64(arg0 as usize as u64);
										t371 = i24e21c856eda1733(l, lid0, t359, t378, t369);
									}
									x57 = t371;
									let t379 = addrs_w(x57, t359);
									let t380 = lt64s(splat64(0i64 as u64), x52);
									let t381: R<1> = R([vandq_u32(t359[0], t380[0])]);
									if any(&t381) {
										x58 = 0u32;
										let mut t382 = t381;
										loop {
											let t383 = splat(x58);
											let t384: R<1> = R([vcltq_u32(t383[0], x24[0])]);
											t382 = R([vandq_u32(t382[0], t384[0])]);
											if !any(&t382) { break; }
											let t385 = splat(x58);
											let t386 = i75fb370e7473151a(l, lid0, t382, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t385);
											let t387 = bits(&t382);
											if t387.count_ones() <= 2 {
												let t388 = core::mem::transmute::<R<2>, [u32; 32]>(x57);
												let t389 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
												let t390 = core::mem::transmute::<R<2>, [u32; 32]>(t386);
												let mut t391 = t387;
												while t391 != 0 {
													let j = t391.trailing_zeros() as usize;
													t391 &= t391 - 1;
													ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t388[16 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], x58, ((t390[16 + j] as u64) << 32 | t390[j] as u64) as i64);
												}
											} else {
												let t392 = splat(x58);
												ieada0311f9031904(l, lid0, t382, x57, x56, t392, t386);
											}
											let t393: R<1> = R([vandq_u32(t382[0], live[0])]);
											let t394 = x58;
											x58 = x58.wrapping_add(1u32);
										}
										let t395 = bits(&t381);
										if t395.count_ones() <= 2 {
											let t396 = core::mem::transmute::<R<2>, [u32; 32]>(x57);
											let t397 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
											let t398 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
											let t399 = core::mem::transmute::<R<2>, [u32; 32]>(x52);
											let mut t400 = t395;
											while t400 != 0 {
												let j = t400.trailing_zeros() as usize;
												t400 &= t400 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t396[16 + j] as u64) << 32 | t396[j] as u64) as usize as *const u8, t397[j], t398[j], ((t399[16 + j] as u64) << 32 | t399[j] as u64) as i64);
											}
										} else {
											ieada0311f9031904(l, lid0, t381, x57, x56, x24, x52);
										}
										let t401 = splat((-1i32) as u32);
										i71ad8730d9fcc6f8(l, lid0, t381, x57, x56, t401);
										let t402 = x56;
										x56 = R([vsubq_u32(x56[0], t381[0])]);
									}
									let t403 = lt64s(splat64(0i64 as u64), x53);
									let t404: R<1> = R([vandq_u32(t359[0], t403[0])]);
									if any(&t404) {
										x59 = 0u32;
										let mut t405 = t404;
										loop {
											let t406 = splat(x59);
											let t407: R<1> = R([vcltq_u32(t406[0], x24[0])]);
											t405 = R([vandq_u32(t405[0], t407[0])]);
											if !any(&t405) { break; }
											let t408 = splat(x59);
											let t409 = i75fb370e7473151a(l, lid0, t405, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t408);
											let t410 = bits(&t405);
											if t410.count_ones() <= 2 {
												let t411 = core::mem::transmute::<R<2>, [u32; 32]>(x57);
												let t412 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
												let t413 = core::mem::transmute::<R<2>, [u32; 32]>(t409);
												let mut t414 = t410;
												while t414 != 0 {
													let j = t414.trailing_zeros() as usize;
													t414 &= t414 - 1;
													ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t411[16 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j], x59, ((t413[16 + j] as u64) << 32 | t413[j] as u64) as i64);
												}
											} else {
												let t415 = splat(x59);
												ieada0311f9031904(l, lid0, t405, x57, x56, t415, t409);
											}
											let t416: R<1> = R([vandq_u32(t405[0], live[0])]);
											let t417 = x59;
											x59 = x59.wrapping_add(1u32);
										}
										let t418 = bits(&t404);
										if t418.count_ones() <= 2 {
											let t419 = core::mem::transmute::<R<2>, [u32; 32]>(x57);
											let t420 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
											let t421 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
											let t422 = core::mem::transmute::<R<2>, [u32; 32]>(x53);
											let mut t423 = t418;
											while t423 != 0 {
												let j = t423.trailing_zeros() as usize;
												t423 &= t423 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t419[16 + j] as u64) << 32 | t419[j] as u64) as usize as *const u8, t420[j], t421[j], ((t422[16 + j] as u64) << 32 | t422[j] as u64) as i64);
											}
										} else {
											ieada0311f9031904(l, lid0, t404, x57, x56, x24, x53);
										}
										let t424 = splat(1i32 as u32);
										i71ad8730d9fcc6f8(l, lid0, t404, x57, x56, t424);
									}
									live = R([vbicq_u32(live[0], t359[0])]);
								}
							}
						}
						if any(&live) {
							let t425: R<1> = R([vceqq_u32(x23[0], t29[0])]);
							let t426: R<1> = R([vandq_u32(live[0], t425[0])]);
							{
								live = R([vbicq_u32(live[0], t426[0])]);
							}
							if any(&live) {
								let t427 = splat64(x15 as usize as u64);
								let t428 = splat(2u32);
								let t429 = i5eb6b67aede8ef98(l, lid0, live, t427, t0, t428);
								let t430 = ix_on(live, t429);
								x60 = ld_u32(x15 as *const u8, t430, 1);
								let t431 = ie34216521aacd4f2(l, lid0, live, x11, x14, x15, t0, x18, x19);
								x61 = i5457a19f41c260ba(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t431, x18, x19);
								let t432 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
								x62 = R([vandq_u32(x26[0], t432[0])]);
								let t433: R<1> = R([vandq_u32(live[0], x62[0])]);
								if any(&t433) {
									let t434 = iba56b3059920b1c7(l, lid0, t433, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x63.as_mut_ptr() as *const u8, 0u32);
								}
								let t435 = splat(0i32 as u32);
								let t436: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x60[0]), vreinterpretq_s32_u32(t435[0]))]);
								let t437: R<1> = R([vandq_u32(live[0], t436[0])]);
								if any(&t437) {
									let t438: R<2>;
									let t439 = bits(&t437);
									if t439.count_ones() <= 2 {
										let mut t440 = [0u32; 32];
										let mut t441 = t439;
										while t441 != 0 {
											let j = t441.trailing_zeros() as usize;
											t441 &= t441 - 1;
											let t442 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											let t443: u64 = t442 as usize as u64;
											t440[j] = t443 as u32;
											t440[16 + j] = (t443 >> 32) as u32;
										}
										t438 = core::mem::transmute::<[u32; 32], R<2>>(t440);
									} else {
										let t444 = i23fa898e87babca6(l, lid0, t437, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										t438 = splat64(t444 as usize as u64);
									}
									x64 = t438;
									let t445 = addrs_w(x64, t437);
									x65 = i8989df5b0d0f9b80(l, lid0, t437, arg0, x14, x16, x61, x24, x20);
									let t446 = splat(8u32);
									let t447: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t448: R<1> = R([vaddq_u32(t447[0], t23[0])]);
									let t449 = splat(4u32);
									let t450: R<1> = R([vmulq_u32(t449[0], t448[0])]);
									let t451 = splat(480u32);
									let t452: R<1> = R([vaddq_u32(t451[0], t450[0])]);
									let t453: R<1> = R([t452[0]]);
									let t454 = x64 + cat_w(t453, Z1);
									sta_u32(t454, t437, x20);
									let t455: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t456 = splat(1u32);
									let t457: R<1> = R([vaddq_u32(t455[0], t456[0])]);
									let t458: R<1> = R([vmulq_u32(t449[0], t457[0])]);
									let t459: R<1> = R([vaddq_u32(t451[0], t458[0])]);
									let t460: R<1> = R([t459[0]]);
									let t461 = x64 + cat_w(t460, Z1);
									sta_u32(t461, t437, x65);
									let t462: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t463: R<1> = R([vaddq_u32(t462[0], t428[0])]);
									let t464: R<1> = R([vmulq_u32(t449[0], t463[0])]);
									let t465: R<1> = R([vaddq_u32(t451[0], t464[0])]);
									let t466: R<1> = R([t465[0]]);
									let t467 = x64 + cat_w(t466, Z1);
									sta_u32(t467, t437, t23);
									let t468: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t469: R<1> = R([vaddq_u32(t468[0], t12[0])]);
									let t470: R<1> = R([vmulq_u32(t449[0], t469[0])]);
									let t471: R<1> = R([vaddq_u32(t451[0], t470[0])]);
									let t472: R<1> = R([t471[0]]);
									let t473 = x64 + cat_w(t472, Z1);
									sta_u32(t473, t437, t29);
									let mut t474 = Z1;
									let t475: R<1> = R([vandq_u32(t437[0], x62[0])]);
									let t476: R<1> = R([vbicq_u32(t437[0], x62[0])]);
									if any(&t475) {
										let t477: R<1>;
										let t478 = bits(&t475);
										if t478.count_ones() <= 2 {
											let t479 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
											let mut t480 = [0u32; 16];
											let mut t481 = t478;
											while t481 != 0 {
												let j = t481.trailing_zeros() as usize;
												t481 &= t481 - 1;
												let t482 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t479[j], 2u32);
												t480[j] = t482;
											}
											t477 = core::mem::transmute::<[u32; 16], R<1>>(t480);
										} else {
											let t483 = splat64(x14 as usize as u64);
											t477 = i5fc9e3d704c246fd(l, lid0, t475, t483, x20, 2u32);
										}
										let t484: R<1>;
										let t485 = bits(&t475);
										if t485.count_ones() <= 2 {
											let t486 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
											let mut t487 = [0u32; 16];
											let mut t488 = t485;
											while t488 != 0 {
												let j = t488.trailing_zeros() as usize;
												t488 &= t488 - 1;
												let t489 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t486[j], 1u32);
												t487[j] = t489;
											}
											t484 = core::mem::transmute::<[u32; 16], R<1>>(t487);
										} else {
											let t490 = splat64(x14 as usize as u64);
											t484 = i5fc9e3d704c246fd(l, lid0, t475, t490, x20, 1u32);
										}
										let t491: R<1> = R([vsubq_u32(t484[0], t456[0])]);
										let t492 = splat64(arg0 as usize as u64);
										let t493 = i82db13a05fa554d4(l, lid0, t475, t492, t477, x65, t491);
										let t494: R<1> = R([t493[0]]);
										t474 = R([vbslq_u32(t475[0], t494[0], t474[0])]);
									}
									{
										t474 = R([vbslq_u32(t476[0], t23[0], t474[0])]);
									}
									let t495: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t496: R<1> = R([vaddq_u32(t495[0], t449[0])]);
									let t497: R<1> = R([vmulq_u32(t449[0], t496[0])]);
									let t498: R<1> = R([vaddq_u32(t451[0], t497[0])]);
									let t499: R<1> = R([t498[0]]);
									let t500 = x64 + cat_w(t499, Z1);
									sta_u32(t500, t437, t474);
									let mut t501 = Z1;
									let t502: R<1> = R([vandq_u32(t437[0], x62[0])]);
									let t503: R<1> = R([vbicq_u32(t437[0], x62[0])]);
									{
										t501 = R([vbslq_u32(t502[0], t456[0], t501[0])]);
									}
									{
										t501 = R([vbslq_u32(t503[0], t23[0], t501[0])]);
									}
									let t504: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t505 = splat(5u32);
									let t506: R<1> = R([vaddq_u32(t504[0], t505[0])]);
									let t507: R<1> = R([vmulq_u32(t449[0], t506[0])]);
									let t508: R<1> = R([vaddq_u32(t451[0], t507[0])]);
									let t509: R<1> = R([t508[0]]);
									let t510 = x64 + cat_w(t509, Z1);
									sta_u32(t510, t437, t501);
									let t511: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t512: R<1> = R([vaddq_u32(t511[0], t16[0])]);
									let t513: R<1> = R([vmulq_u32(t449[0], t512[0])]);
									let t514: R<1> = R([vaddq_u32(t451[0], t513[0])]);
									let t515: R<1> = R([t514[0]]);
									let t516 = x64 + cat_w(t515, Z1);
									sta_u32(t516, t437, t23);
									let t517: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t518 = splat(7u32);
									let t519: R<1> = R([vaddq_u32(t517[0], t518[0])]);
									let t520: R<1> = R([vmulq_u32(t449[0], t519[0])]);
									let t521: R<1> = R([vaddq_u32(t451[0], t520[0])]);
									let t522: R<1> = R([t521[0]]);
									let t523 = x64 + cat_w(t522, Z1);
									sta_u32(t523, t437, t23);
									let t524: R<1> = R([vandq_u32(t437[0], x62[0])]);
									if any(&t524) {
										let t525: R<2>;
										let t526 = bits(&t524);
										if t526.count_ones() <= 2 {
											let mut t527 = [0u32; 32];
											let mut t528 = t526;
											while t528 != 0 {
												let j = t528.trailing_zeros() as usize;
												t528 &= t528 - 1;
												let t529 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t530: u64 = t529 as usize as u64;
												t527[j] = t530 as u32;
												t527[16 + j] = (t530 >> 32) as u32;
											}
											t525 = core::mem::transmute::<[u32; 32], R<2>>(t527);
										} else {
											let t531 = i23fa898e87babca6(l, lid0, t524, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t525 = splat64(t531 as usize as u64);
										}
										let t532: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
										let t533 = splat(2147483648u32);
										let t534: R<1> = R([vorrq_u32(t533[0], t532[0])]);
										let t535: R<1> = R([vaddq_u32(x23[0], t456[0])]);
										let t536: R<1> = R([vorrq_u32(t534[0], t535[0])]);
										let t537 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										ib9d5b216d719ee80(l, lid0, t524, arg0, x14, t34.as_ptr(), t525, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t537, t536);
									}
									live = R([vbicq_u32(live[0], t437[0])]);
								}
								if any(&live) {
									let t538 = splat(5u32);
									let t539: R<1> = R([vaddq_u32(t538[0], x21[0])]);
									let t540 = ix_on(live, t539);
									let t541 = arg1 as *const u32;
									let mut t542 = Z1;
									let t543 = words1(t540);
									t542 = ldj_u32(|j| t541.add(t543[j] as usize) as *const u8);
									let t544 = splat64(arg0 as usize as u64);
									x66 = i24e21c856eda1733(l, lid0, live, t544, t542);
									let t545 = addrs_w(x66, live);
									x67 = 0u32;
									let mut t546 = live;
									loop {
										let t547 = splat(x67);
										let t548: R<1> = R([vcltq_u32(t547[0], x24[0])]);
										t546 = R([vandq_u32(t546[0], t548[0])]);
										if !any(&t546) { break; }
										let t549 = splat(x67);
										let t550 = i75fb370e7473151a(l, lid0, t546, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t549);
										let t551 = bits(&t546);
										if t551.count_ones() <= 2 {
											let t552 = core::mem::transmute::<R<2>, [u32; 32]>(x66);
											let t553 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
											let t554 = core::mem::transmute::<R<2>, [u32; 32]>(t550);
											let mut t555 = t551;
											while t555 != 0 {
												let j = t555.trailing_zeros() as usize;
												t555 &= t555 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t552[16 + j] as u64) << 32 | t552[j] as u64) as usize as *const u8, t553[j], x67, ((t554[16 + j] as u64) << 32 | t554[j] as u64) as i64);
											}
										} else {
											let t556 = splat(x67);
											ieada0311f9031904(l, lid0, t546, x66, x23, t556, t550);
										}
										let t557: R<1> = R([vandq_u32(t546[0], live[0])]);
										let t558 = x67;
										x67 = x67.wrapping_add(1u32);
									}
									let t559: R<1> = R([vandq_u32(live[0], x26[0])]);
									if any(&t559) {
										let t560 = splat(4u32);
										let t561: R<1> = R([vmulq_u32(t560[0], x61[0])]);
										let t562: R<1> = R([vaddq_u32(t561[0], t428[0])]);
										let t563: R<1> = R([vmulq_u32(t560[0], t562[0])]);
										let t564 = splat(384u32);
										let t565: R<1> = R([vaddq_u32(t564[0], t563[0])]);
										let t566 = ix_on(t559, t565);
										let t567 = ld_u32(x16 as *const u8, t566, 1);
										let t568: R<1> = R([vsubq_u32(t280[0], t567[0])]);
										let t569 = bits(&t559);
										if t569.count_ones() <= 2 {
											let t570 = core::mem::transmute::<R<2>, [u32; 32]>(x66);
											let t571 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
											let t572 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
											let t573 = core::mem::transmute::<R<1>, [u32; 16]>(t568);
											let mut t574 = t569;
											while t574 != 0 {
												let j = t574.trailing_zeros() as usize;
												t574 &= t574 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t570[16 + j] as u64) << 32 | t570[j] as u64) as usize as *const u8, t571[j], t572[j], ((t573[j] as usize).wrapping_mul(1) as u64) as i64);
											}
										} else {
											let t575 = cat_w(lo(t568), Z1);
											ieada0311f9031904(l, lid0, t559, x66, x23, x24, t575);
										}
									}
									i71ad8730d9fcc6f8(l, lid0, live, x66, x23, x60);
									let t576: R<1> = R([vandq_u32(live[0], x62[0])]);
									if any(&t576) {
										let t577: R<2>;
										let t578 = bits(&t576);
										if t578.count_ones() <= 2 {
											let mut t579 = [0u32; 32];
											let mut t580 = t578;
											while t580 != 0 {
												let j = t580.trailing_zeros() as usize;
												t580 &= t580 - 1;
												let t581 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t582: u64 = t581 as usize as u64;
												t579[j] = t582 as u32;
												t579[16 + j] = (t582 >> 32) as u32;
											}
											t577 = core::mem::transmute::<[u32; 32], R<2>>(t579);
										} else {
											let t583 = i23fa898e87babca6(l, lid0, t576, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t577 = splat64(t583 as usize as u64);
										}
										let t584 = i8989df5b0d0f9b80(l, lid0, t576, arg0, x14, x16, x61, x24, x20);
										let t585: R<1> = R([vcneq_u32(t584[0], t280[0])]);
										let t586: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
										let t587 = splat(1u32);
										let t588: R<1> = R([vaddq_u32(x23[0], t587[0])]);
										let t589: R<1> = R([vorrq_u32(t586[0], t588[0])]);
										ib9d5b216d719ee80(l, lid0, t576, arg0, x14, t34.as_ptr(), t577, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t585, t589);
									}
									let t590: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x60[0]), vreinterpretq_s32_u32(t435[0]))]);
									let t591: R<1> = R([vandq_u32(x62[0], t590[0])]);
									let t592: R<1> = R([vandq_u32(live[0], t591[0])]);
									{
										let t593: R<2>;
										let t594 = bits(&t592);
										if t594.count_ones() <= 2 {
											let mut t595 = [0u32; 32];
											let mut t596 = t594;
											while t596 != 0 {
												let j = t596.trailing_zeros() as usize;
												t596 &= t596 - 1;
												let t597 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t598: u64 = t597 as usize as u64;
												t595[j] = t598 as u32;
												t595[16 + j] = (t598 >> 32) as u32;
											}
											t593 = core::mem::transmute::<[u32; 32], R<2>>(t595);
										} else {
											let t599 = i23fa898e87babca6(l, lid0, t592, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t593 = splat64(t599 as usize as u64);
										}
										let t600: R<2>;
										let t601 = bits(&t592);
										if t601.count_ones() <= 2 {
											let mut t602 = [0u32; 32];
											let mut t603 = t601;
											while t603 != 0 {
												let j = t603.trailing_zeros() as usize;
												t603 &= t603 - 1;
												let t604 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t605: u64 = t604 as usize as u64;
												t602[j] = t605 as u32;
												t602[16 + j] = (t605 >> 32) as u32;
											}
											t600 = core::mem::transmute::<[u32; 32], R<2>>(t602);
										} else {
											let t606 = i23fa898e87babca6(l, lid0, t592, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t600 = splat64(t606 as usize as u64);
										}
										let t607 = t600 + splat64(360u64);
										let t608 = lda_u32(t607, t592);
										i09ea9922e79d706e(l, lid0, t592, t593, t608, x21, x66, x23);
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

/// `probe_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbf8b7bab701af3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(8usize) as *const *const u8).read_unaligned()) == (((0u64) as u64 as usize as *const u8))) {
		let t0: i64;
		if ((x1) == (0u32)) {
			t0 = (x0.wrapping_add(96usize) as *const i64).read_unaligned();
		} else {
			t0 = (x0.wrapping_add(104usize) as *const i64).read_unaligned();
		}
		res = t0;
		return res;
	}
	if (((x0.wrapping_add(132usize) as *const u32).read_unaligned()) != (4294967295u32)) {
		res = ((x0.wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
		return res;
	}
	let t1: u32 = ((x0.wrapping_add(120usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	res = i4f183bad7316eb74(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), (x0.wrapping_add(128usize) as *const u32).read_unaligned(), t1);
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc1ed14890ec2f46(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 208] {
	let mut x2 = [0u8; 208];
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `merge_sort_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc20968873cce2b3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i4be8b3c344c51e9f(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i9275b3101f096f32(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(16usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc61fadce402ebef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i0f670d6835133b61(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `enc_forms`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc7919842fe8f80f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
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
				t14 = i62ef088df2aa164c(l, lid0, t11, x1, t13, x2);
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
		let t35 = ix_on(live, t0);
		let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 192);
		let t37: R<1> = R([vsubq_u32(x2[0], t36[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t38, 192);
		let t40: R<1> = R([vsubq_u32(t37[0], t39[0])]);
		let t41 = ix_on(live, t0);
		let t42 = ld_u32(x0b.wrapping_add(76u64 as usize) as *const u8, t41, 192);
		let t43: R<1> = R([vcgeq_u32(t40[0], t42[0])]);
		let t44: R<1> = R([vandq_u32(t34[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
		{
			let t46 = Z1;
			res = R([vbslq_u32(t45[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], t45[0])]);
		}
		if any(&live) {
			let t47 = splat(1u32);
			res = R([vbslq_u32(live[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `hp_pop_near`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc7dbfb70c3430b9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z1; 3];
	let [mut x3, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1: R<1> = R([vsubq_u32(x2[0], t0[0])]);
	let t2 = x2;
	x2 = t1;
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(x2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		res = R([vbslq_u32(t5[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t6 = iota(x1i);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x1b as *const u8, t7, 8);
		let t9 = splat(8u32);
		let t10: R<1> = R([vmulq_u32(t9[0], x2[0])]);
		let t11: R<1> = R([vaddq_u32(t8[0], t10[0])]);
		let t12 = ix_on(live, t11);
		x3 = ld_u64(x0 as *const u8, t12, 1);
		x4 = t3;
		let mut t13 = live;
		let mut t14 = Z1;
		loop {
			let t15 = splat(if true { u32::MAX } else { 0 });
			t13 = R([vandq_u32(vbicq_u32(t13[0], t14[0]), t15[0])]);
			if !any(&t13) { break; }
			let t16 = splat(4294967295u32);
			x5 = t16;
			x6 = 1u32;
			loop {
				if !(x6 <= 2u32) { break; }
				let t17 = splat(2u32);
				let t18: R<1> = R([vmulq_u32(t17[0], x4[0])]);
				let t19 = splat(x6);
				let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
				x7 = R([vmulq_u32(t17[0], t20[0])]);
				let t21: R<1> = R([vcltq_u32(x7[0], x2[0])]);
				let t22: R<1> = R([vandq_u32(t13[0], t21[0])]);
				let mut t23: R<1> = t21;
				if any(&t22) {
					let t24: R<1> = R([vceqq_u32(x5[0], t16[0])]);
					let t25: R<1> = R([vbicq_u32(t22[0], t24[0])]);
					let mut t26: R<1> = t24;
					if any(&t25) {
						let t27 = ix_on(t25, t6);
						let t28 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t27, 8);
						let t29 = ix_on(t25, t6);
						let t30 = ld_u32(x1b as *const u8, t29, 8);
						let t31: R<1> = R([vmulq_u32(t9[0], x7[0])]);
						let t32: R<1> = R([vaddq_u32(t30[0], t31[0])]);
						let t33 = ix_on(t25, t32);
						let t34 = ld_u64(x0 as *const u8, t33, 1);
						let t35 = ix_on(t25, t6);
						let t36 = ld_u32(x1b as *const u8, t35, 8);
						let t37: R<1> = R([vmulq_u32(t9[0], x5[0])]);
						let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
						let t39 = ix_on(t25, t38);
						let t40 = ld_u64(x0 as *const u8, t39, 1);
						let t41: R<1>;
						let t42 = bits(&t25);
						if t42.count_ones() <= 2 {
							let t43 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
							let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
							let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
							let mut t46 = [0u32; 16];
							let mut t47 = t42;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t43[j], ((t44[16 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[16 + j] as u64) << 32 | t45[j] as u64) as i64);
								t46[j] = if t48 { u32::MAX } else { 0 };
							}
							t41 = core::mem::transmute::<[u32; 16], R<1>>(t46);
						} else {
							t41 = ibc9696348bf0613f(l, lid0, t25, t28, t34, t40);
						}
						t26 = R([vbslq_u32(t25[0], t41[0], t26[0])]);
					}
					t23 = R([vbslq_u32(t22[0], t26[0], t23[0])]);
				}
				let t49: R<1> = R([vandq_u32(t13[0], t23[0])]);
				{
					x5 = R([vbslq_u32(t49[0], x7[0], x5[0])]);
				}
				let t50 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t51: R<1> = R([vceqq_u32(x5[0], t16[0])]);
			let t52: R<1> = R([vbicq_u32(t13[0], t51[0])]);
			let mut t53: R<1> = t51;
			if any(&t52) {
				let t54 = ix_on(t52, t6);
				let t55 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t54, 8);
				let t56 = ix_on(t52, t6);
				let t57 = ld_u32(x1b as *const u8, t56, 8);
				let t58: R<1> = R([vmulq_u32(t9[0], x5[0])]);
				let t59: R<1> = R([vaddq_u32(t57[0], t58[0])]);
				let t60 = ix_on(t52, t59);
				let t61 = ld_u64(x0 as *const u8, t60, 1);
				let t62: R<1>;
				let t63 = bits(&t52);
				if t63.count_ones() <= 2 {
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t55);
					let t65 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
					let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
					let mut t67 = [0u32; 16];
					let mut t68 = t63;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t64[j], ((t65[16 + j] as u64) << 32 | t65[j] as u64) as i64, ((t66[16 + j] as u64) << 32 | t66[j] as u64) as i64);
						t67[j] = if t69 { u32::MAX } else { 0 };
					}
					t62 = core::mem::transmute::<[u32; 16], R<1>>(t67);
				} else {
					t62 = ibc9696348bf0613f(l, lid0, t52, t55, t61, x3);
				}
				let t70: R<1> = R([vmvnq_u32(t62[0])]);
				t53 = R([vbslq_u32(t52[0], t70[0], t53[0])]);
			}
			let t71: R<1> = R([vandq_u32(t13[0], t53[0])]);
			if any(&t71) {
				t14 = R([vorrq_u32(t14[0], t71[0])]);
			}
			let t72: R<1> = R([vbicq_u32(vandq_u32(t13[0], live[0]), t14[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t6);
				let t74 = ld_u32(x1b as *const u8, t73, 8);
				let t75: R<1> = R([vmulq_u32(t9[0], x5[0])]);
				let t76: R<1> = R([vaddq_u32(t74[0], t75[0])]);
				let t77 = ix_on(t72, t76);
				let t78 = ld_u64(x0 as *const u8, t77, 1);
				let t79 = ix_on(t72, t6);
				let t80 = ld_u32(x1b as *const u8, t79, 8);
				let t81 = splat(2u32);
				let t82: R<1> = R([vmulq_u32(t81[0], x4[0])]);
				let t83: R<1> = R([vmulq_u32(t9[0], t82[0])]);
				let t84: R<1> = R([vaddq_u32(t80[0], t83[0])]);
				let t85 = words1(t84);
				stj_u64(t72, t78, |j| (x0 as *mut u8).add(t85[j] as usize * 1));
				let t86: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32(-1))]);
				x4 = R([vbslq_u32(t72[0], t86[0], x4[0])]);
				let t87: R<1> = R([vaddq_u32(x5[0], t0[0])]);
				let t88: R<1> = R([vcltq_u32(t87[0], x2[0])]);
				let t89: R<1> = R([vandq_u32(t72[0], t88[0])]);
				let mut t90: R<1> = t88;
				if any(&t89) {
					let t91 = ix_on(t89, t6);
					let t92 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t91, 8);
					let t93 = ix_on(t89, t6);
					let t94 = ld_u32(x1b as *const u8, t93, 8);
					let t95: R<1> = R([vaddq_u32(x5[0], t0[0])]);
					let t96: R<1> = R([vmulq_u32(t9[0], t95[0])]);
					let t97: R<1> = R([vaddq_u32(t94[0], t96[0])]);
					let t98 = ix_on(t89, t97);
					let t99 = ld_u64(x0 as *const u8, t98, 1);
					let t100: R<1>;
					let t101 = bits(&t89);
					if t101.count_ones() <= 2 {
						let t102 = core::mem::transmute::<R<1>, [u32; 16]>(t92);
						let t103 = core::mem::transmute::<R<2>, [u32; 32]>(t99);
						let t104 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
						let mut t105 = [0u32; 16];
						let mut t106 = t101;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t102[j], ((t103[16 + j] as u64) << 32 | t103[j] as u64) as i64, ((t104[16 + j] as u64) << 32 | t104[j] as u64) as i64);
							t105[j] = if t107 { u32::MAX } else { 0 };
						}
						t100 = core::mem::transmute::<[u32; 16], R<1>>(t105);
					} else {
						t100 = ibc9696348bf0613f(l, lid0, t89, t92, t99, x3);
					}
					t90 = R([vbslq_u32(t89[0], t100[0], t90[0])]);
				}
				let t108: R<1> = R([vandq_u32(t72[0], t90[0])]);
				if any(&t108) {
					let t109 = ix_on(t108, t6);
					let t110 = ld_u32(x1b as *const u8, t109, 8);
					let t111: R<1> = R([vaddq_u32(x5[0], t0[0])]);
					let t112: R<1> = R([vmulq_u32(t9[0], t111[0])]);
					let t113: R<1> = R([vaddq_u32(t110[0], t112[0])]);
					let t114 = ix_on(t108, t113);
					x8 = ld_u64(x0 as *const u8, t114, 1);
					let t115 = ix_on(t108, t6);
					let t116 = ld_u32(x1b as *const u8, t115, 8);
					let t117: R<1> = R([vaddq_u32(x5[0], t0[0])]);
					let t118: R<1> = R([vmulq_u32(t9[0], t117[0])]);
					let t119: R<1> = R([vaddq_u32(t116[0], t118[0])]);
					let t120 = words1(t119);
					stj_u64(t108, x3, |j| (x0 as *mut u8).add(t120[j] as usize * 1));
					x3 = R(core::array::from_fn(|r| vbslq_u32(t108[0], x8[r], x3[r])));
				}
			}
			let t121: R<1> = R([vbicq_u32(vandq_u32(t13[0], live[0]), t14[0])]);
		}
		let t122 = ix_on(live, t6);
		let t123 = ld_u32(x1b as *const u8, t122, 8);
		let t124 = splat(2u32);
		let t125: R<1> = R([vmulq_u32(t124[0], x4[0])]);
		let t126: R<1> = R([vmulq_u32(t9[0], t125[0])]);
		let t127: R<1> = R([vaddq_u32(t123[0], t126[0])]);
		let t128 = words1(t127);
		stj_u64(live, x3, |j| (x0 as *mut u8).add(t128[j] as usize * 1));
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wn_nearer`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc9696348bf0613f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(3u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = lt64s(x1, x2);
		let t6: R<1> = R([vshrq_n_u32::<31>(t5[0])]);
		t2 = R([vbslq_u32(t3[0], t6[0], t2[0])]);
	}
	{
		let t7 = lt64s(x2, x1);
		let t8: R<1> = R([vshrq_n_u32::<31>(t7[0])]);
		t2 = R([vbslq_u32(t4[0], t8[0], t2[0])]);
	}
	res = R([vtstq_u32(t2[0], t2[0])]);
	return res;
}

/// `wv_run_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcf23bf7c5a8f2d9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	x4 = i79be5bd5b616780b(l, lid0, live, t2, x1);
	x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = ix_on(t3, t0);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 144);
		let t6: R<1>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(t5);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t10 = [0u32; 16];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t6 = i6b371e870e33c626(l, lid0, t3, t5, x1);
		}
		let t13 = splat(x6);
		let t14: R<1> = R([vcltq_u32(t13[0], t6[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], t15[0])]);
		if !any(&t3) { break; }
		let t16: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x6 & 31) as i32)))]);
		let t17 = splat(1u32);
		let t18: R<1> = R([vandq_u32(t16[0], t17[0])]);
		let t19 = Z1;
		let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t3[0], t20[0])]);
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t26 = [0u32; 32];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], x6);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[16 + j] = (t29 >> 32) as u32;
				}
				t22 = core::mem::transmute::<[u32; 32], R<2>>(t26);
			} else {
				let t30 = splat(x6);
				t22 = ida10d64194e4ab8c(l, lid0, t21, x2, x3, t30);
			}
			let t31: R<1>;
			let t32 = bits(&t21);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t34 = [0u32; 16];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t33[j], x6);
					t34[j] = t36;
				}
				t31 = core::mem::transmute::<[u32; 16], R<1>>(t34);
			} else {
				let t37 = splat(x6);
				t31 = i76407ef7fb0397e1(l, lid0, t21, x1, t37);
			}
			let t38 = i14408eb9c42c0a45(l, lid0, t21, x0b, x0i, t31);
			let t39 = eq64(t22, t38);
			x5 = R([vbslq_u32(t21[0], t39[0], x5[0])]);
		}
		let t40: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t41 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `wave_join_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcfd127bb8111ebb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `intern_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd03912201acf7ca(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_set_row`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd061457d81b382a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32.wrapping_mul((x0.wrapping_add(324usize) as *const u32).read_unaligned()));
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(384u32.wrapping_add(16u32.wrapping_mul((x0.wrapping_add(320usize) as *const u32).read_unaligned())));
	res = R([vaddq_u32(t2[0], t1[0])]);
	return res;
}

/// `i128_pick`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd10874c239b7478(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> [[u8; 16]; 16] {
	let [mut x3_0, mut x3_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let mut t0 = Z2;
	let t1: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t1) {
		let t3 = iota(x1i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x1b as *const u8, t4, 16);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t5[r], t0[r])));
	}
	if any(&t2) {
		let t6 = iota(x2i);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u64(x2b as *const u8, t7, 16);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t8[r], t0[r])));
	}
	x3_0 = t0;
	let mut t9 = Z2;
	let t10: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t10) {
		let t12 = iota(x1i);
		let t13 = ix_on(t10, t12);
		let t14 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t13, 16);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t14[r], t9[r])));
	}
	if any(&t11) {
		let t15 = iota(x2i);
		let t16 = ix_on(t11, t15);
		let t17 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t16, 16);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t17[r], t9[r])));
	}
	x3_8 = t9;
	let mut t18 = [[0u8; 16]; 16];
	let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
	let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
	for j in 0..16 { (t18[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t19[16 + j] as u64) << 32 | t19[j] as u64); (t18[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t20[16 + j] as u64) << 32 | t20[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t18.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `st_windowed`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd14fec1350702d3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
	let mut t1: bool = t0 == 6u32;
	if t1 {
		let t2 = idc400aaf1ce8a1b9(l, lid0, live, x0, x1);
		let mut t3: bool = t2 == 3u32;
		if !t3 {
			let t4 = idc400aaf1ce8a1b9(l, lid0, live, x0, x1);
			t3 = t4 == 4u32;
		}
		t1 = t3;
	}
	res = t1;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd39f3c7ac914b14(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i785e2817ffd84874(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i134db8613b1ab0de(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i81ec57fa4bfb0930(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd6483ca9693a879(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i061bd83fd2f3be87(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i061bd83fd2f3be87(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `semi_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd78982129eb9cb4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: &mut R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 1i32 != 0;
	let t1 = ic1beadb6af54abce(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1i32 as u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = ic1beadb6af54abce(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z1;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			let t9 = splat((-1i32) as u32);
			t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
		}
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd9324792f64ff4f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = ic4134684a6deac3e(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_pcol`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd9b665ce0185527(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t1, 144);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		res = R([vbslq_u32(t5[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x2 = 0u32;
		let mut t6 = live;
		loop {
			let t7 = ix_on(t6, t0);
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 144);
			let t9 = ix_on(t6, t0);
			let t10 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t9, 144);
			let t11: R<1>;
			let t12 = bits(&t6);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
				let t14 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
				let mut t15 = [0u32; 16];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j]);
					t15[j] = t17;
				}
				t11 = core::mem::transmute::<[u32; 16], R<1>>(t15);
			} else {
				t11 = i6b371e870e33c626(l, lid0, t6, t8, t10);
			}
			let t18 = splat(x2);
			let t19: R<1> = R([vcltq_u32(t18[0], t11[0])]);
			t6 = R([vandq_u32(t6[0], t19[0])]);
			if !any(&t6) { break; }
			let t20 = ix_on(t6, t0);
			let t21 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t20, 144);
			let t22: R<1>;
			let t23 = bits(&t6);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
				let mut t25 = [0u32; 16];
				let mut t26 = t23;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t24[j], x2);
					t25[j] = t27;
				}
				t22 = core::mem::transmute::<[u32; 16], R<1>>(t25);
			} else {
				let t28 = splat(x2);
				t22 = i76407ef7fb0397e1(l, lid0, t6, t21, t28);
			}
			x3 = t22;
			let t29 = ix_on(t6, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 144);
			let t31 = splat(4u32);
			let t32: R<1> = R([vaddq_u32(x3[0], t31[0])]);
			let t33: R<1> = R([t32[0]]);
			let t34 = t30 + cat_w(t33, Z1);
			x4 = lda_u32(t34, t6);
			let t35 = ix_on(t6, t0);
			let t36 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t35, 144);
			let t37: R<1> = R([x3[0]]);
			let t38 = t36 + cat_w(t37, Z1);
			let t39 = lda_u32(t38, t6);
			let t40 = splat(2u32);
			let t41: R<1> = R([vceqq_u32(t39[0], t40[0])]);
			let t42 = splat(255u32);
			let t43: R<1> = R([vandq_u32(x4[0], t42[0])]);
			let t44 = ix_on(t6, t0);
			let t45 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t44, 144);
			let t46: R<1> = R([vceqq_u32(t43[0], t45[0])]);
			let t47: R<1> = R([vandq_u32(t41[0], t46[0])]);
			let t48: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t49: R<1> = R([vandq_u32(t48[0], t42[0])]);
			let t50: R<1> = R([vceqq_u32(t49[0], x1[0])]);
			let t51: R<1> = R([vandq_u32(t47[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(t6[0], t51[0])]);
			{
				let t53 = splat(x2);
				res = R([vbslq_u32(t52[0], t53[0], res[0])]);
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			let t54: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t55 = x2;
			x2 = x2.wrapping_add(1u32);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibda2be0d5585d43e(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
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
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x4 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = x3.wrapping_shr(10u32 as u32);
	let t0 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32), 4u32);
	x7 = t0 as u32;
	let t1 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x8 = t1 as u32;
	let t2 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 4u32);
	x9 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x10 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), 4u32, x9.wrapping_sub(x6.wrapping_mul(4u32)));
	x11 = x3.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x11) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x8);
		let t5 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t4, 2u32);
		t3 = t5 as u32;
	}
	x12 = t3;
	let t6 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11)), x8);
	let t7 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t6, 2u32);
	x13 = t7 as u32;
	x14 = x7.wrapping_add(2u32.wrapping_mul(x10));
	x15 = x3 & 255u32;
	x16 = 9259542123273814144u64;
	x17 = (x15 as u64).wrapping_mul(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	loop {
		if !(x19 < x13) { break; }
		let t8 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x14.wrapping_add(x19), x8);
		x20 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t8, 8u32);
		x21 = (x20 | x16).wrapping_sub(x17 & (!x16));
		x22 = x16 & (((!x20) & x17) | ((!(x20 ^ x17)) & (!x21)));
		x23 = x13.wrapping_sub(x19);
		let t9: u64;
		if ((x23) >= (8u32)) {
			t9 = x22;
		} else {
			t9 = x22 & 1u64.wrapping_shl((8u32.wrapping_mul(x23) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = i810d938260f55650(l, lid0, splat(u32::MAX), t9);
		x18 = x18.wrapping_add(t10);
		x19 = x19.wrapping_add(8u32);
	}
	x12 = x18;
	let t11 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 16u32);
	x24 = t11.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x10.wrapping_sub(1u32))), x8);
	let t13 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t12, 2u32);
	x25 = t13 as u32;
	x26 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x14.wrapping_add(x25).wrapping_add(x12.wrapping_mul(x24)), x8);
	let t14 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, x26, 8u32);
	let t15 = i23d466352d98c3fc(l, lid0, splat(u32::MAX), x24);
	res = t14 & t15;
	return res;
}

/// `merge_stats_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdd5359f609cf162(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = if57ed0de0523c2c6(l, lid0, live, t0.as_ptr(), x8);
		t4 = i98854e79d964f87d(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `wave_source_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdfe278a8b529165(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i73eb3fd03774fbb0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i73eb3fd03774fbb0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `enc_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe1f146320daeb4e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t9, 32);
		let t11: R<1> = R([vaddq_u32(t10[0], x2[0])]);
		let t12 = i41fc74cc41f83f38(l, lid0, t7, x0b, x0i, t11, t3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t12[r], t6[r])));
	}
	{
		let t13 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t13[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `runs_nets`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe37619447d73233(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(624usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `ic_runs`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe3b12774145c74b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 56u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `ch_round_chain`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe440dfa8d866059(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x3.wrapping_add(48u32).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 == x5;
	if !t0 {
		t0 = i0addb789063fc5d4(l, lid0, live, x0, x1, x2, x4, x5);
	}
	res = t0;
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe52f8ac600b8d44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = Z1;
		return res;
	}
	let t3 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t4 = splat(1u32);
	let t5: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t6 = ix_on(live, t3);
	x3 = ld_u8(a1 as *const u8, t6, 1);
	let t7 = splat(92u32);
	let t8: R<1> = R([vcneq_u32(x3[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t8[0])]);
	let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
	if any(&t10) {
		let t11 = splat(128u32);
		let t12: R<1> = R([vcltq_u32(x3[0], t11[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
		let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
		{
			t13 = R([vbslq_u32(t14[0], t4[0], t13[0])]);
		}
		{
			let t16 = splat(224u32);
			let t17: R<1> = R([vcltq_u32(x3[0], t16[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(t15[0], t17[0])]);
			let t20: R<1> = R([vbicq_u32(t15[0], t17[0])]);
			{
				let t21 = splat(2u32);
				t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
			}
			{
				let t22 = splat(240u32);
				let t23: R<1> = R([vcltq_u32(x3[0], t22[0])]);
				let mut t24 = Z1;
				let t25: R<1> = R([vandq_u32(t20[0], t23[0])]);
				let t26: R<1> = R([vbicq_u32(t20[0], t23[0])]);
				{
					let t27 = splat(3u32);
					t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
				}
				{
					let t28 = splat(4u32);
					t24 = R([vbslq_u32(t26[0], t28[0], t24[0])]);
				}
				t18 = R([vbslq_u32(t20[0], t24[0], t18[0])]);
			}
			t13 = R([vbslq_u32(t15[0], t18[0], t13[0])]);
		}
		x4 = t13;
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
		x5 = 1u32;
		loop {
			let t29 = splat(x5);
			let t30: R<1> = R([vcltq_u32(t29[0], x4[0])]);
			let t31: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t32[0], live[0])]);
			if !any(&t33) { break; }
			let t34 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t35: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t35[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t36 = ix_on(live, t34);
			let t37 = ld_u8(a1 as *const u8, t36, 1);
			let t38: R<1> = R([vshlq_u32(t37[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
			let t39: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t38[0])]);
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t39[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t40 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t41: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t42: R<1> = R([vandq_u32(t41[0], live[0])]);
	if any(&t42) {
		let t43 = if4a548d2324559dc(l, lid0, live, t7, &mut (*x2));
		res = splat(t43);
		return res;
	}
	let t44 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t45: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t45[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t46 = ix_on(live, t44);
	x6 = ld_u8(a1 as *const u8, t46, 1);
	let t47 = R([vdupq_n_u32(6)]);
	let t48: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t47[0])]);
	let t49: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t48[0])]);
	let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t49[0])]);
	let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t50[0])]);
	let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t51[0])]);
	let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t52[0])]);
	let t54 = t53;
	't55: {
		let t56: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], Z))]);
		if any(&t56) {
			let t57 = splat(34u32);
			let t58 = if4a548d2324559dc(l, lid0, t56, t57, &mut (*x2));
			let t59 = splat(t58);
			res = R([vbslq_u32(t56[0], t59[0], res[0])]);
			live = R([vbicq_u32(live[0], t56[0])]);
		}
		let t60: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(1)))]);
		if any(&t60) {
			let t61 = if4a548d2324559dc(l, lid0, t60, t7, &mut (*x2));
			let t62 = splat(t61);
			res = R([vbslq_u32(t60[0], t62[0], res[0])]);
			live = R([vbicq_u32(live[0], t60[0])]);
		}
		let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(2)))]);
		if any(&t63) {
			let t64 = splat(10u32);
			let t65 = if4a548d2324559dc(l, lid0, t63, t64, &mut (*x2));
			let t66 = splat(t65);
			res = R([vbslq_u32(t63[0], t66[0], res[0])]);
			live = R([vbicq_u32(live[0], t63[0])]);
		}
		let t67: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(3)))]);
		if any(&t67) {
			let t68 = splat(9u32);
			let t69 = if4a548d2324559dc(l, lid0, t67, t68, &mut (*x2));
			let t70 = splat(t69);
			res = R([vbslq_u32(t67[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t67[0])]);
		}
		let t71: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(4)))]);
		if any(&t71) {
			let t72 = splat(13u32);
			let t73 = if4a548d2324559dc(l, lid0, t71, t72, &mut (*x2));
			let t74 = splat(t73);
			res = R([vbslq_u32(t71[0], t74[0], res[0])]);
			live = R([vbicq_u32(live[0], t71[0])]);
		}
		let t75: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(5)))]);
		if any(&t75) {
			let t76 = i64e0c9f3bfe358cb(l, lid0, t75, x0, &mut (*x1));
			x7 = R([vbslq_u32(t75[0], t76[0], x7[0])]);
			let t77 = splat(4294967295u32);
			let t78: R<1> = R([vceqq_u32(x7[0], t77[0])]);
			let mut t79 = Z1;
			let t80: R<1> = R([vandq_u32(t75[0], t78[0])]);
			let t81: R<1> = R([vbicq_u32(t75[0], t78[0])]);
			{
				t79 = R([vbslq_u32(t80[0], t77[0], t79[0])]);
			}
			if any(&t81) {
				let t82 = if4a548d2324559dc(l, lid0, t81, x7, &mut (*x2));
				let t83 = splat(t82);
				t79 = R([vbslq_u32(t81[0], t83[0], t79[0])]);
			}
			res = R([vbslq_u32(t75[0], t79[0], res[0])]);
			live = R([vbicq_u32(live[0], t75[0])]);
		}
		let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(6)))]);
		if any(&t84) {
			let t85 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t86: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t84[0], t86[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t87 = if4a548d2324559dc(l, lid0, t84, t7, &mut (*x2));
			let t88 = splat(t87);
			res = R([vbslq_u32(t84[0], t88[0], res[0])]);
			live = R([vbicq_u32(live[0], t84[0])]);
		}
	}
	res
}

/// `house_word`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe660331f38e0100(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (40u32) == 8u32 && ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 15 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 15 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
			let t5 = (40u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibec2856a1e328437(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}

/// `ch_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibecb21b3fae94846(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6 = [[0u8; 208]; 16];
	let [mut x5, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	x5 = Z1;
	let t0 = i4c9f629ea6ab4098(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x7 = i73db4e1a9f328985(l, lid0, live, x6.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x7[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(2u32);
		let t8 = i35c2d45e0abb7129(l, lid0, t2, t5, t6, x7, t7);
		let t9 = eq64(t8, x3);
		let t10: R<1> = R([vandq_u32(t2[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12 = splat(3u32);
			let t13 = i35c2d45e0abb7129(l, lid0, t10, t5, t6, x7, t12);
			let t14 = eq64(t13, x4);
			t11 = R([vbslq_u32(t10[0], t14[0], t11[0])]);
		}
		let t15: R<1> = R([vandq_u32(t2[0], t11[0])]);
		{
			let t16 = x5;
			x5 = R([vsubq_u32(x5[0], t15[0])]);
		}
		let t17: R<1> = R([vandq_u32(t2[0], live[0])]);
		x7 = i73db4e1a9f328985(l, lid0, t17, x6.as_mut_ptr() as *const u8, 0u32);
	}
	res = x5;
	return res;
}

/// `wv_writes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibed3a4301505ee9e(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 != 4294967295u32;
	if t0 {
		t0 = x0 != 4294967294u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = x0 != 4294967293u32;
	}
	let mut t2: bool = t1;
	if t2 {
		t2 = x0 != 4294967292u32;
	}
	res = t2;
	return res;
}


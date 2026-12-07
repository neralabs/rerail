//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2676ddfdabb1d08(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
			x21 = i94f0001a339ad276(l, lid0, live, x11, x14, x15, t0, x18, x19);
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
					x28 = i13b79ce26c0f0b13(l, lid0, t39, arg0, x11, x12, x13, x14, t40, x15, x16, t0, x18, x19, &mut x27);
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
						x42 = ib949d4157f5406d2(l, lid0, t206, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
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
						let t279 = ie00a8a1718ee4510(l, lid0, live, x11, x14, x15, t0, x18);
						let t280 = splat(4294967295u32);
						let t281: R<1> = R([vcneq_u32(t279[0], t280[0])]);
						let t282: R<1> = R([vandq_u32(live[0], t281[0])]);
						if any(&t282) {
							x51 = ic578c0915822044c(l, lid0, t282, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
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
										let t327 = i39879a43683195ef(l, lid0, t323, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t326);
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
											let t364 = i7be50a7baa4c0922(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
											t362[j] = vgetq_lane_u32::<0>(t364[0]);
										}
										t360 = core::mem::transmute::<[u32; 16], R<1>>(t362);
									} else {
										t360 = i422b9b5760df3312(l, lid0, t359, x11, x14, x15, x10, x18);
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
											let t386 = i39879a43683195ef(l, lid0, t382, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t385);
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
											let t409 = i39879a43683195ef(l, lid0, t405, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t408);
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
								let t431 = ic92cc287aa5a0ef8(l, lid0, live, x11, x14, x15, t0, x18, x19);
								x61 = if696bbd7af89f8e9(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t431, x18, x19);
								let t432 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
								x62 = R([vandq_u32(x26[0], t432[0])]);
								let t433: R<1> = R([vandq_u32(live[0], x62[0])]);
								if any(&t433) {
									let t434 = i0fe3aa1169ea067c(l, lid0, t433, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x63.as_mut_ptr() as *const u8, 0u32);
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
										let t550 = i39879a43683195ef(l, lid0, t546, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t549);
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

/// `wv_ekey`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia27df495aeee18e9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>, x5: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = splat(x5);
		let t6 = ib0f7f0bf488ce7c2(l, lid0, t3, x0b, x0i, x1, t5);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t6[r], t2[r])));
	}
	if any(&t4) {
		let t7 = iota(x0i);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u64(x0b as *const u8, t8, 144);
		let t10 = ix_on(t4, t7);
		let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 144);
		let t12 = splat(x5);
		let t13 = i8397c2d7e5343f27(l, lid0, t4, t9, t11, x2, x3, x4, t12);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t13[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `ukl_atomic_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2a383a3478511a8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 16];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(16 * r), live[r]); }
	let mut t1 = [0u32; 16];
	let mut t2 = 0u32;
	for j in 0..16 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<1> = R([vld1q_u32(t1.as_ptr().add(0))]);
	res = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2f8af3df000698f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [u8; 80] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	let t0 = iccf92246b536d40a(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	't1: loop {
		if !true { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		x7 = iee711960cdf35c4e(l, lid0, live, x4.as_mut_ptr() as *const u8);
		let t2 = splat(x6.wrapping_add(x7));
		let t3: R<1> = R([vcltq_u32(x1[0], t2[0])]);
		let t4 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t6) {
			let t7 = splat(x6);
			let t8: R<1> = R([vcgeq_u32(x1[0], t7[0])]);
			(*x3) = t8;
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(live[0], (*x3)[0])]);
			let t11: R<1> = R([vbicq_u32(live[0], (*x3)[0])]);
			if any(&t10) {
				let t12: R<1>;
				let t13 = bits(&t10);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 16];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t17 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), t16);
						t14[j] = t17;
					}
					t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
				} else {
					let t18: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t19 = ie713fe6cb41d6eb5(l, lid0, t10, t18);
					t12 = splat(t19);
				}
				let t20: R<1> = R([vaddq_u32(t12[0], x1[0])]);
				let t21 = splat(x6);
				let t22: R<1> = R([vsubq_u32(t20[0], t21[0])]);
				let t23: R<2>;
				let t24 = bits(&t10);
				if t24.count_ones() <= 2 {
					let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
					let mut t26 = [0u32; 32];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t29 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), t28, t25[j], 1u32);
						t26[j] = vgetq_lane_u32::<0>(t29[0]);
						t26[16 + j] = vgetq_lane_u32::<0>(t29[1]);
					}
					t23 = core::mem::transmute::<[u32; 32], R<2>>(t26);
				} else {
					let t30: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t31 = splat64(t30 as usize as u64);
					let t32 = splat(1u32);
					t23 = ibc61fadce402ebef(l, lid0, t10, t31, t22, t32);
				}
				let t33: R<1> = R([t23[0]]);
				t9 = R([vbslq_u32(t10[0], t33[0], t9[0])]);
			}
			{
				let t34 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t35: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				t9 = R([vbslq_u32(t11[0], t35[0], t9[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
			return res;
		}
		let t36 = splat(x6.wrapping_add(x7));
		x1 = R([vsubq_u32(x1[0], t36[0])]);
		let t37 = iccf92246b536d40a(l, lid0, live, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		if any(&live) { core::ptr::copy(t37.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		let t38 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res
}

/// `ch_wild_name`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia318e39f34f2fc93(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	let t1 = shl64(cat_w(t0, Z1), 8u64 as u32);
	let t2 = splat64(9223372036854775808u64) | t1;
	res = t2 | splat64(x1 as u64);
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3586671335efce3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i9de3ebb6eb66c3a8(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t3, 144);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t10, 144);
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vaddq_u32(t13[0], x3[0])]);
		let t15: R<1>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t15 = i34384edc517d1117(l, lid0, t8, x0, t14);
		}
		t9 = R([vbslq_u32(t8[0], t15[0], t9[0])]);
	}
	let mut t22 = Z1;
	let t23: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t24: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		t22 = R([vbslq_u32(t23[0], x3[0], t22[0])]);
	}
	{
		t22 = R([vbslq_u32(t24[0], t0[0], t22[0])]);
	}
	res = t22;
	return res;
}

/// `fx_removing`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia35c1c522885adbd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 2u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = a2 != 0u32;
	}
	res = t1;
	return res;
}

/// `wv_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia367ccbc8ef523e8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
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
	x13 = i3268e3e4b94dcb0a(l, lid0, live, t5, t4, t6);
	let t7 = ic92cc287aa5a0ef8(l, lid0, live, x1, x4, x6, x10, x11, x12);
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
				let t16 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = ifbdf1c5eaa55e07d(l, lid0, t9, x1, x13);
		}
		let t17: R<1>;
		let t18 = bits(&t9);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t20 = [0u32; 16];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t19[j]);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t17 = ifbdf1c5eaa55e07d(l, lid0, t9, x1, x8);
		}
		let t23: R<1> = R([vceqq_u32(t11[0], t17[0])]);
		t10 = R([vbslq_u32(t9[0], t23[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t24 = live;
	loop {
		let t25: R<1>;
		let t26 = bits(&t24);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t28 = [0u32; 16];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			t25 = ifbdf1c5eaa55e07d(l, lid0, t24, x1, x8);
		}
		let t31 = splat(x15);
		let t32: R<1> = R([vcltq_u32(t31[0], t25[0])]);
		let t33: R<1> = R([vandq_u32(t32[0], x14[0])]);
		t24 = R([vandq_u32(t24[0], t33[0])]);
		if !any(&t24) { break; }
		let t34 = splat(x15);
		let t35 = i39879a43683195ef(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t34);
		let t36 = splat(x15);
		let t37 = i39879a43683195ef(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x10, x13, t36);
		let t38 = eq64(t35, t37);
		x14 = R([vbslq_u32(t24[0], t38[0], x14[0])]);
		let t39: R<1> = R([vandq_u32(t24[0], live[0])]);
		let t40 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `consolidate_xpasses_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4022c08b8617b37(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie2f9603e21f5946c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie2f9603e21f5946c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_head_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia426cbd51b4fcf28(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x2 as usize as u64);
	let t1 = splat64(x3 as usize as u64);
	let t2 = splat64(x4 as usize as u64);
	let t3 = idf13de43a1d6957f(l, lid0, live, arg0, x1, t0, t1, t2, x5, x6, x7);
	let t4 = i76407ef7fb0397e1(l, lid0, live, x8, x9);
	res = id2481cb0ed04ce6f(l, lid0, live, t3.as_ptr(), t4);
	return res;
}

/// `wave_head_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4360e3f4d00b0d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_rows_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia453644f7f2680f4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	x2 = x1;
	let t0 = x0 + splat64(x2 as u64);
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia45a258e9a0bef35(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5b3cdf1b7f03a38b(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `probe_within`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia45b7671c8a4e10f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(184u64 as usize) as *mut u8).add(t1[j] as usize * 208));
	let t2 = words1(t0);
	stj_u64(live, x2, |j| (x0b.wrapping_add(192u64 as usize) as *mut u8).add(t2[j] as usize * 208));
	let t3 = words1(t0);
	stj_u64(live, x3, |j| (x0b.wrapping_add(200u64 as usize) as *mut u8).add(t3[j] as usize * 208));
}

/// `wv_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia46e7fd041c8b358(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = splat64(0i64 as u64);
	x4 = i270dee02b6e87822(l, lid0, live, x0, x1);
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
				let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t11 = [0u32; 16];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i37b98ec467f6fefb(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = core::mem::transmute::<[u32; 16], R<1>>(t11);
			} else {
				t7 = i51349644ca46459e(l, lid0, t6, x0, x4);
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
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t23 = [0u32; 16];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = vgetq_lane_u32::<0>(t25[0]);
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t18 = i4cd3f952feb2586f(l, lid0, t17, x0, x1, x4);
		}
		x4 = t18;
	}
	res = x3;
	return res;
}

/// `delta_sort_items`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a1ab86f8177c7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned()) < (x2)) {
		t0 = x2;
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `wn_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a83651cf6a2e51(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>, x4: bool, x5: R<2>, x6b: *const u8, x6i: u32) -> R<1> {
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = i5f297755dbfa6683(l, lid0, live, x0, 0u32);
	x8 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x8);
		let t2: R<1> = R([vcltq_u32(t1[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x8);
		let t4: R<1> = R([vcltq_u32(t3[0], x3[0])]);
		let mut t5 = Z2;
		let t6: R<1> = R([vandq_u32(t0[0], t4[0])]);
		let t7: R<1> = R([vbicq_u32(t0[0], t4[0])]);
		if any(&t6) {
			let t8 = splat(8u32.wrapping_mul(x8));
			let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
			let t10 = ix_on(t6, t9);
			let t11 = ld_u64(x1 as *const u8, t10, 1);
			t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t11[r], t5[r])));
		}
		{
			let t12 = splat64(0i64 as u64);
			t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t12[r], t5[r])));
		}
		let t13 = iota(x6i);
		let t14 = words1(t13);
		stj_u64(t0, t5, |j| (x6b.wrapping_add((x8 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t14[j] as usize * 136));
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	if x4 {
		let t17 = iota(x6i);
		let t18: R<1> = R([vmulq_u32(t17[0], vdupq_n_u32(136))]);
		let t19: R<1> = R([vmulhiq_u32(t17[0], vdupq_n_u32(136))]);
		let t20 = cat_w(lo(t18), lo(t19));
		let t21 = splat64(x6b as usize as u64) + t20;
		let t22 = cat_w(lo(t21), hi(t21));
		let t23: R<1> = R([vshlq_n_u32::<3>(x7[0])]);
		let t24: R<1> = R([vshrq_n_u32::<29>(x7[0])]);
		let t25 = cat_w(t23, t24);
		let t26 = t22 + t25;
		sta_u64(t26, live, x5);
	}
	let t27: u32;
	if x4 {
		t27 = 1u32;
	} else {
		t27 = 0u32;
	}
	let t28 = splat(t27);
	res = R([vaddq_u32(x7[0], t28[0])]);
	return res;
}

/// `wv_hole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4d682d569154817(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = i50f14941f585e4f8(l, lid0, live, x0);
	x3 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, 0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		let t0: u32;
		if ((x4) == (0u32)) {
			t0 = 4294967295u32;
		} else {
			t0 = 0u32;
		}
		(x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `wv_xoutputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4e38d268ba4e3d1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3: u32, x4: R<2>, x5: R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	x6 = ie3f59bb709e17b41(l, lid0, live, t2, x2);
	let t3 = Z1;
	x8 = t3;
	let t4 = splat(10u32);
	let t5: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(vdupq_n_u32(if x3 == 3u32 { u32::MAX } else { 0 }), t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = i5d630bf15cfc26a3(l, lid0, t7, x0b, x0i, x2, x4, x5);
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9 = splat(2u32);
		let t10: R<1> = R([vceqq_u32(x6[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		if any(&t12) {
			let t14 = if5794078e76e503a(l, lid0, t12, x0b, x0i, x2, &mut x7, &mut x8);
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t15 = splat(4294967295u32);
			t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
		}
		x9 = t11;
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vcneq_u32(x9[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let t19 = if2bef7a6c8ce9540(l, lid0, t18, x0b, x0i, x2, x9, x4, x5);
			res = R([vbslq_u32(t18[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t20 = splat(1u32);
			let t21: R<1> = R([vceqq_u32(x6[0], t20[0])]);
			let t22: R<1> = R([vceqq_u32(x6[0], t9[0])]);
			let t23: R<1> = R([vorrq_u32(t21[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
			if any(&t24) {
				let t25 = iae0d4216947befe7(l, lid0, t24, x0b, x0i, x2, 0i32 != 0, x4, x5);
				res = R([vbslq_u32(t24[0], t25[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
			}
			if any(&live) {
				let t26 = splat(7u32);
				let t27: R<1> = R([vceqq_u32(x6[0], t26[0])]);
				let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
				if any(&t28) {
					let t29 = i237aa25b018545de(l, lid0, t28, x0b, x0i, x1, x2);
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(t28[0], t29[0])]);
					let t32: R<1> = R([vbicq_u32(t28[0], t29[0])]);
					{
						t30 = R([vbslq_u32(t31[0], t20[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t3[0], t30[0])]);
					}
					x7 = R([vbslq_u32(t28[0], t30[0], x7[0])]);
				}
				let t33: R<1> = R([vbicq_u32(live[0], t27[0])]);
				if any(&t33) {
					let t34 = splat(4u32);
					let t35: R<1> = R([vceqq_u32(x6[0], t34[0])]);
					let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
					let mut t37: R<1> = t35;
					if any(&t36) {
						let t38 = ix_on(t36, t0);
						let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 144);
						let t40: R<1>;
						let t41 = bits(&t36);
						if t41.count_ones() <= 2 {
							let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
							let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
							let mut t44 = [0u32; 16];
							let mut t45 = t41;
							while t45 != 0 {
								let j = t45.trailing_zeros() as usize;
								t45 &= t45 - 1;
								let t46 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t42[16 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j]);
								t44[j] = t46;
							}
							t40 = core::mem::transmute::<[u32; 16], R<1>>(t44);
						} else {
							t40 = i4e7f85ed6c92bde8(l, lid0, t36, t39, x2);
						}
						let t47: R<1> = R([vceqq_u32(t40[0], t34[0])]);
						t37 = R([vbslq_u32(t36[0], t47[0], t37[0])]);
					}
					let t48: R<1> = R([vandq_u32(t33[0], t37[0])]);
					if any(&t48) {
						let t49 = i46620188445c353c(l, lid0, t48, x0b, x0i, x2, 0u32);
						let t50: R<1> = R([vmvnq_u32(t49[0])]);
						let t51: R<1> = R([vandq_u32(t48[0], t50[0])]);
						let mut t52: R<1> = t50;
						if any(&t51) {
							let t53 = i46620188445c353c(l, lid0, t51, x0b, x0i, x2, 1u32);
							let t54: R<1> = R([vmvnq_u32(t53[0])]);
							t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
						}
						let mut t55 = Z1;
						let t56: R<1> = R([vandq_u32(t48[0], t52[0])]);
						let t57: R<1> = R([vbicq_u32(t48[0], t52[0])]);
						{
							t55 = R([vbslq_u32(t56[0], t20[0], t55[0])]);
						}
						{
							t55 = R([vbslq_u32(t57[0], t3[0], t55[0])]);
						}
						x7 = R([vbslq_u32(t48[0], t55[0], x7[0])]);
					}
					let t58: R<1> = R([vbicq_u32(t33[0], t37[0])]);
					if any(&t58) {
						let t59 = splat(3u32);
						let t60: R<1> = R([vceqq_u32(x6[0], t59[0])]);
						let t61: R<1> = R([vceqq_u32(x6[0], t34[0])]);
						let t62: R<1> = R([vorrq_u32(t60[0], t61[0])]);
						let t63: R<1> = R([vandq_u32(t58[0], t62[0])]);
						if any(&t63) {
							let t64 = splat64(0u64);
							let t65 = iae0d4216947befe7(l, lid0, t63, x0b, x0i, x2, 1i32 != 0, t64, t3);
							let t66: R<1> = R([vcgtq_u32(t65[0], t3[0])]);
							let t67 = ix_on(t63, t0);
							let t68 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t67, 144);
							let t69: R<1>;
							let t70 = bits(&t63);
							if t70.count_ones() <= 2 {
								let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
								let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
								let mut t73 = [0u32; 16];
								let mut t74 = t70;
								while t74 != 0 {
									let j = t74.trailing_zeros() as usize;
									t74 &= t74 - 1;
									let t75 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t71[16 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j]);
									t73[j] = if t75 { u32::MAX } else { 0 };
								}
								t69 = core::mem::transmute::<[u32; 16], R<1>>(t73);
							} else {
								t69 = i9b718872bf565273(l, lid0, t63, t68, x2);
							}
							let t76: R<1> = R([vshrq_n_u32::<31>(t66[0])]);
							let t77: R<1> = R([vshrq_n_u32::<31>(t69[0])]);
							let t78: R<1> = R([vcneq_u32(t76[0], t77[0])]);
							let mut t79 = Z1;
							let t80: R<1> = R([vandq_u32(t63[0], t78[0])]);
							let t81: R<1> = R([vbicq_u32(t63[0], t78[0])]);
							{
								t79 = R([vbslq_u32(t80[0], t20[0], t79[0])]);
							}
							{
								t79 = R([vbslq_u32(t81[0], t3[0], t79[0])]);
							}
							x7 = R([vbslq_u32(t63[0], t79[0], x7[0])]);
						}
						let t82: R<1> = R([vbicq_u32(t58[0], t62[0])]);
						if any(&t82) {
							let t83 = ix_on(t82, t0);
							let t84 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t83, 144);
							let t85: R<1>;
							let t86 = bits(&t82);
							if t86.count_ones() <= 2 {
								let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
								let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
								let mut t89 = [0u32; 16];
								let mut t90 = t86;
								while t90 != 0 {
									let j = t90.trailing_zeros() as usize;
									t90 &= t90 - 1;
									let t91 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j]);
									t89[j] = t91;
								}
								t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
							} else {
								t85 = i1501218a68f73c85(l, lid0, t82, t84, x2);
							}
							let t92: R<1>;
							let t93 = bits(&t82);
							if t93.count_ones() <= 2 {
								let t94 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
								let mut t95 = [0u32; 16];
								let mut t96 = t93;
								while t96 != 0 {
									let j = t96.trailing_zeros() as usize;
									t96 &= t96 - 1;
									let t97 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t94[j], 0u32);
									t95[j] = t97;
								}
								t92 = core::mem::transmute::<[u32; 16], R<1>>(t95);
							} else {
								t92 = i76407ef7fb0397e1(l, lid0, t82, x2, t3);
							}
							let t98 = i1966d1ad3e359e55(l, lid0, t82, x0b, x0i, t92);
							let t99: R<1>;
							let t100 = bits(&t82);
							if t100.count_ones() <= 2 {
								let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
								let mut t102 = [0u32; 16];
								let mut t103 = t100;
								while t103 != 0 {
									let j = t103.trailing_zeros() as usize;
									t103 &= t103 - 1;
									let t104 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t101[j], 1u32);
									t102[j] = t104;
								}
								t99 = core::mem::transmute::<[u32; 16], R<1>>(t102);
							} else {
								t99 = i76407ef7fb0397e1(l, lid0, t82, x2, t20);
							}
							let t105 = i1966d1ad3e359e55(l, lid0, t82, x0b, x0i, t99);
							let t106: R<1>;
							let t107 = bits(&t82);
							if t107.count_ones() <= 2 {
								let t108 = core::mem::transmute::<R<1>, [u32; 16]>(t85);
								let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t98);
								let t110 = core::mem::transmute::<R<2>, [u32; 32]>(t105);
								let mut t111 = [0u32; 16];
								let mut t112 = t107;
								while t112 != 0 {
									let j = t112.trailing_zeros() as usize;
									t112 &= t112 - 1;
									let t113 = i8228aa2bb06dde08(l, lid0, splat(u32::MAX), t108[j], ((t109[16 + j] as u64) << 32 | t109[j] as u64) as i64, ((t110[16 + j] as u64) << 32 | t110[j] as u64) as i64);
									t111[j] = if t113 { u32::MAX } else { 0 };
								}
								t106 = core::mem::transmute::<[u32; 16], R<1>>(t111);
							} else {
								t106 = i567d57b89b0971a2(l, lid0, t82, t85, t98, t105);
							}
							let mut t114 = Z1;
							let t115: R<1> = R([vandq_u32(t82[0], t106[0])]);
							let t116: R<1> = R([vbicq_u32(t82[0], t106[0])]);
							{
								t114 = R([vbslq_u32(t115[0], t20[0], t114[0])]);
							}
							{
								t114 = R([vbslq_u32(t116[0], t3[0], t114[0])]);
							}
							x7 = R([vbslq_u32(t82[0], t114[0], x7[0])]);
						}
					}
				}
				let t117: R<1> = R([vceqq_u32(x7[0], t20[0])]);
				let t118 = ne64(x4, splat64(0u64));
				let t119: R<1> = R([vandq_u32(t117[0], t118[0])]);
				let t120: R<1> = R([vandq_u32(live[0], t119[0])]);
				if any(&t120) {
					let t121 = ix_on(t120, t0);
					let t122 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t121, 144);
					let t123 = ix_on(t120, t0);
					let t124 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t123, 144);
					let t125 = bits(&t120);
					if t125.count_ones() <= 2 {
						let t126 = core::mem::transmute::<R<2>, [u32; 32]>(t122);
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(t124);
						let t128 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
						let t129 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), ((t126[16 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], ((t128[16 + j] as u64) << 32 | t128[j] as u64) as usize as *const u8, t129[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t131 = splat(1i32 as u32);
						i530c0a62a65041a1(l, lid0, t120, t122, t124, x4, x5, t131, t16, t3);
					}
				}
				res = R([vbslq_u32(live[0], x7[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_gput`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia52f7f273e28af3d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<1>, x9: R<1>, x10b: *const u8, x10i: u32, x11: u32, x12: u32) {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x14, mut x17] = [Z1; 2];
	let mut x16 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x13 = (x7.wrapping_add(328usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = iota(x10i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x10b.wrapping_add(4u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x10b.wrapping_add(16u64 as usize) as *const u8, t3, 24);
	let t5 = i167a69648861e6e6(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, t2, t4);
	let t6 = splat(x13);
	x14 = R([vandq_u32(t5[0], t6[0])]);
	x15 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t11[j], 0u32);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t9 = i3454b666cfa3062e(l, lid0, t7, x7, x14, 0u32);
		}
		let t15: R<1> = R([t9[0]]);
		let t16 = splat64(x7 as usize as u64) + cat_w(t15, Z1);
		x16 = cat_w(lo(t16), hi(t16));
		let t17 = addrs_w(x16, t7);
		let t18: R<1>;
		let t19 = bits(&t7);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			t18 = i37864869d0862691(l, lid0, t7, x16);
		}
		x17 = t18;
		let t24 = Z1;
		let t25: R<1> = R([vceqq_u32(x17[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(t7[0], t25[0])]);
		{
			let t27 = splat(1u32);
			let t28: R<1> = R([vaddq_u32(x8[0], t27[0])]);
			let t29 = i7de927e637aaac8c(l, lid0, t26, x16, t24, t28);
			x17 = R([vbslq_u32(t26[0], t29[0], x17[0])]);
		}
		let t30: R<1> = R([vceqq_u32(x17[0], t24[0])]);
		let t31: R<1> = R([vandq_u32(t7[0], t30[0])]);
		if any(&t31) {
			x18 = 0u32;
			let mut t32 = t31;
			loop {
				let t33 = ix_on(t32, t0);
				let t34 = ld_u32(x10b.wrapping_add(4u64 as usize) as *const u8, t33, 24);
				let t35 = splat(x18);
				let t36: R<1> = R([vcltq_u32(t35[0], t34[0])]);
				t32 = R([vandq_u32(t32[0], t36[0])]);
				if !any(&t32) { break; }
				let t37 = splat(x18);
				let t38 = i39879a43683195ef(l, lid0, t32, arg0, x1, x2, x3, x4, x5, x6, x8, x9, t37);
				let t39: R<1>;
				let t40 = bits(&t32);
				if t40.count_ones() <= 2 {
					let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t42 = [0u32; 16];
					let mut t43 = t40;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x7, t41[j]);
						t42[j] = t44;
					}
					t39 = core::mem::transmute::<[u32; 16], R<1>>(t42);
				} else {
					t39 = i2566268ce603d243(l, lid0, t32, x7, x14);
				}
				let t45 = splat(8u32.wrapping_mul(x18));
				let t46: R<1> = R([vaddq_u32(t39[0], t45[0])]);
				let t47 = words1(t46);
				stj_u64(t32, t38, |j| (x7 as *mut u8).add(t47[j] as usize * 1));
				let t48: R<1> = R([vandq_u32(t32[0], live[0])]);
				let t49 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			live = R([vbicq_u32(live[0], t31[0])]);
		}
		let t50: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t50) {
			let t51 = ix_on(t50, t0);
			let t52 = ld_u32(x10b.wrapping_add(4u64 as usize) as *const u8, t51, 24);
			let t53 = ix_on(t50, t0);
			let t54 = ld_u32(x10b.wrapping_add(16u64 as usize) as *const u8, t53, 24);
			let t55 = splat(1u32);
			let t56: R<1> = R([vsubq_u32(x17[0], t55[0])]);
			let t57 = i5a5875b54f719d7b(l, lid0, t50, arg0, x1, x2, x3, x4, x5, x6, x8, x9, t52, t54, t56, x11, x12);
			let t58: R<1> = R([vandq_u32(t50[0], t57[0])]);
			{
				live = R([vbicq_u32(live[0], t58[0])]);
			}
			let t59: R<1> = R([vandq_u32(t50[0], live[0])]);
			if any(&t59) {
				let t60: R<1> = R([vaddq_u32(x14[0], t55[0])]);
				let t61 = splat(x13);
				x14 = R([vandq_u32(t60[0], t61[0])]);
			}
		}
		let t62: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t63 = x15;
		x15 = x15.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
}

/// `wave_join_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5392a2871bb3e2f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6c8e98bfafafbb28(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = i0062eac0917f9572(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (2u32)) {
					break 't12;
				}
				let t14 = i6f91336f2336839a(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = i6c8e98bfafafbb28(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = i6c8e98bfafafbb28(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i13d2d51d43a9d28e(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i13d2d51d43a9d28e(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i0a3059b8b2135902(l, lid0, live, x11, x12, t24, x13, x18, 2u32);
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (2u32)) {
					break 't26;
				}
				let t28 = i6f91336f2336839a(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(536870912u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(536870912u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 2u32 == 1u32;
		if !t32 {
			t32 = 2u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 2u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia556e3d4255c99f1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [0u8; 208];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = ifc5f4532ed387681(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 208); }
	x5 = ic002a9c00fc20d14(l, lid0, live, x4.as_mut_ptr() as *const u8);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i772f3d19c48ebc54(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i772f3d19c48ebc54(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i772f3d19c48ebc54(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i772f3d19c48ebc54(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = ic002a9c00fc20d14(l, lid0, t27, x4.as_mut_ptr() as *const u8);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_freeze`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia571b793ab55fbfc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = ide03f4a4ce2de1df(l, lid0, live, x0, x1);
	let t3 = i089732c819d78a5d(l, lid0, live, t2.as_ptr());
	let t4 = i5d1e6755a9f85b05(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `ch_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia571c110b6cd7139(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 12u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x4.wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
		x6 = 0u32;
		't1: loop {
			if !(x6 < x5) { break; }
			x7 = x4.wrapping_add(8u32).wrapping_add(4u32.wrapping_mul(x6));
			if ((x7) >= (x2)) {
				res = 4294967295u32;
				return res;
			}
			let mut t2: bool = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			if t2 {
				let t3 = i0adfd6447a528047(l, lid0, live, x0, x1, x7.wrapping_add(2u32));
				t2 = t3 == x3;
			}
			if t2 {
				res = x7;
				return res;
			}
			let t4 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		x4 = x4.wrapping_add(8u32.wrapping_add(4u32.wrapping_mul(x5)));
	}
	res = 4294967295u32;
	return res;
}

/// `wave_filter_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59ce21165bf5551(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5b25321855c4f39(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0: i64;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		let t2 = i4d5b55b594a36129(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
		let t3 = (bits(&live).trailing_zeros() as usize).min(15);
		let t4 = core::mem::transmute::<R<2>, [u32; 32]>(t2);
		t0 = { let j = t3; (((t4[16 + j] as u64) << 32 | t4[j] as u64) as i64) };
	} else {
		let t5 = i7e5ffe48d8d65498(l, lid0, live, a3, a4, x1, x2);
		let t6 = (bits(&live).trailing_zeros() as usize).min(15);
		let t7 = core::mem::transmute::<R<2>, [u32; 32]>(t5);
		t0 = { let j = t6; (((t7[16 + j] as u64) << 32 | t7[j] as u64) as i64) };
	}
	res = t0;
	return res;
}

/// `probe_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5c16cbc3ac1a6ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(112usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `wave_semi_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5eb8720aefcce22(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4a55b97627a9cbaa(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a55b97627a9cbaa(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ix_entry`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5efe7b374f5c47b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `rr_leaf`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia608377546c19acd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = ic8561217ef64f226(l, lid0, live, t0, x1);
	let t2: R<1> = R([vmvnq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i83c2795d7adc6a05(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t12 = splat64(x0.wrapping_add(40usize) as usize as u64);
			t5 = i3f6cf31972c6f5ce(l, lid0, t3, t11, t12, x1);
		}
		let t13 = splat(4294967295u32);
		let t14: R<1> = R([vceqq_u32(t5[0], t13[0])]);
		t4 = R([vbslq_u32(t3[0], t14[0], t4[0])]);
	}
	res = t4;
	return res;
}


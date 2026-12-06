//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `replaced_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9de9d26fa60a7d13(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x9 = [[0u8; 208]; 16];
	let mut x13 = [[0u8; 208]; 16];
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
				let t22 = i0098aeb9d7794429(l, lid0, t17, t18, t19, t20, t1, t21);
				let t23 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
				for j in 0..16 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x10 = i096bc9f7df4d6733(l, lid0, t17, x9.as_mut_ptr() as *const u8, 0u32);
				let mut t24 = t17;
				loop {
					let t25 = splat(4294967295u32);
					let t26: R<1> = R([vcneq_u32(x10[0], t25[0])]);
					t24 = R([vandq_u32(t24[0], t26[0])]);
					if !any(&t24) { break; }
					let t27 = i55a993485f2ffb1e(l, lid0, t24, arg0, x1, x10, x2, t1, x5);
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
								let t33 = i82db13a05fa554d4(l, lid0, t28, t30, t31, x10, t32);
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
					x10 = i096bc9f7df4d6733(l, lid0, t45, x9.as_mut_ptr() as *const u8, 0u32);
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
				let t68 = i0098aeb9d7794429(l, lid0, live, t64, t65, t66, t1, t67);
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t69[j] != 0 { core::ptr::copy(((t68.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x14 = i096bc9f7df4d6733(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t70 = live;
				loop {
					let t71 = splat(4294967295u32);
					let t72: R<1> = R([vcneq_u32(x14[0], t71[0])]);
					t70 = R([vandq_u32(t70[0], t72[0])]);
					if !any(&t70) { break; }
					let t73 = i55a993485f2ffb1e(l, lid0, t70, arg0, x1, x14, x2, t1, x4);
					let t74: R<1> = R([vandq_u32(t70[0], t73[0])]);
					{
						let t75 = Z1;
						res = R([vbslq_u32(t74[0], t75[0], res[0])]);
						live = R([vbicq_u32(live[0], t74[0])]);
					}
					let t76: R<1> = R([vandq_u32(t70[0], live[0])]);
					x14 = i096bc9f7df4d6733(l, lid0, t76, x13.as_mut_ptr() as *const u8, 0u32);
					t70 = R([vandq_u32(t70[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t77 = splat64(arg0 as usize as u64);
						let t78 = splat(x1);
						let t79 = splat64(x2 as usize as u64);
						let t80 = splat(x5);
						let t81 = i0098aeb9d7794429(l, lid0, live, t77, t78, t79, t1, t80);
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(live);
						for j in 0..16 { if t82[j] != 0 { core::ptr::copy(((t81.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
						x16 = i096bc9f7df4d6733(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t83 = live;
						loop {
							let t84 = splat(4294967295u32);
							let t85: R<1> = R([vcneq_u32(x16[0], t84[0])]);
							t83 = R([vandq_u32(t83[0], t85[0])]);
							if !any(&t83) { break; }
							let t86 = i55a993485f2ffb1e(l, lid0, t83, arg0, x1, x16, x2, t1, x5);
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
										let t92 = i82db13a05fa554d4(l, lid0, t87, t89, t90, x16, t91);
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
							x16 = i096bc9f7df4d6733(l, lid0, t104, x13.as_mut_ptr() as *const u8, 0u32);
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
								let t109 = i7054678da36b5b17(l, lid0, splat(u32::MAX), arg0, x1);
								t107[j] = t109;
							}
							t105 = core::mem::transmute::<[u32; 16], R<1>>(t107);
						} else {
							let t110 = i7054678da36b5b17(l, lid0, live, arg0, x1);
							t105 = splat(t110);
						}
						x19 = t105;
						loop {
							let t111 = splat(x18);
							let t112: R<1> = R([vcltq_u32(t111[0], x19[0])]);
							let t113: R<1> = R([vandq_u32(t112[0], live[0])]);
							if !any(&t113) { break; }
							let t114 = i70b8aec54171a4a2(l, lid0, live, arg0, x1, x18);
							let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
							if any(&t115) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t116: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t117 = ibd39f3c7ac914b14(l, lid0, t115, arg0, x1, x18, x20);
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

/// `ch_arg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9df262916e8be9a4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6 = [[0u8; 208]; 16];
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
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
		let mut t16: R<1> = t11;
		if any(&t15) {
			let t17 = splat(4u32);
			let t18 = i35c2d45e0abb7129(l, lid0, t15, t5, t6, x7, t17);
			let t19 = eq64(t18, x5);
			t16 = R([vbslq_u32(t15[0], t19[0], t16[0])]);
		}
		let t20: R<1> = R([vandq_u32(t2[0], t16[0])]);
		if any(&t20) {
			let t21 = splat(5u32);
			let t22 = i35c2d45e0abb7129(l, lid0, t20, t5, t6, x7, t21);
			let t23: R<1> = R([t22[0]]);
			res = R([vbslq_u32(t20[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		let t24: R<1> = R([vandq_u32(t2[0], live[0])]);
		x7 = i73db4e1a9f328985(l, lid0, t24, x6.as_mut_ptr() as *const u8, 0u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_outside`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e01ca13784cd96d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = ic4134684a6deac3e(l, lid0, live, x1b, x1i, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14: R<1> = R([vorrq_u32(t10[0], t13[0])]);
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_place_pass`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e080d0ad6fe812d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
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
	let t7 = ie7d27adc46644449(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `rr_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e1b5c1e08913715(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i3e691a3cc1cf10fb(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i2102241da8f12ff1(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t12: R<1> = R([x4[0]]);
		let t13 = x3_0 + cat_w(t12, Z1);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		x5 = R([vandq_u32(t11[0], t16[0])]);
		let t17: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t18: R<1> = R([x4[0]]);
		let t19 = x3_0 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		let t21: R<1> = R([vceqq_u32(t20[0], t15[0])]);
		let t22: R<1> = R([x4[0]]);
		let t23 = x3_0 + cat_w(t22, Z1);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t17[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			let t30 = x4;
			x4 = R([vsubq_u32(x4[0], t29[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z2;
			let t35: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t36: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([x4[0]]);
				let t42 = x3_0 + cat_w(t41, Z1);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = R([vsubq_u32(t43[0], t44[0])]);
				let t45 = splat(9u32);
				let t46: R<1> = R([vcgtq_u32(x8[0], t45[0])]);
				let t47: R<1> = R([x8[0]]);
				let t48 = x7 - cat_w(t47, Z1);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[1]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				for j in 0..16 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<1> = R([vld1q_u32(t50xl.as_ptr().add(0))]);
				let t52: R<1> = R([vld1q_u32(t50xh.as_ptr().add(0))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55: R<1> = R([vorrq_u32(t46[0], t54[0])]);
				let t56: R<1> = R([vandq_u32(t39[0], t55[0])]);
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t56[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], t56[0])]);
				}
				let t58: R<1> = R([vandq_u32(t39[0], live[0])]);
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<1> = R([x8[0]]);
					let t61 = t59 + cat_w(t60, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t61[r], x6[r])));
				}
				let t62: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t63 = splat(1u32);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = x4;
				x4 = t64;
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				let mut t66 = Z2;
				let t67: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t68: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t69 = splat64(0u64) - x6;
					t66 = R(core::array::from_fn(|r| vbslq_u32(t67[0], t69[r], t66[r])));
				}
				{
					t66 = R(core::array::from_fn(|r| vbslq_u32(t68[0], x6[r], t66[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_f16_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e3b094a64c54b11(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: u32, x3: R<1>) -> R<2> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z1; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t4 = i405ef4b22f35df6b(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = R([t4[0]]);
	let t5: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], t2[0])]);
	let t7 = i405ef4b22f35df6b(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = R([t7[0]]);
	let t8 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	x9 = R([vshlq_u32(t10[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t11: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t12: R<1> = R([vsubq_u32(x9[0], t11[0])]);
	x10 = idac1e0f63776b4cc(l, lid0, live, t2, t12);
	let t13: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t14 = splat(3u32);
	x11 = R([vandq_u32(t13[0], t14[0])]);
	let t15 = Z1;
	let t16: R<1> = R([vceqq_u32(x11[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		t17 = R([vbslq_u32(t18[0], t15[0], t17[0])]);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21: R<1> = R([vsubq_u32(x11[0], t20[0])]);
		let t22 = splat(2u32);
		let t23: R<1> = R([vmulq_u32(t22[0], t21[0])]);
		let t24: R<1> = R([vaddq_u32(x7[0], t23[0])]);
		let t25: R<1>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t29 = [0u32; 16];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t27[j], t28[j]);
				t29[j] = t31;
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t25 = idac1e0f63776b4cc(l, lid0, t19, t24, x8);
		}
		let t32 = i405ef4b22f35df6b(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<1> = R([t32[0]]);
		t17 = R([vbslq_u32(t19[0], t33[0], t17[0])]);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35: R<1> = R([vmulq_u32(t34[0], x11[0])]);
	let t36: R<1> = R([vaddq_u32(x7[0], t35[0])]);
	let t37 = idac1e0f63776b4cc(l, lid0, live, t36, x8);
	let t38 = i405ef4b22f35df6b(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
	x13 = R([t38[0]]);
	let t39: R<1> = R([vmulq_u32(t34[0], x10[0])]);
	x14 = R([vaddq_u32(x7[0], t39[0])]);
	x15 = R([vandq_u32(x3[0], t9[0])]);
	x16 = 9259542123273814144u64;
	let t40: R<1> = R([x15[0]]);
	x17 = cat_w(t40, Z1) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t41 = live;
	loop {
		let t42: R<1> = R([vcltq_u32(x19[0], x13[0])]);
		t41 = R([vandq_u32(t41[0], t42[0])]);
		if !any(&t41) { break; }
		let t43: R<1> = R([vaddq_u32(x14[0], x19[0])]);
		let t44: R<1>;
		let t45 = bits(&t41);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t48 = [0u32; 16];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t46[j], t47[j]);
				t48[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
		} else {
			t44 = idac1e0f63776b4cc(l, lid0, t41, t43, x8);
		}
		x20 = i405ef4b22f35df6b(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
		let t51 = x20 | splat64(x16);
		let t52 = x17 & splat64(!x16);
		x21 = t51 - t52;
		let t53: R<2> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t54 = t53 & x17;
		let t55 = x20 ^ x17;
		let t56 = !t55;
		let t57 = !x21;
		let t58 = t56 & t57;
		let t59 = t54 | t58;
		x22 = splat64(x16) & t59;
		x23 = R([vsubq_u32(x13[0], x19[0])]);
		let t60 = splat(8u32);
		let t61: R<1> = R([vcgeq_u32(x23[0], t60[0])]);
		let mut t62 = Z2;
		let t63: R<1> = R([vandq_u32(t41[0], t61[0])]);
		let t64: R<1> = R([vbicq_u32(t41[0], t61[0])]);
		{
			t62 = R(core::array::from_fn(|r| vbslq_u32(t63[0], x22[r], t62[r])));
		}
		{
			let t65: R<1> = R([vmulq_u32(t60[0], x23[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = shlv64(splat64(1u64), t66);
			let t68 = t67 - splat64(1u64);
			let t69 = x22 & t68;
			t62 = R(core::array::from_fn(|r| vbslq_u32(t64[0], t69[r], t62[r])));
		}
		let t70: R<1>;
		let t71 = bits(&t41);
		if t71.count_ones() <= 2 {
			let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t62);
			let mut t73 = [0u32; 16];
			let mut t74 = t71;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i810d938260f55650(l, lid0, splat(u32::MAX), (t72[16 + j] as u64) << 32 | t72[j] as u64);
				t73[j] = t75;
			}
			t70 = core::mem::transmute::<[u32; 16], R<1>>(t73);
		} else {
			t70 = i20c3911fd564d54f(l, lid0, t41, t62);
		}
		let t76: R<1> = R([vaddq_u32(x18[0], t70[0])]);
		x18 = R([vbslq_u32(t41[0], t76[0], x18[0])]);
		let t77: R<1> = R([vandq_u32(t41[0], live[0])]);
		x19 = R([vaddq_u32(x19[0], t60[0])]);
	}
	x12 = x18;
	let t78 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<1> = R([vshlq_u32(t78[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t80 = splat(15u32);
	x24 = R([vandq_u32(t79[0], t80[0])]);
	let t81 = splat(1u32);
	let t82: R<1> = R([vsubq_u32(x10[0], t81[0])]);
	let t83: R<1> = R([vmulq_u32(t34[0], t82[0])]);
	let t84: R<1> = R([vaddq_u32(x7[0], t83[0])]);
	let t85 = idac1e0f63776b4cc(l, lid0, live, t84, x8);
	let t86 = i405ef4b22f35df6b(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = R([t86[0]]);
	let t87: R<1> = R([vaddq_u32(x14[0], x25[0])]);
	let t88: R<1> = R([vmulq_u32(x12[0], x24[0])]);
	let t89: R<1> = R([vaddq_u32(t87[0], t88[0])]);
	x26 = idac1e0f63776b4cc(l, lid0, live, t89, x8);
	let t90 = i405ef4b22f35df6b(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = i021962cfc8765814(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `ch_chain_words`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e6586e8d9e5d107(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 12u32.wrapping_add(8u32.wrapping_mul(x0.wrapping_add(1u32))).wrapping_add(4u32.wrapping_mul(x1.wrapping_add(x2)));
	return res;
}

/// `ch_steps`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e732bb0c433a34c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>) -> [[u8; 208]; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: [[u8; 208]; 16] = [[0u8; 208]; 16];
	if !any(&live) { return res; }
	let t0 = i4c9f629ea6ab4098(l, lid0, live, a0, a1, 0u32, x1, 1u32, x2);
	for j in 0..16 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `one_chunk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8c38cba9212e07(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `k0_relation`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eb05621b6a40d21(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i407712e04a9c783a(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t9[0], x1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t10 = splat(3u32);
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
			t9 = R([vandq_u32(t9[0], live[0])]);
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = R([vandq_u32(t9[0], t11[0])]);
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t15 = [0u32; 32];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[16 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			let t19: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
			let t20: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
			let t21 = cat_w(lo(t19), lo(t20));
			let t22 = splat64(x0b as usize as u64) + t21;
			let t23 = cat_w(lo(t22), hi(t22));
			t12 = i2e36442fbb214c05(l, lid0, live, t23, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `packed_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eed04bc3e56aedf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = ic9c37b461257cb30(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = iba4b1aab4d86ce52(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = ic9c37b461257cb30(l, lid0, live, x0, 0u32);
	x4 = iba4b1aab4d86ce52(l, lid0, live, t0, x1);
	x5 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `sk_sign`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ef947b75eb11bf3(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0: i32;
	if ((((x0) & (1u64))) == (0u64)) {
		t0 = 1i32;
	} else {
		t0 = -1i32;
	}
	res = t0;
	return res;
}

/// `wn_vbytes`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f1532ba43a6db21(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vaddq_u32(x0[0], t0[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vmulq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	res = R([vaddq_u32(t4[0], t2[0])]);
	return res;
}

/// `work_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f1df5d194b99a0f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 16] {
	let mut x2_0: *const u8 = core::ptr::null();
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60] = [Z1; 15];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	let t1 = splat(64u32);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = splat(1u32);
	let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
	x2_12 = R([vshlq_u32(t4[0], vdupq_n_s32(-6))]);
	x3 = t1;
	x2_16 = x3;
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(x3[0], t6[0])]);
	x3 = icf62698554079511(l, lid0, live, t7);
	x2_20 = x3;
	let t8: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t9: R<1> = R([vaddq_u32(x3[0], t8[0])]);
	x3 = icf62698554079511(l, lid0, live, t9);
	x2_24 = x3;
	let t10: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x3 = icf62698554079511(l, lid0, live, t11);
	x2_28 = x3;
	let t12: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t13: R<1> = R([vmulq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vaddq_u32(x3[0], t13[0])]);
	x3 = icf62698554079511(l, lid0, live, t14);
	x2_32 = x3;
	let t15: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t16: R<1> = R([vmulq_u32(t5[0], t15[0])]);
	let t17: R<1> = R([vaddq_u32(x3[0], t16[0])]);
	x3 = icf62698554079511(l, lid0, live, t17);
	x2_36 = x3;
	let t18: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t19: R<1> = R([vaddq_u32(x3[0], t18[0])]);
	x3 = icf62698554079511(l, lid0, live, t19);
	x2_40 = x3;
	let t20: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t21: R<1> = R([vaddq_u32(x3[0], t20[0])]);
	x3 = icf62698554079511(l, lid0, live, t21);
	x2_44 = x3;
	let t22: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t23: R<1> = R([vaddq_u32(x3[0], t22[0])]);
	x3 = icf62698554079511(l, lid0, live, t23);
	x2_48 = x3;
	let t24: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t25: R<1> = R([vmulq_u32(t5[0], t24[0])]);
	let t26: R<1> = R([vaddq_u32(x3[0], t25[0])]);
	x3 = icf62698554079511(l, lid0, live, t26);
	x2_52 = x3;
	let t27: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t28: R<1> = R([vaddq_u32(x3[0], t27[0])]);
	x3 = icf62698554079511(l, lid0, live, t28);
	x2_56 = x3;
	let t29: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t30: R<1> = R([vmulq_u32(t5[0], t29[0])]);
	let t31: R<1> = R([vaddq_u32(x3[0], t30[0])]);
	x3 = icf62698554079511(l, lid0, live, t31);
	x2_60 = x3;
	let mut t32 = [[0u8; 64]; 16];
	let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x2_16);
	let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x2_20);
	let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x2_24);
	let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x2_28);
	let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x2_32);
	let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x2_36);
	let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x2_40);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x2_44);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x2_48);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x2_52);
	let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x2_56);
	let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x2_60);
	for j in 0..16 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t46[j]); }
	for j in 0..16 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `ic_data`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f64ced9b7cb9384(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fbb44026aad2898(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x33 = [[0u8; 24]; 16];
	let mut x37 = [[0u8; 128]; 16];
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
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x34, mut x35, mut x36, mut x38, mut x39] = [Z1; 14];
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
			x19 = i07d0154cb42a5f54(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z1;
			let t22 = i5eb6b67aede8ef98(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			let t26 = splat(x17);
			x20 = i3268e3e4b94dcb0a(l, lid0, live, t25, t24, t26);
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
			let t35 = iaee43e8af940c893(l, lid0, live, x11, x14, x15, t0, x17);
			let t36 = splat(4294967295u32);
			x24 = R([vcneq_u32(t35[0], t36[0])]);
			x25 = i4b5fb13f2896aad5(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t37 = i135269e6708c9b2b(l, lid0, live, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25);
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
					let t49 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
					let mut t50 = [0u32; 16];
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8);
						t50[j] = t52;
					}
					t47 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t47 = i37864869d0862691(l, lid0, t39, x29);
				}
				x30 = t47;
				let t53: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t54: R<1> = R([vandq_u32(t39[0], t53[0])]);
				{
					let t55 = iota(x10.wrapping_add(1u32));
					let t56 = i7de927e637aaac8c(l, lid0, t54, x29, t21, t55);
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
						let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
						let mut t63 = [0u32; 16];
						let mut t64 = t61;
						while t64 != 0 {
							let j = t64.trailing_zeros() as usize;
							t64 &= t64 - 1;
							let t65 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t62[j]);
							t63[j] = t65;
						}
						t60 = core::mem::transmute::<[u32; 16], R<1>>(t63);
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
							let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
							let mut t70 = [0u32; 16];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t69[j]);
								t70[j] = t72;
							}
							t67 = core::mem::transmute::<[u32; 16], R<1>>(t70);
						} else {
							t67 = ifbdf1c5eaa55e07d(l, lid0, t66, x11, x20);
						}
						let t73 = splat(x32);
						let t74: R<1> = R([vcltq_u32(t73[0], t67[0])]);
						t66 = R([vandq_u32(t66[0], t74[0])]);
						if !any(&t66) { break; }
						let t75 = splat(x32);
						let t76 = ibbbae3c54b3d59bc(l, lid0, t66, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, t75);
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
					let t85 = id3be3e41f7504e89(l, lid0, t82, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25, t84, x17, x18);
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
			let t93 = i29b3c1dbefb5a837(l, lid0, live, x11, x14, x15, t0, x17, x18, x33.as_mut_ptr() as *const u8, 0u32);
			let t94: R<1> = R([vandq_u32(live[0], t93[0])]);
			if any(&t94) {
				i7d5052ea1a26d23e(l, lid0, t94, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, x16, t0, x20, x33.as_mut_ptr() as *const u8, 0u32, x17, x18);
			}
			let t95 = i4abf703d0837b218(l, lid0, live, x11, x20);
			let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
			if any(&t96) {
				let t97 = splat(4u32);
				let t98: R<1> = R([vmulq_u32(t97[0], x26[0])]);
				let t99 = splat(1u32);
				let t100: R<1> = R([vaddq_u32(t98[0], t99[0])]);
				let t101: R<1> = R([vmulq_u32(t97[0], t100[0])]);
				let t102 = splat(384u32);
				let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
				let t104 = sx64(x23);
				let t105: R<1>;
				let t106 = bits(&t96);
				if t106.count_ones() <= 2 {
					let t107 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let mut t108 = [0u32; 16];
					let mut t109 = t106;
					while t109 != 0 {
						let j = t109.trailing_zeros() as usize;
						t109 &= t109 - 1;
						let t110 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t107[j]);
						t108[j] = t110;
					}
					t105 = core::mem::transmute::<[u32; 16], R<1>>(t108);
				} else {
					t105 = ifbdf1c5eaa55e07d(l, lid0, t96, x11, x20);
				}
				let t111 = ibbbae3c54b3d59bc(l, lid0, t96, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, t105);
				let t112 = t104 * t111;
				i9443e2fc8980829b(l, lid0, t96, x16, t103, t112);
				x34 = R([vbslq_u32(t96[0], x27[0], x34[0])]);
			}
			let t113: R<1> = R([vbicq_u32(live[0], t95[0])]);
			if any(&t113) {
				let t114: R<1> = R([vbicq_u32(t113[0], x24[0])]);
				let mut t115: R<1> = x24;
				if any(&t114) {
					let t116: R<1>;
					let t117 = bits(&t114);
					if t117.count_ones() <= 2 {
						let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let mut t119 = [0u32; 16];
						let mut t120 = t117;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x11, t118[j]);
							t119[j] = if t121 { u32::MAX } else { 0 };
						}
						t116 = core::mem::transmute::<[u32; 16], R<1>>(t119);
					} else {
						t116 = ib5adf6aca5ead13e(l, lid0, t114, x11, x20);
					}
					t115 = R([vbslq_u32(t114[0], t116[0], t115[0])]);
				}
				let t122: R<1> = R([vandq_u32(t113[0], t115[0])]);
				{
					let t123 = splat(4u32);
					let t124: R<1> = R([vmulq_u32(t123[0], x26[0])]);
					let t125 = splat(1u32);
					let t126: R<1> = R([vaddq_u32(t124[0], t125[0])]);
					let t127: R<1> = R([vmulq_u32(t123[0], t126[0])]);
					let t128: R<1> = R([t127[0]]);
					let t129 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t128, Z1);
					let t130 = cat_w(lo(t129), hi(t129));
					let t131 = i0ea53484ad1218db(l, lid0, t122, t130, x23);
					x34 = R([vbslq_u32(t122[0], x27[0], x34[0])]);
				}
				let t132: R<1> = R([vbicq_u32(t113[0], t115[0])]);
				if any(&t132) {
					let t133 = splat(2147483647u32);
					x35 = R([vandq_u32(x25[0], t133[0])]);
					let t134 = splat(x18.wrapping_mul(8u32));
					let t135: R<1> = R([vaddq_u32(t134[0], x35[0])]);
					let t136: R<1>;
					let t137 = bits(&t132);
					if t137.count_ones() <= 2 {
						let t138 = core::mem::transmute::<R<1>, [u32; 16]>(t135);
						let mut t139 = [0u32; 16];
						let mut t140 = t137;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t138[j]);
							t139[j] = if t141 { u32::MAX } else { 0 };
						}
						t136 = core::mem::transmute::<[u32; 16], R<1>>(t139);
					} else {
						let t142 = splat64(x14 as usize as u64);
						t136 = i34384edc517d1117(l, lid0, t132, t142, t135);
					}
					x36 = t136;
					let t143: R<1> = R([vandq_u32(t132[0], x36[0])]);
					if any(&t143) {
						let t144 = splat(4u32);
						let t145: R<1> = R([vmulq_u32(t144[0], x26[0])]);
						let t146: R<1> = R([vaddq_u32(t145[0], t32[0])]);
						let t147: R<1> = R([vmulq_u32(t144[0], t146[0])]);
						let t148 = i6f046c052bf3b68c(l, lid0, t143, arg0, x11, x14, t30.as_ptr(), x15, x10);
						let t149: R<1> = R([t148[0]]);
						let t150: R<1> = R([vsubq_u32(t36[0], t149[0])]);
						let t151: R<1> = R([t147[0]]);
						let t152 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t151, Z1);
						let t153 = cat_w(lo(t152), hi(t152));
						let t154 = if5155aa0a9a14fc5(l, lid0, t143, t153, t150);
					}
					let t155: R<1> = R([vmvnq_u32(x27[0])]);
					let t156: R<1> = R([vandq_u32(t132[0], t155[0])]);
					{
						let t157 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x34 = R([vbslq_u32(t156[0], t157[0], x34[0])]);
					}
					let t158: R<1> = R([vbicq_u32(t132[0], t155[0])]);
					if any(&t158) {
						let t159 = splat(if (t30.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						let t160: R<1> = R([vandq_u32(x36[0], t159[0])]);
						let t161: R<1> = R([vandq_u32(t158[0], t160[0])]);
						if any(&t161) {
							x38 = ief033f9faa5e329c(l, lid0, t161, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x37.as_mut_ptr() as *const u8, 0u32);
							let t162 = splat64(arg0 as usize as u64);
							let t163 = splat64(x14 as usize as u64);
							x39 = ice10f20afac15ce2(l, lid0, t161, t162, t163, t30.as_ptr(), x35, x37.as_mut_ptr() as *const u8, 0u32, x38);
							let t164 = splat(0i32 as u32);
							let t165: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t164[0]))]);
							let t166: R<1> = R([vandq_u32(t161[0], t165[0])]);
							{
								let t167: R<1> = R([vceqq_u32(x39[0], t21[0])]);
								x34 = R([vbslq_u32(t166[0], t167[0], x34[0])]);
							}
							let t168: R<1> = R([vbicq_u32(t161[0], t165[0])]);
							if any(&t168) {
								let t169: R<1> = R([vceqq_u32(x39[0], t21[0])]);
								let t170: R<1> = R([vandq_u32(t168[0], t169[0])]);
								if any(&t170) {
									let t171: R<1> = R([vceqq_u32(x19[0], t36[0])]);
									let t172: R<1> = R([vbicq_u32(t170[0], t171[0])]);
									let mut t173: R<1> = t171;
									if any(&t172) {
										let t174 = i8989df5b0d0f9b80(l, lid0, t172, arg0, x14, x16, x26, x38, x19);
										let t175: R<1> = R([vceqq_u32(t174[0], t36[0])]);
										t173 = R([vbslq_u32(t172[0], t175[0], t173[0])]);
									}
									x34 = R([vbslq_u32(t170[0], t173[0], x34[0])]);
								}
								let t176: R<1> = R([vbicq_u32(t168[0], t169[0])]);
								if any(&t176) {
									let t177 = splat(2147483648u32);
									let t178: R<1> = R([vandq_u32(x39[0], t177[0])]);
									let t179: R<1> = R([vceqq_u32(t178[0], t21[0])]);
									let t180: R<1> = R([vandq_u32(t176[0], t179[0])]);
									let mut t181: R<1> = t179;
									if any(&t180) {
										let t182: R<2>;
										let t183 = bits(&t180);
										if t183.count_ones() <= 2 {
											let t184 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
											let mut t185 = [0u32; 32];
											let mut t186 = t183;
											while t186 != 0 {
												let j = t186.trailing_zeros() as usize;
												t186 &= t186 - 1;
												let t187 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, t30.as_ptr(), t184[j]);
												let t188: u64 = t187 as usize as u64;
												t185[j] = t188 as u32;
												t185[16 + j] = (t188 >> 32) as u32;
											}
											t182 = core::mem::transmute::<[u32; 32], R<2>>(t185);
										} else {
											let t189 = splat64(arg0 as usize as u64);
											t182 = ia11c67cc13ec0d66(l, lid0, t180, t189, t30.as_ptr(), x35);
										}
										let t190 = splat(268435455u32);
										let t191: R<1> = R([vandq_u32(x39[0], t190[0])]);
										let t192 = splat(1u32);
										let t193: R<1> = R([vsubq_u32(t191[0], t192[0])]);
										let t194: R<1>;
										let t195 = bits(&t180);
										if t195.count_ones() <= 2 {
											let t196 = core::mem::transmute::<R<2>, [u32; 32]>(t182);
											let t197 = core::mem::transmute::<R<1>, [u32; 16]>(t193);
											let mut t198 = [0u32; 16];
											let mut t199 = t195;
											while t199 != 0 {
												let j = t199.trailing_zeros() as usize;
												t199 &= t199 - 1;
												let t200 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t196[16 + j] as u64) << 32 | t196[j] as u64) as usize as *const u8, t197[j]);
												t198[j] = t200 as u32;
											}
											t194 = core::mem::transmute::<[u32; 16], R<1>>(t198);
										} else {
											t194 = i1c16358baa90b734(l, lid0, t180, t182, t193);
										}
										let t201: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t194[0]), vreinterpretq_s32_u32(t164[0]))]);
										t181 = R([vbslq_u32(t180[0], t201[0], t181[0])]);
									}
									x34 = R([vbslq_u32(t176[0], t181[0], x34[0])]);
								}
							}
						}
						let t202: R<1> = R([vbicq_u32(t158[0], t160[0])]);
						if any(&t202) {
							let t203: R<1> = R([vceqq_u32(x19[0], t36[0])]);
							let t204: R<1> = R([vbicq_u32(t202[0], t203[0])]);
							let mut t205: R<1> = t203;
							if any(&t204) {
								let t206: R<1>;
								let t207 = bits(&t204);
								if t207.count_ones() <= 2 {
									let t208 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
									let mut t209 = [0u32; 16];
									let mut t210 = t207;
									while t210 != 0 {
										let j = t210.trailing_zeros() as usize;
										t210 &= t210 - 1;
										let t211 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t208[j]);
										t209[j] = t211;
									}
									t206 = core::mem::transmute::<[u32; 16], R<1>>(t209);
								} else {
									let t212 = splat64(x11 as usize as u64);
									t206 = i6b371e870e33c626(l, lid0, t204, t212, x20);
								}
								let t213 = i8989df5b0d0f9b80(l, lid0, t204, arg0, x14, x16, x26, t206, x19);
								let t214: R<1> = R([vcneq_u32(t213[0], t36[0])]);
								let t215 = splat(0i32 as u32);
								let t216: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t215[0]))]);
								let t217: R<1> = R([vshrq_n_u32::<31>(t214[0])]);
								let t218: R<1> = R([vshrq_n_u32::<31>(t216[0])]);
								let t219: R<1> = R([vceqq_u32(t217[0], t218[0])]);
								t205 = R([vbslq_u32(t204[0], t219[0], t205[0])]);
							}
							x34 = R([vbslq_u32(t202[0], t205[0], x34[0])]);
						}
					}
				}
			}
			let t220: R<1> = R([vmvnq_u32(x34[0])]);
			let t221: R<1> = R([vandq_u32(live[0], t220[0])]);
			{
				let t222: R<1>;
				let t223 = bits(&t221);
				if t223.count_ones() <= 2 {
					let mut t224 = [0u32; 16];
					let mut t225 = t223;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t224[j] = t226;
					}
					t222 = core::mem::transmute::<[u32; 16], R<1>>(t224);
				} else {
					let t227 = splat64(x15 as usize as u64);
					t222 = i5eb6b67aede8ef98(l, lid0, t221, t227, t0, t12);
				}
				let t228 = splat(1879048191u32);
				let t229 = words1(t222);
				stj_u32(t221, t228, |j| (x15 as *mut u8).add(t229[j] as usize * 1));
			}
		}
	}
}

/// `text_ascii`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ff7f83863c5fd9d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i5a8e63d4f8652547(l, lid0, live, x1.wrapping_add(x3), x2);
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0258b23b88fe267(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 120);
		let t11 = splat(8u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t13: R<1> = R([vaddq_u32(t12[0], t5[0])]);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(480u32);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t10 + cat_w(t18, Z1);
		x8 = lda_u32(t19, t7);
		let t20: R<1>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t24 = [0u32; 16];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 120);
		let t29: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t30: R<1> = R([vaddq_u32(t29[0], t2[0])]);
		let t31: R<1> = R([vmulq_u32(t14[0], t30[0])]);
		let t32: R<1> = R([vaddq_u32(t16[0], t31[0])]);
		let t33: R<1> = R([t32[0]]);
		let t34 = t28 + cat_w(t33, Z1);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37: R<1> = R([vcltq_u32(t36[0], x6[0])]);
			t35 = R([vandq_u32(t35[0], t37[0])]);
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i8397c2d7e5343f27(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42: R<1> = R([vandq_u32(t35[0], t41[0])]);
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t42[0], t43[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t44: R<1> = R([vandq_u32(t35[0], live[0])]);
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = R([vandq_u32(t35[0], live[0])]);
		}
		let t46: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t46[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], t46[0])]);
		}
	}
	if any(&live) {
		let t48: R<2>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t52 = [0u32; 32];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t50[16 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[16 + j] = (t55 >> 32) as u32;
			}
			t48 = core::mem::transmute::<[u32; 32], R<2>>(t52);
		} else {
			t48 = id493316f453e935e(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59: R<1> = R([vcltq_u32(t58[0], x6[0])]);
			t57 = R([vandq_u32(t57[0], t59[0])]);
			if !any(&t57) { break; }
			let t60: R<2>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t64 = [0u32; 32];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[16 + j] = (t67 >> 32) as u32;
				}
				t60 = core::mem::transmute::<[u32; 32], R<2>>(t64);
			} else {
				let t68 = splat(x13);
				t60 = ida10d64194e4ab8c(l, lid0, t57, x12, x7, t68);
			}
			let t69 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71: R<1> = R([vandq_u32(t57[0], t70[0])]);
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t71[0], t72[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
			let t73: R<1> = R([vandq_u32(t57[0], live[0])]);
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = R([vandq_u32(t57[0], live[0])]);
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t75[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `seq_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia03328262e046c91(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i9ba738eded492048(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13: R<1> = R([vcgeq_u32(t11[0], t12[0])]);
		let t14 = ibe1f146320daeb4e(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let mut t20 = [0u32; 32];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), t17[j], ((t18[16 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[16 + j] = (t23 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t20);
		} else {
			t15 = ie95de5869cc4d87b(l, lid0, t6, t9, x3, t14);
		}
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t15[r], t5[r])));
	}
	{
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x3[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `wv_adder`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia06e5af14cd1ace5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iee1d838fefbc5380(l, lid0, live, x0, x1);
	x3 = (x0.wrapping_add((t0.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't1: loop {
		if !(x4 <= x3) { break; }
		x5 = i6c26bb9a131a7cc4(l, lid0, live, x0, x1, x4);
		let t2 = ic5dbd219deeb38f0(l, lid0, live, x0, x5);
		if ((t2) == (x2)) {
			res = x5;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `i128_lt`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia093cc804de6ba16(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 88);
	let t16 = lt64(t13, t15);
	let t17: R<1> = R([vandq_u32(t11[0], t16[0])]);
	res = R([vorrq_u32(t6[0], t17[0])]);
	return res;
}

/// `rr_leaf`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0ae08ff58b733a9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = id77046b3817b50c4(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i83c2795d7adc6a05(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = i83c2795d7adc6a05(l, lid0, t2, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
		}
		let t9 = splat(4294967295u32);
		let t10: R<1> = R([vceqq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `wave_head_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0be9a22b5dc95b2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i83f656a06270983a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i83f656a06270983a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_pscan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0eef72c36aebe12(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4a0d388e267783c3(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a0d388e267783c3(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_derived`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1123f684fd932c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = 0u32;
	x3 = i7054678da36b5b17(l, lid0, live, a1, a0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 < x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = i3d50bbc1402ec244(l, lid0, t0, a1, a0, x2);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		let mut t4: R<1> = t2;
		if any(&t3) {
			let t5 = iae91517f75f7df19(l, lid0, t3, a1, a0, x2, 2u32);
			let t6 = eq64(t5, x1);
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fx_runs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia11c67cc13ec0d66(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a1);
	let t1: R<1> = R([vaddq_u32(t0[0], x2[0])]);
	let t2 = ix_on(live, t1);
	let t3 = a0 as *const u32;
	let mut t4 = Z1;
	let t5 = words1(t2);
	t4 = ldj_u32(|j| t3.add(t5[j] as usize) as *const u8);
	res = i24e21c856eda1733(l, lid0, live, x0, t4);
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia164951a65642296(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iaf134c135859aca2(l, lid0, live, x0, &mut (*x1), x2);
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

/// `semi_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia169f19112152c35(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: bool = false;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z1; 25];
	let [mut x26, mut x42] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = iba981afb3b278e7a(l, lid0, splat(u32::MAX), arg2);
	let t1 = i4ecaf2ebb6448d25(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let mut t4: bool = x5 != (0u64 as u64 as usize as *const u8);
	if t4 {
		t4 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	}
	x13 = t4;
	let t5 = i43d14417e5c076d2(l, lid0, arg0, t0.as_ptr());
	let t6 = i43d14417e5c076d2(l, lid0, arg0, t1.as_ptr());
	let t7: u32;
	if x12 {
		t7 = (t5.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t7 = 0u32;
	}
	x16 = t7;
	let mut t8: bool = x2;
	if t8 {
		let mut t9: bool = x13;
		if !t9 {
			let mut t10: bool = x12;
			if t10 {
				t10 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
			}
			t9 = t10;
		}
		t8 = t9;
	}
	let t11: u32;
	if t8 {
		t11 = (t6.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t11 = 0u32;
	}
	x17 = t11;
	let mut t12: bool = x12;
	if t12 {
		t12 = x2;
	}
	let mut t13: bool = t12;
	if t13 {
		t13 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
	}
	x18 = t13;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t14 = Z1;
	x20 = t14;
	x21 = t14;
	x22 = x6;
	loop {
		let t15 = iota(x22);
		let t16 = splat(x16);
		let t17: R<1> = R([vcltq_u32(t15[0], t16[0])]);
		if !all(&t17) { break; }
		x24 = i5ac47a3bdf59cfdc(l, lid0, splat(u32::MAX), arg0, t5.as_ptr(), t15);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x24[0], t18[0])]);
		let mut t20: R<1> = t19;
		if any(&t19) {
			let t21 = i3e715e16f650691c(l, lid0, t19, arg0, arg2, x2, x24, &mut x23);
			let t22 = splat(0i32 as u32);
			let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
			t20 = R([vbslq_u32(t19[0], t23[0], t20[0])]);
		}
		let mut t24 = Z1;
		let t25: R<1> = R([vmvnq_u32(t20[0])]);
		{
			let t26 = splat(1u32);
			t24 = R([vbslq_u32(t20[0], t26[0], t24[0])]);
		}
		{
			t24 = R([vbslq_u32(t25[0], t14[0], t24[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t24[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let mut t27 = live;
	loop {
		let t28 = iota(x22);
		let t29 = splat(x16);
		let t30: R<1> = R([vcltq_u32(t28[0], t29[0])]);
		t27 = R([vandq_u32(t27[0], t30[0])]);
		if !any(&t27) { break; }
		x24 = i5ac47a3bdf59cfdc(l, lid0, t27, arg0, t5.as_ptr(), t28);
		let t31 = splat(4294967295u32);
		let t32: R<1> = R([vcneq_u32(x24[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(t27[0], t32[0])]);
		let mut t34: R<1> = t32;
		if any(&t33) {
			let t35 = i3e715e16f650691c(l, lid0, t33, arg0, arg2, x2, x24, &mut x23);
			let t36 = splat(0i32 as u32);
			let t37: R<1> = R([vcneq_u32(t35[0], t36[0])]);
			t34 = R([vbslq_u32(t33[0], t37[0], t34[0])]);
		}
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t27[0], t34[0])]);
		let t40: R<1> = R([vbicq_u32(t27[0], t34[0])]);
		{
			let t41 = splat(1u32);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], t14[0], t38[0])]);
		}
		let t42: R<1> = R([vaddq_u32(x20[0], t38[0])]);
		x20 = R([vbslq_u32(t27[0], t42[0], x20[0])]);
		let t43: R<1> = R([vandq_u32(t27[0], live[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let t44 = iota(x6);
	x25 = t44;
	let mut t45 = live;
	loop {
		let t46 = splat(x17);
		let t47: R<1> = R([vcltq_u32(x25[0], t46[0])]);
		t45 = R([vandq_u32(t45[0], t47[0])]);
		if !any(&t45) { break; }
		let mut t48 = Z1;
		let t49 = t6.as_ptr();
		let t50 = t1.as_ptr();
		let t51 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i463b05cc0b8d32b4(l, lid0, t45, arg0, t49, t50, t51, x25, &mut x26);
		let t52 = splat(0i32 as u32);
		let t53: R<1> = R([vceqq_u32(x27[0], t52[0])]);
		let t54: R<1> = R([vandq_u32(t45[0], t53[0])]);
		if any(&t54) {
			t48 = R([vorrq_u32(t48[0], t54[0])]);
		}
		let t55: R<1> = R([vbicq_u32(vandq_u32(t45[0], live[0]), t48[0])]);
		if any(&t55) {
			let t56: u32;
			if x13 {
				t56 = 1u32;
			} else {
				t56 = 0u32;
			}
			let t57 = splat(t56);
			let t58: R<1> = R([vaddq_u32(x21[0], t57[0])]);
			x21 = R([vbslq_u32(t55[0], t58[0], x21[0])]);
			if x18 {
				let t59 = i8c15dc3bea737a66(l, lid0, t55, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t52, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
				let t60: R<1> = R([vaddq_u32(x20[0], t59[0])]);
				x20 = R([vbslq_u32(t55[0], t60[0], x20[0])]);
			}
		}
		let t61: R<1> = R([vandq_u32(t45[0], live[0])]);
		let t62 = splat(x7);
		let t63: R<1> = R([vaddq_u32(x25[0], t62[0])]);
		x25 = R([vbslq_u32(t61[0], t63[0], x25[0])]);
	}
	let t64 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t64);
	let t65 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t65);
	if (((x6) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 15))) {
	} else {
		let t66: R<1> = R([vceqq_u32(t44[0], t14[0])]);
		let t67: R<1> = R([vandq_u32(live[0], t66[0])]);
		{
			let t68: R<1>;
			if x12 {
				let t69 = splat64(x3 as usize as u64);
				t68 = i5867f467bf142651(l, lid0, t67, t69, x20);
			} else {
				t68 = splat(4294967295u32);
			}
			let t70 = bits(&t67);
			if t70 != 0 {
			    let j = 31 - t70.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t68)[j]);
			}
			let t71: R<1>;
			if x13 {
				let t72 = splat64(x5 as usize as u64);
				t71 = i5867f467bf142651(l, lid0, t67, t72, x21);
			} else {
				t71 = splat(4294967295u32);
			}
			let t73 = bits(&t67);
			if t73 != 0 {
			    let j = 31 - t73.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t71)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t14;
	x31 = t14;
	x32 = t14;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t74 = splat(4294967295u32);
		x35 = t74;
		let t75 = iota(x34);
		let t76 = splat(x16);
		let t77: R<1> = R([vcltq_u32(t75[0], t76[0])]);
		let mut t78 = Z1;
		let t79: R<1> = R([vmvnq_u32(t77[0])]);
		if any(&t77) {
			let t80 = i5ac47a3bdf59cfdc(l, lid0, t77, arg0, t5.as_ptr(), t75);
			t78 = R([vbslq_u32(t77[0], t80[0], t78[0])]);
		}
		{
			t78 = R([vbslq_u32(t79[0], t74[0], t78[0])]);
		}
		x36 = t78;
		let t81: R<1> = R([vcneq_u32(x36[0], t74[0])]);
		let mut t82 = Z1;
		let t83: R<1> = R([vmvnq_u32(t81[0])]);
		if any(&t81) {
			let t84 = i3e715e16f650691c(l, lid0, t81, arg0, arg2, x2, x36, &mut x35);
			t82 = R([vbslq_u32(t81[0], t84[0], t82[0])]);
		}
		{
			let t85 = splat(0i32 as u32);
			t82 = R([vbslq_u32(t83[0], t85[0], t82[0])]);
		}
		x37 = t82;
		let t86 = splat(0i32 as u32);
		let t87: R<1> = R([vcneq_u32(x37[0], t86[0])]);
		let mut t88 = Z1;
		let t89: R<1> = R([vmvnq_u32(t87[0])]);
		{
			let t90 = splat(1u32);
			t88 = R([vbslq_u32(t87[0], t90[0], t88[0])]);
		}
		{
			t88 = R([vbslq_u32(t89[0], t14[0], t88[0])]);
		}
		let t91 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t88, x6, x7, arg8);
		let t92 = iota(0u32);
		x38_0 = ld_u32((t91.as_ptr() as *const u8) as *const u8, t92, 8);
		x38_4 = ld_u32((t91.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
		let t93: R<1> = R([vcneq_u32(x37[0], t86[0])]);
		let t94 = splat(x19);
		let t95: R<1> = R([vceqq_u32(x37[0], t94[0])]);
		let t96: R<1> = R([vandq_u32(t93[0], t95[0])]);
		let mut t97 = Z1;
		let t98: R<1> = R([vmvnq_u32(t96[0])]);
		{
			let t99 = splat(1u32);
			t97 = R([vbslq_u32(t96[0], t99[0], t97[0])]);
		}
		{
			t97 = R([vbslq_u32(t98[0], t14[0], t97[0])]);
		}
		let t100 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t97, x6, x7, arg8);
		x39_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t92, 8);
		x39_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
		let t101: R<1> = R([vcneq_u32(x37[0], t86[0])]);
		let t102 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t103: R<1> = R([vandq_u32(t101[0], t102[0])]);
		if any(&t103) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t104 = splat(x28);
				let t105: R<1> = R([vaddq_u32(t104[0], x30[0])]);
				let t106: R<1> = R([vaddq_u32(t105[0], x38_0[0])]);
				let t107 = splat64(arg0 as usize as u64);
				let t108 = splat(x40);
				let t109 = i35c2d45e0abb7129(l, lid0, t103, t107, x35, x36, t108);
				let t110 = bits(&t103);
				if t110.count_ones() <= 2 {
					let t111 = core::mem::transmute::<R<1>, [u32; 16]>(t106);
					let t112 = core::mem::transmute::<R<2>, [u32; 32]>(t109);
					let mut t113 = t110;
					while t113 != 0 {
						let j = t113.trailing_zeros() as usize;
						t113 &= t113 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t111[j], x40, ((t112[16 + j] as u64) << 32 | t112[j] as u64) as i64);
					}
				} else {
					let t114 = splat64(x3 as usize as u64);
					let t115 = splat(x40);
					ib268247b768f5e80(l, lid0, t103, t114, t106, t115, t109);
				}
				let t116 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t117 = splat(x28);
			let t118: R<1> = R([vaddq_u32(t117[0], x30[0])]);
			let t119: R<1> = R([vaddq_u32(t118[0], x38_0[0])]);
			let t120 = splat64(x3 as usize as u64);
			i84f4132c5a021e4d(l, lid0, t103, t120, t119, x37);
		}
		let t121: R<1> = R([vcneq_u32(x37[0], t86[0])]);
		let t122 = splat(x19);
		let t123: R<1> = R([vceqq_u32(x37[0], t122[0])]);
		let t124: R<1> = R([vandq_u32(t121[0], t123[0])]);
		if any(&t124) {
			let t125: R<1> = R([vaddq_u32(x31[0], x39_0[0])]);
			let t126 = splat64(arg0 as usize as u64);
			let t127 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t128 = i35c2d45e0abb7129(l, lid0, t124, t126, x35, x36, t127);
			let t129 = bits(&t124);
			if t129.count_ones() <= 2 {
				let t130 = core::mem::transmute::<R<1>, [u32; 16]>(t125);
				let t131 = core::mem::transmute::<R<2>, [u32; 32]>(t128);
				let mut t132 = t129;
				while t132 != 0 {
					let j = t132.trailing_zeros() as usize;
					t132 &= t132 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x4, t130[j], ((t131[16 + j] as u64) << 32 | t131[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, t124, x4, t125, t128);
			}
		}
		x30 = R([vaddq_u32(x30[0], x38_4[0])]);
		x31 = R([vaddq_u32(x31[0], x39_4[0])]);
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		if !(x41 < x17) { break; }
		x42 = splat64(0i64 as u64);
		let t133 = iota(x6.wrapping_add(x41));
		let t134 = splat(u32::MAX);
		let t135 = t6.as_ptr();
		let t136 = t1.as_ptr();
		let t137 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i463b05cc0b8d32b4(l, lid0, t134, arg0, t135, t136, t137, t133, &mut x42);
		let t138 = splat(1i32 as u32);
		let t139: R<1> = R([vceqq_u32(x43[0], t138[0])]);
		let t140: R<1> = R([vshrq_n_u32::<31>(t139[0])]);
		let t141 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t142: R<1> = R([vcneq_u32(t140[0], t141[0])]);
		let mut t143 = Z1;
		let t144: R<1> = R([vmvnq_u32(t142[0])]);
		{
			t143 = R([vbslq_u32(t142[0], t138[0], t143[0])]);
		}
		{
			let t145 = splat((-1i32) as u32);
			t143 = R([vbslq_u32(t144[0], t145[0], t143[0])]);
		}
		x44 = t143;
		let t146 = splat(0i32 as u32);
		let t147: R<1> = R([vcneq_u32(x43[0], t146[0])]);
		let t148: R<1> = R([vandq_u32(vdupq_n_u32(if x18 { u32::MAX } else { 0 }), t147[0])]);
		let mut t149 = Z1;
		let t150: R<1> = R([vmvnq_u32(t148[0])]);
		if any(&t148) {
			let t151 = i3c8a5f95d978895e(l, lid0, t148, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
			t149 = R([vbslq_u32(t148[0], t151[0], t149[0])]);
		}
		{
			t149 = R([vbslq_u32(t150[0], t14[0], t149[0])]);
		}
		x45 = t149;
		let t152: R<1> = R([vcneq_u32(x43[0], t146[0])]);
		let t153: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t152[0])]);
		let mut t154 = Z1;
		let t155: R<1> = R([vmvnq_u32(t153[0])]);
		{
			let t156 = splat(1u32);
			t154 = R([vbslq_u32(t153[0], t156[0], t154[0])]);
		}
		{
			t154 = R([vbslq_u32(t155[0], t14[0], t154[0])]);
		}
		let t157 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t154, x6, x7, arg8);
		let t158 = iota(0u32);
		x46_0 = ld_u32((t157.as_ptr() as *const u8) as *const u8, t158, 8);
		x46_4 = ld_u32((t157.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t159 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t159.as_ptr() as *const u8) as *const u8, t158, 8);
		x47_4 = ld_u32((t159.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t160 = splat(x19);
		let t161: R<1> = R([vceqq_u32(x44[0], t160[0])]);
		let mut t162 = Z1;
		let t163: R<1> = R([vmvnq_u32(t161[0])]);
		{
			t162 = R([vbslq_u32(t161[0], x45[0], t162[0])]);
		}
		{
			t162 = R([vbslq_u32(t163[0], t14[0], t162[0])]);
		}
		let t164 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t162, x6, x7, arg8);
		x48_0 = ld_u32((t164.as_ptr() as *const u8) as *const u8, t158, 8);
		x48_4 = ld_u32((t164.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t165: R<1> = R([vcneq_u32(x43[0], t146[0])]);
		let t166: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t165[0])]);
		let t167 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t168: R<1> = R([vandq_u32(t166[0], t167[0])]);
		{
			let t169 = splat(x29);
			let t170: R<1> = R([vaddq_u32(t169[0], x32[0])]);
			let t171: R<1> = R([vaddq_u32(t170[0], x46_0[0])]);
			let t172 = bits(&t168);
			if t172.count_ones() <= 2 {
				let t173 = core::mem::transmute::<R<1>, [u32; 16]>(t171);
				let t174 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
				let mut t175 = t172;
				while t175 != 0 {
					let j = t175.trailing_zeros() as usize;
					t175 &= t175 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x5, t173[j], 0u32, ((t174[16 + j] as u64) << 32 | t174[j] as u64) as i64);
				}
			} else {
				let t176 = splat64(x5 as usize as u64);
				ib268247b768f5e80(l, lid0, t168, t176, t171, t14, x42);
			}
			let t177 = splat(x29);
			let t178: R<1> = R([vaddq_u32(t177[0], x32[0])]);
			let t179: R<1> = R([vaddq_u32(t178[0], x46_0[0])]);
			let t180 = splat64(x5 as usize as u64);
			i84f4132c5a021e4d(l, lid0, t168, t180, t179, x43);
		}
		let t181: R<1> = R([vcneq_u32(x45[0], t14[0])]);
		if any(&t181) {
			let t182: *const u8;
			if ((x28) != (4294967295u32)) {
				t182 = x3;
			} else {
				t182 = 0u64 as u64 as usize as *const u8;
			}
			let t183 = splat(x28);
			let t184: R<1> = R([vaddq_u32(t183[0], x30[0])]);
			let t185: R<1> = R([vaddq_u32(t184[0], x47_0[0])]);
			let t186: R<1> = R([vaddq_u32(x31[0], x48_0[0])]);
			let t187 = i3c8a5f95d978895e(l, lid0, t181, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t182, t185, x4, t186, x19);
		}
		x32 = R([vaddq_u32(x32[0], x46_4[0])]);
		x30 = R([vaddq_u32(x30[0], x47_4[0])]);
		x31 = R([vaddq_u32(x31[0], x48_4[0])]);
		x41 = x41.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t188 = id9771dc483978ae8(l, lid0, x4, x31, x6, x7, arg8);
}

/// `consolidate_xpasses_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia191471e322e05aa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z1;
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = i6531413071c4047c(l, lid0, live, t21, 24u32, t22);
		let t23: R<1> = R([vcltq_u32(t0[0], x15[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = i951cd31b1ec4a04a(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<1>;
			let t35 = bits(&t24);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 16];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
				let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t29);
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(t31);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(t33);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					ic391731326a70e7b(l, lid0, t47, ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[16 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i6a932a09aea4f183(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48: R<1> = R([vbicq_u32(live[0], t23[0])]);
		if any(&t48) {
			let t49 = i99f166f8ee1450ae(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = i90ca076c0962a76e(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = i73380b2fb1bbd127(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = i73380b2fb1bbd127(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65: R<1> = R([vaddq_u32(t61[0], t64[0])]);
			let t66: R<1>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 16];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = ibb398414e703c345(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				t66 = iea67eccbc5506dda(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72: R<1> = R([vmulq_u32(t65[0], t66[0])]);
			let t73: R<1> = R([vsubq_u32(t0[0], x15[0])]);
			ib324a745601ff628(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `room_of_room_of_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1948fcaf33b3391(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i85c291d689c0386b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i85c291d689c0386b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_atomic_cas`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1a11fd4cae6e899(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
	let mut t3 = [0u32; 16];
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1c8b69b0997968e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = id5fca817e27ac488(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x2[0], t2[0])]);
	let t4 = id91c8f241d35c9b0(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = R([t4[0]]);
	x4 = ibec2856a1e328437(l, lid0, live, x0, x1, 76u32);
	let t5: R<1> = R([vcltq_u32(x3[0], x4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7: R<2>;
		let t8 = bits(&live);
		let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
		let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
		let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
		let mut t12 = [0u32; 32];
		let mut t13 = t8;
		while t13 != 0 {
			let j = t13.trailing_zeros() as usize;
			t13 &= t13 - 1;
			let t14 = ibda2be0d5585d43e(l, lid0, ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, 0u32, t11[j]);
			let t15: u64 = t14;
			t12[j] = t15 as u32;
			t12[16 + j] = (t15 >> 32) as u32;
		}
		t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		x5 = R([t7[0]]);
		let t16: R<1> = R([vsubq_u32(x3[0], x4[0])]);
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let mut t21 = [0u32; 16];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, 80u32);
				t21[j] = t23;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			t17 = ibec2856a1e328437(l, lid0, live, x0, x1, 80u32);
		}
		let t24: R<1> = R([vmulq_u32(t16[0], t17[0])]);
		let t25: R<1> = R([vaddq_u32(x4[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], x5[0])]);
		res = R([vbslq_u32(live[0], t26[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `chains_finish_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5917dda1294830a6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: bool = false;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: bool = false;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u32 = 0;
	let mut x64: bool = false;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x11_8: u32 = 0;
	let [mut x18, mut x22, mut x62, mut x63] = [Z1; 4];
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
		let t11 = ieaa5bd40351b21de(l, lid0, live, arg0, arg2);
		x11_8 = (t11.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i66cbcdea38c251b5(l, lid0, live, arg0, arg2);
		x14 = (x12.wrapping_add(488usize) as *const u32).read_unaligned();
		x15 = (x12.wrapping_add(504usize) as *const u32).read_unaligned();
		x16 = 0u32;
		x17 = 0u32;
		x18 = Z1;
		x19 = 0u32;
		x20 = 0u32;
		x21 = 0u32;
		x22 = splat(0i32 as u32);
		x23 = 0u32;
		x24 = 0u32;
		x25 = 0u32;
		x26 = 0u32;
		x27 = 0u32;
		x28 = 0u32;
		loop {
			if !(x28 < x13) { break; }
			x29 = 2528u32.wrapping_add(16u32.wrapping_mul(x28));
			x30 = (x12.wrapping_add((x29 as u64) as usize) as *const u32).read_unaligned();
			x31 = (x12.wrapping_add((x29.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x32 = 0i32 != 0;
			let mut t12: bool = (x12.wrapping_add((x29.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
			if t12 {
				t12 = x31 > 0u32;
			}
			if t12 {
				x33 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x30)) as u64) as usize) as *const u32).read_unaligned();
				let mut t13: bool = (x12.wrapping_add((x33.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t13 {
					t13 = ifdddf35f4f4a4756(l, lid0, live, x12, x33);
				}
				x32 = t13;
			}
			let t14: u32;
			if x32 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			(x12.wrapping_add((x29.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t14);
			let t15 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		x34 = 0u32;
		loop {
			if !(x34 < x13) { break; }
			x35 = 2528u32.wrapping_add(16u32.wrapping_mul(x34));
			let mut t16: bool = ((x12.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
			if t16 {
				t16 = i072b0bffc10558bd(l, lid0, live, x12, x13, x14, x34);
			}
			if t16 {
				(x12.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 2u32);
			}
			let t17 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		x36 = 0u32;
		loop {
			if !(x36 < x13) { break; }
			x37 = 2528u32.wrapping_add(16u32.wrapping_mul(x36));
			let t18 = i11b5aa44193b293b(l, lid0, live, x12, x36);
			let mut t19: bool = t18;
			if t19 {
				t19 = i1892acaf9b159328(l, lid0, live, x12, x13, x14, x36);
			}
			if t19 {
				(x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 8u32);
			}
			let t20 = x36;
			x36 = x36.wrapping_add(1u32);
		}
		x38 = 0u32;
		loop {
			if !(x38 < x13) { break; }
			x39 = 2528u32.wrapping_add(16u32.wrapping_mul(x38));
			if (((((x12.wrapping_add((((x39).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (8u32))) != (0u32)) {
				(x12.wrapping_add((x39.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(9u32);
			}
			let t21 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		x40 = 0u32;
		't22: loop {
			if !(x40 < x13) { break; }
			't23: {
				x41 = 2528u32.wrapping_add(16u32.wrapping_mul(x40));
				x42 = (x12.wrapping_add((x41 as u64) as usize) as *const u32).read_unaligned();
				x43 = (x12.wrapping_add((x41.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if (((x12.wrapping_add((((x41).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
					break 't23;
				}
				x44 = i632e2d36fc65f8e7(l, lid0, live, x12, x13, x14, x40);
				x45 = 0u32;
				't24: loop {
					if !(x45 < x43) { break; }
					't25: {
						x46 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x42.wrapping_add(x45))) as u64) as usize) as *const u32).read_unaligned();
						x47 = i68a0a3359dc84a1c(l, lid0, live, x12, x46);
						let mut t26: bool = x44;
						if t26 {
							t26 = x47 == 3u32;
						}
						if t26 {
							break 't25;
						}
						if ((x47) == (0u32)) {
							let t27 = x23;
							x23 = x23.wrapping_add(1u32);
						} else {
							if ((x47) == (1u32)) {
								let t28 = x24;
								x24 = x24.wrapping_add(1u32);
							} else {
								if ((x47) == (2u32)) {
									let t29 = x25;
									x25 = x25.wrapping_add(1u32);
								} else {
									let t30 = x26;
									x26 = x26.wrapping_add(1u32);
								}
							}
						}
						let mut t31: bool = x47 == 2u32;
						if t31 {
							t31 = i42d7d8ebe8a65fce(l, lid0, live, x12, x13, x14, x46);
						}
						if t31 {
							let t32 = x27;
							x27 = x27.wrapping_add(1u32);
						}
					}
					let t33 = x45;
					x45 = x45.wrapping_add(1u32);
				}
			}
			let t34 = x40;
			x40 = x40.wrapping_add(1u32);
		}
		x48 = x15;
		x49 = x48.wrapping_add(4u32.wrapping_mul(x23));
		x50 = x49.wrapping_add(4u32.wrapping_mul(x24));
		x51 = x50.wrapping_add(4u32.wrapping_mul(x25));
		x52 = 0u32;
		x53 = 0u32;
		x54 = x27;
		x55 = 0u32;
		x56 = 0u32;
		x57 = 0u32;
		't35: loop {
			if !(x57 < x13) { break; }
			't36: {
				x58 = 2528u32.wrapping_add(16u32.wrapping_mul(x57));
				x59 = (x12.wrapping_add((x58 as u64) as usize) as *const u32).read_unaligned();
				x60 = (x12.wrapping_add((x58.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				x61 = (x12.wrapping_add((x58.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x61) != (0u32)) {
					let t37 = x16;
					x16 = x16.wrapping_add(1u32);
					let t38 = i4b6dd2b37eb7f785(l, lid0, live, arg0, x11_8, x57, 0u32);
					x62 = R([t38[0]]);
					let t39 = i4b6dd2b37eb7f785(l, lid0, live, arg0, x11_8, x57, 1u32);
					x63 = R([t39[0]]);
					let t40: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x62[0]), vreinterpretq_s32_u32(x22[0]))]);
					let t41: R<1> = R([vorrq_u32(vdupq_n_u32(if x17 == 0u32 { u32::MAX } else { 0 }), t40[0])]);
					let t42: R<1> = R([vceqq_u32(x62[0], x22[0])]);
					let t43: R<1> = R([vcltq_u32(x63[0], x18[0])]);
					let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
					let t45: R<1> = R([vorrq_u32(t41[0], t44[0])]);
					let t46: R<1> = R([vandq_u32(t45[0], live[0])]);
					if any(&t46) {
						x22 = x62;
						x18 = x63;
						x17 = x61;
					}
					break 't36;
				}
				x64 = i632e2d36fc65f8e7(l, lid0, live, x12, x13, x14, x57);
				x65 = 0u32;
				't47: loop {
					if !(x65 < x60) { break; }
					't48: {
						x66 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x59.wrapping_add(x65))) as u64) as usize) as *const u32).read_unaligned();
						x67 = (x12.wrapping_add((x66.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
						x68 = x66.wrapping_add(48u32);
						x69 = i68a0a3359dc84a1c(l, lid0, live, x12, x66);
						let mut t49: bool = x64;
						if t49 {
							t49 = x69 == 3u32;
						}
						if t49 {
							break 't48;
						}
						x70 = (x12.wrapping_add((x66.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x71 = 4294967295u32;
						x72 = 0u32;
						loop {
							let mut t50: bool = x72 < 8u32;
							if t50 {
								t50 = x71 == 4294967295u32;
							}
							if !t50 { break; }
							let mut t51: bool = x70 != 0u32;
							if t51 {
								t51 = (x12.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(x72))) as u64) as usize) as *const u32).read_unaligned() == x70;
							}
							if t51 {
								x71 = x72;
							}
							let t52 = x72;
							x72 = x72.wrapping_add(1u32);
						}
						(x12.wrapping_add((x66.wrapping_add(44u32) as u64) as usize) as *mut u32).write_unaligned(x71);
						let mut t53: bool = x71 == 4294967295u32;
						if t53 {
							t53 = x69 == 0u32;
						}
						if t53 {
							let t54 = x20;
							x20 = x20.wrapping_add(1u32);
						}
						if (((x12.wrapping_add((((x66).wrapping_add(28u32)) as u64) as usize) as *const u32).read_unaligned()) > (x19)) {
							x19 = (x12.wrapping_add((x66.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						}
						let t55 = i2ade6d11fee12c5d(l, lid0, live, x12, x66);
						x21 = x21.wrapping_add(t55);
						if ((x69) == (0u32)) {
							let t56 = x52;
							x52 = x52.wrapping_add(1u32);
							(x12.wrapping_add((x48.wrapping_add(4u32.wrapping_mul(t56)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
						} else {
							if ((x69) == (1u32)) {
								let t57 = x53;
								x53 = x53.wrapping_add(1u32);
								(x12.wrapping_add((x49.wrapping_add(4u32.wrapping_mul(t57)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
							} else {
								let mut t58: bool = x69 == 2u32;
								if t58 {
									t58 = i42d7d8ebe8a65fce(l, lid0, live, x12, x13, x14, x66);
								}
								if t58 {
									let t59 = x56;
									x56 = x56.wrapping_add(1u32);
									(x12.wrapping_add((x50.wrapping_add(4u32.wrapping_mul(t59)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
								} else {
									if ((x69) == (2u32)) {
										let t60 = x54;
										x54 = x54.wrapping_add(1u32);
										(x12.wrapping_add((x50.wrapping_add(4u32.wrapping_mul(t60)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
									} else {
										let t61 = x55;
										x55 = x55.wrapping_add(1u32);
										(x12.wrapping_add((x51.wrapping_add(4u32.wrapping_mul(t61)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
									}
								}
							}
						}
						x73 = 0u32;
						loop {
							if !(x73 < x67) { break; }
							x68 = x68.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x12.wrapping_add((x68.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
							let t62 = x73;
							x73 = x73.wrapping_add(1u32);
						}
						if x64 {
							(x12.wrapping_add((x68.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x68.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() | 16777216u32);
						}
					}
					let t63 = x65;
					x65 = x65.wrapping_add(1u32);
				}
			}
			let t64 = x57;
			x57 = x57.wrapping_add(1u32);
		}
		let t65 = ic16be770673895e8(l, lid0, live, x12, x13);
		(x12.wrapping_add(476usize) as *mut u32).write_unaligned(t65);
		(x12.wrapping_add(460usize) as *mut u32).write_unaligned(x16);
		(x12.wrapping_add(496usize) as *mut u32).write_unaligned(x19);
		(x12.wrapping_add(500usize) as *mut u32).write_unaligned(x23);
		(x12.wrapping_add(504usize) as *mut u32).write_unaligned(x48);
		(x12.wrapping_add(512usize) as *mut u32).write_unaligned(x24);
		(x12.wrapping_add(516usize) as *mut u32).write_unaligned(x49);
		(x12.wrapping_add(520usize) as *mut u32).write_unaligned(x25);
		(x12.wrapping_add(524usize) as *mut u32).write_unaligned(x50);
		(x12.wrapping_add(528usize) as *mut u32).write_unaligned(x26);
		(x12.wrapping_add(532usize) as *mut u32).write_unaligned(x51);
		(x12.wrapping_add(508usize) as *mut u32).write_unaligned(x20);
		(x12.wrapping_add(536usize) as *mut u32).write_unaligned(x27);
		(x12.wrapping_add(540usize) as *mut u32).write_unaligned(x21);
		if ((x17) != (0u32)) {
			(x12.wrapping_add(464usize) as *mut u32).write_unaligned(x17);
			let t66 = bits(&live);
			if t66 != 0 {
			    let j = 31 - t66.leading_zeros() as usize;
			    (x12.wrapping_add(468usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x22)[j]);
			}
			let t67 = bits(&live);
			if t67 != 0 {
			    let j = 31 - t67.leading_zeros() as usize;
			    (x12.wrapping_add(472usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x18)[j]);
			}
		}
		(arg5.wrapping_add(103u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add(492usize) as *const u32).read_unaligned().wrapping_sub(320u32));
		if ((x16) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x17);
		}
	}
}

/// `ukl_clz64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5923df5ac12442c6(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).leading_zeros() as u64) as u32;
	return res;
}

/// `consolidate_enckeys_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59563341a7f03708(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = id47e4bae4f3c2c62(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i8940d52c41446947(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `ukl_sg_shuffle`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i598495a9c52a294f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(15u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2 = bits(&live);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(t1);
	let mut t5 = [0u32; 16];
	for j in 0..16 { let v: u32 = match Some(t4[j] as usize & 15) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = core::mem::transmute::<[u32; 16], R<1>>(t5);
	return res;
}

/// `phase_encsum`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5990b05322540f53(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let [mut x2, mut x3, mut x4] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1);
	let t1 = splat(6u32);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), t1[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let mut t3x = [0u32; 16];
	let mut t3y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t3y.as_mut_ptr().add(16 * r), t1[r]); }
	for j in 0..16 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<1> = R([vld1q_u32(t3x.as_ptr().add(0))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(96u64 as usize) as *const u8, t6, 192);
	let mut t8x = [0u32; 16];
	let mut t8y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t8x.as_mut_ptr().add(16 * r), t4[r]); vst1q_u32(t8y.as_mut_ptr().add(16 * r), t7[r]); }
	for j in 0..16 { t8x[j] = (t8x[j] as u32).checked_rem(t8y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t8x.as_ptr().add(0))]);
	let mut t9x = [0u32; 16];
	let mut t9y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t9x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t9y.as_mut_ptr().add(16 * r), t1[r]); }
	for j in 0..16 { t9x[j] = (t9x[j] as u32).checked_div(t9y[j] as u32).unwrap_or(0) as u32; }
	let t10: R<1> = R([vld1q_u32(t9x.as_ptr().add(0))]);
	let t11 = ix_on(live, t5);
	let t12 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(96u64 as usize) as *const u8, t11, 192);
	let mut t13x = [0u32; 16];
	let mut t13y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t13x.as_mut_ptr().add(16 * r), t10[r]); vst1q_u32(t13y.as_mut_ptr().add(16 * r), t12[r]); }
	for j in 0..16 { t13x[j] = (t13x[j] as u32).checked_div(t13y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t13x.as_ptr().add(0))]);
	let t14 = ix_on(live, t5);
	let t15 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 192);
	let t16 = ibc7919842fe8f80f(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t15, x4);
	let t17: R<1> = R([vcgeq_u32(x2[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	{
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t19 = i38c7001976501ebb(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x2, x3);
		let t20 = ibfccb36ed2b0fad9(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		i97cd4b63178bfbd4(l, lid0, live, x0b, x0i, t19.as_ptr() as *const u8, 0u32, t20);
	}
}

/// `clif_f16_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59910934b130bc4e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i232915115eac4db6(l, lid0, live, x0, x1, 0u32, x2.wrapping_shr(10u32 as u32));
	let t1 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, t0, x2 & 1023u32, 1u32);
	x3 = t1 as u32;
	x4 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 76u32);
	if ((x3) < (x4)) {
		res = splat(x3);
		return res;
	}
	let t2: R<2>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 32];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = ibda2be0d5585d43e(l, lid0, x0, x1, 0u32, x2);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[16 + j] = (t7 >> 32) as u32;
	}
	t2 = core::mem::transmute::<[u32; 32], R<2>>(t4);
	x5 = R([t2[0]]);
	let t8 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 80u32);
	let t9 = splat(x4.wrapping_add(x3.wrapping_sub(x4).wrapping_mul(t8)));
	res = R([vaddq_u32(t9[0], x5[0])]);
	return res;
}

/// `change_rows_change_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c04701d726f37d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4ce8aae76d67fdb1(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4ce8aae76d67fdb1(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c15114f03ac938(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	x3 = 0i32 != 0;
	x4 = 0u32;
	loop {
		let t0: u32;
		if ((x1) < (8u32)) {
			t0 = x1;
		} else {
			t0 = 8u32;
		}
		if !(x4 < t0) { break; }
		let mut t1: bool = x3;
		if !t1 {
			t1 = ((x0.wrapping_add((48u32.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32) == x2;
		}
		x3 = t1;
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t3: u32;
	if !(x3) {
		t3 = 2u32;
	} else {
		let t4: u32;
		if (((((x0.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (0u32)) {
			t4 = 1u32;
		} else {
			t4 = 0u32;
		}
		t3 = t4;
	}
	res = t3;
	return res;
}

/// `claim`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c3730dd6eb9d73(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1> = R([vaddq_u32(x5[0], x3[0])]);
		let t3 = splat(1u32);
		let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
		let t5: R<1> = R([vsubq_u32(x3[0], t3[0])]);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		x6 = R([vandq_u32(t4[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t7, Z1) + cat_w(t8, Z1);
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15: R<1> = R([vaddq_u32(x6[0], x2[0])]);
			let t16 = splat64(x4 as usize as u64);
			x7 = i7de927e637aaac8c(l, lid0, t14, t16, x5, t15);
			let t17: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t18: R<1> = R([vandq_u32(t14[0], t17[0])]);
			{
				res = R([vbslq_u32(t18[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			let t19: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `wv_terms_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59cd80ad08d379e9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> u32 {
	let mut x2: bool = false;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	x3 = 1i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < 8u32) { break; }
		let t0: u32;
		if x2 {
			t0 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t0 = 0u32;
		}
		if ((((x1.wrapping_add((((384u32).wrapping_add((8u32).wrapping_mul(x4))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(t0)) < ((x1.wrapping_add(((((384u32).wrapping_add((8u32).wrapping_mul(x4))).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned())) {
			x3 = 0i32 != 0;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t2: bool = (x1.wrapping_add(352usize) as *const u32).read_unaligned() == 1u32;
	if !t2 {
		t2 = x3;
	}
	let t3: u32;
	if t2 {
		t3 = (x0.wrapping_add(536usize) as *const u32).read_unaligned();
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `clif_rel_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59cdcb0c9f4abee9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i3475f7f6d2f9e02d(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `sk_page_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59dd0bb06de017a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = x1.wrapping_sub((x0.wrapping_add(24usize) as *const i64).read_unaligned());
	let mut t0: bool = x1 >= (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if t0 {
		t0 = x2 >= 0i64;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = x2 < 4096i64;
	}
	let t2: u32;
	if t1 {
		t2 = x2 as u32;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `po_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59dd982aeade6da8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	let t5 = ia595059848e72e75(l, lid0, live, x0, t2, t4, x2);
	let t6 = splat64(a0 as usize as u64);
	let t7 = splat(a1);
	let t8 = splat(5u32);
	res = i35c2d45e0abb7129(l, lid0, live, t6, t7, t5, t8);
	return res;
}

/// `consolidate_stats_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a061f7614d159da(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = if57ed0de0523c2c6(l, lid0, live, t0.as_ptr(), x8);
		t4 = i98854e79d964f87d(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `ch_before`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a57ff17ddeab67d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = lt64s(x0, x2);
	let t1 = eq64(x0, x2);
	let t2 = lt64s(x1, x3);
	let t3: R<1> = R([vandq_u32(t1[0], t2[0])]);
	res = R([vorrq_u32(t0[0], t3[0])]);
	return res;
}

/// `probe_open_within`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a6d14604dd241de(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(48usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x1 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x13: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x16, mut x19, mut x20, mut x21, mut x23, mut x24] = [Z1; 17];
	let mut x15 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(184usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
	x3 = Z1;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2: R<1> = R([vcltq_u32(x3[0], t1[0])]);
		let t3 = splat(a0);
		let t4: R<1> = R([vcltq_u32(x3[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(t2[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		let mut t7: R<1> = t5;
		if any(&t6) {
			let t8 = ix_on(t6, x3);
			let t9 = ld_u8(a1 as *const u8, t8, 1);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t13 = [0u32; 16];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t12[j]);
					t13[j] = t15;
				}
				t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
			} else {
				let t16 = splat64(x0 as usize as u64);
				t10 = i046cb95311d890c8(l, lid0, t6, t16, x3);
			}
			let t17: R<1> = R([vceqq_u32(t9[0], t10[0])]);
			t7 = R([vbslq_u32(t6[0], t17[0], t7[0])]);
		}
		t0 = R([vandq_u32(t0[0], t7[0])]);
		if !any(&t0) { break; }
		let t18 = x3;
		x3 = R([vsubq_u32(x3[0], t0[0])]);
	}
	let t19 = splat(x2);
	let t20: R<1> = R([vceqq_u32(x3[0], t19[0])]);
	let t21 = splat(if x2 < a0 { u32::MAX } else { 0 });
	let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
	let t23 = splat(if ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as u32) == (x0.wrapping_add(184usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
	let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		x4 = splat(a2);
		let t26 = splat(a3);
		x5 = t26;
		let mut t27 = t25;
		loop {
			let t28: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			let t29: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x6 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			let t30 = splat64(x0 as usize as u64);
			let t31 = splat(x2);
			let t32 = i72b07e6ed00a2552(l, lid0, t27, t30, x1, x6, t31);
			let t33 = splat(0i32 as u32);
			let t34: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t32[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t35: R<1> = R([vandq_u32(t27[0], t34[0])]);
			{
				let t36 = splat(1u32);
				let t37: R<1> = R([vaddq_u32(x6[0], t36[0])]);
				x4 = R([vbslq_u32(t35[0], t37[0], x4[0])]);
			}
			let t38: R<1> = R([vbicq_u32(t27[0], t34[0])]);
			{
				x5 = R([vbslq_u32(t38[0], x6[0], x5[0])]);
			}
		}
		x7 = x4;
		x5 = t26;
		let mut t39 = t25;
		loop {
			let t40: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t39 = R([vandq_u32(t39[0], t40[0])]);
			if !any(&t39) { break; }
			let t41: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x8 = R([vshlq_u32(t41[0], vdupq_n_s32(-1))]);
			let t42 = splat64(x0 as usize as u64);
			let t43 = splat(x2);
			let t44 = i72b07e6ed00a2552(l, lid0, t39, t42, x1, x8, t43);
			let t45 = splat(0i32 as u32);
			let t46: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t44[0]), vreinterpretq_s32_u32(t45[0]))]);
			let t47: R<1> = R([vandq_u32(t39[0], t46[0])]);
			{
				let t48 = splat(1u32);
				let t49: R<1> = R([vaddq_u32(x8[0], t48[0])]);
				x4 = R([vbslq_u32(t47[0], t49[0], x4[0])]);
			}
			let t50: R<1> = R([vbicq_u32(t39[0], t46[0])]);
			{
				x5 = R([vbslq_u32(t50[0], x8[0], x5[0])]);
			}
		}
		x9 = x4;
		x4 = x7;
		x5 = x9;
		let mut t51 = t25;
		loop {
			let t52: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t51 = R([vandq_u32(t51[0], t52[0])]);
			if !any(&t51) { break; }
			let t53: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x10 = R([vshlq_u32(t53[0], vdupq_n_s32(-1))]);
			let t54 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t55 = i3a009b85300785f3(l, lid0, t51, x1, x10, t54);
			let t56 = lt64s(t55, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
			let t57: R<1> = R([vandq_u32(t51[0], t56[0])]);
			{
				let t58 = splat(1u32);
				let t59: R<1> = R([vaddq_u32(x10[0], t58[0])]);
				x4 = R([vbslq_u32(t57[0], t59[0], x4[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t51[0], t56[0])]);
			{
				x5 = R([vbslq_u32(t60[0], x10[0], x5[0])]);
			}
		}
		x11 = x4;
		x5 = x9;
		let mut t61 = t25;
		loop {
			let t62: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t61 = R([vandq_u32(t61[0], t62[0])]);
			if !any(&t61) { break; }
			let t63: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x12 = R([vshlq_u32(t63[0], vdupq_n_s32(-1))]);
			let t64 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t65 = i3a009b85300785f3(l, lid0, t61, x1, x12, t64);
			let t66 = ge64s(splat64((x0.wrapping_add(200usize) as *const i64).read_unaligned() as u64), t65);
			let t67: R<1> = R([vandq_u32(t61[0], t66[0])]);
			{
				let t68 = splat(1u32);
				let t69: R<1> = R([vaddq_u32(x12[0], t68[0])]);
				x4 = R([vbslq_u32(t67[0], t69[0], x4[0])]);
			}
			let t70: R<1> = R([vbicq_u32(t61[0], t66[0])]);
			{
				x5 = R([vbslq_u32(t70[0], x12[0], x5[0])]);
			}
		}
		if any(&t25) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32); }
		if any(&t25) { (x0.wrapping_add(168usize) as *mut u32).write_unaligned(x2); }
		let t71 = bits(&t25);
		if t71 != 0 {
		    let j = 31 - t71.leading_zeros() as usize;
		    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x11)[j]);
		}
		let t72 = bits(&t25);
		if t72 != 0 {
		    let j = 31 - t72.leading_zeros() as usize;
		    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4)[j]);
		}
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t25[0], t73[0], res[0])]);
		live = R([vbicq_u32(live[0], t25[0])]);
	}
	if any(&live) {
		x13 = 0u32;
		let t74: R<1>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let mut t76 = [0u32; 16];
			let mut t77 = t75;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = id58af15ebada9a13(l, lid0, splat(u32::MAX), x1);
				t76[j] = t78;
			}
			t74 = core::mem::transmute::<[u32; 16], R<1>>(t76);
		} else {
			let t79 = id58af15ebada9a13(l, lid0, live, x1);
			t74 = splat(t79);
		}
		x14 = t74;
		let mut t80 = live;
		loop {
			let t81 = splat(x13);
			let t82: R<1> = R([vcltq_u32(t81[0], x14[0])]);
			t80 = R([vandq_u32(t80[0], t82[0])]);
			if !any(&t80) { break; }
			let mut t83 = Z1;
			let t84: R<2>;
			let t85 = bits(&t80);
			if t85.count_ones() <= 2 {
				let mut t86 = [0u32; 32];
				let mut t87 = t85;
				while t87 != 0 {
					let j = t87.trailing_zeros() as usize;
					t87 &= t87 - 1;
					let t88 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), x1, x13);
					let t89: u64 = t88 as usize as u64;
					t86[j] = t89 as u32;
					t86[16 + j] = (t89 >> 32) as u32;
				}
				t84 = core::mem::transmute::<[u32; 32], R<2>>(t86);
			} else {
				let t90 = i2c591d154bbbacce(l, lid0, t80, x1, x13);
				t84 = splat64(t90 as usize as u64);
			}
			x15 = t84;
			let t91 = addrs_w(x15, t80);
			let t92 = x15 + splat64(4u64);
			let t93: [usize; 16] = core::array::from_fn(|j| t91[j].wrapping_add(4u64 as u64 as usize));
			let t94 = ldj_u32(|j| (t93[j] as *const u8) as *const u8);
			let t95 = splat(2u32);
			let t96: R<1> = R([vceqq_u32(t94[0], t95[0])]);
			let t97 = x15 + splat64(0u64);
			let t98: [usize; 16] = core::array::from_fn(|j| t91[j].wrapping_add(0u64 as u64 as usize));
			let t99 = ldj_u32(|j| (t98[j] as *const u8) as *const u8);
			let t100 = splat(x2);
			let t101: R<1> = R([vcgtq_u32(t99[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(t96[0], t101[0])]);
			let t103: R<1> = R([vandq_u32(t80[0], t102[0])]);
			let mut t104: R<1> = t102;
			if any(&t103) {
				let t105: R<1>;
				let t106 = bits(&t103);
				if t106.count_ones() <= 2 {
					let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let mut t108 = [0u32; 16];
					let mut t109 = t106;
					while t109 != 0 {
						let j = t109.trailing_zeros() as usize;
						t109 &= t109 - 1;
						let t110 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, x2);
						t108[j] = t110;
					}
					t105 = core::mem::transmute::<[u32; 16], R<1>>(t108);
				} else {
					let t111 = splat(x2);
					t105 = i71630803d8011a34(l, lid0, t103, x15, t111);
				}
				let t112 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
				let t113: R<1> = R([vceqq_u32(t105[0], t112[0])]);
				t104 = R([vbslq_u32(t103[0], t113[0], t104[0])]);
			}
			x16 = t104;
			x17 = 0u32;
			let mut t114 = t80;
			loop {
				let t115: R<1> = R([vandq_u32(vdupq_n_u32(if x17 < x2 { u32::MAX } else { 0 }), x16[0])]);
				t114 = R([vandq_u32(t114[0], t115[0])]);
				if !any(&t114) { break; }
				let t116: R<1>;
				let t117 = bits(&t114);
				if t117.count_ones() <= 2 {
					let t118 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let mut t119 = [0u32; 16];
					let mut t120 = t117;
					while t120 != 0 {
						let j = t120.trailing_zeros() as usize;
						t120 &= t120 - 1;
						let t121 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t118[16 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, x17);
						t119[j] = t121;
					}
					t116 = core::mem::transmute::<[u32; 16], R<1>>(t119);
				} else {
					let t122 = splat(x17);
					t116 = i71630803d8011a34(l, lid0, t114, x15, t122);
				}
				let t123: R<1>;
				let t124 = bits(&t114);
				if t124.count_ones() <= 2 {
					let mut t125 = [0u32; 16];
					let mut t126 = t124;
					while t126 != 0 {
						let j = t126.trailing_zeros() as usize;
						t126 &= t126 - 1;
						let t127 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x17);
						t125[j] = t127;
					}
					t123 = core::mem::transmute::<[u32; 16], R<1>>(t125);
				} else {
					let t128 = ia5c16cbc3ac1a6ed(l, lid0, t114, x0, x17);
					t123 = splat(t128);
				}
				let t129: R<1> = R([vceqq_u32(t116[0], t123[0])]);
				x16 = R([vbslq_u32(t114[0], t129[0], x16[0])]);
				let t130: R<1> = R([vandq_u32(t114[0], live[0])]);
				let t131 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			let t132: R<1> = R([vmvnq_u32(x16[0])]);
			let t133: R<1> = R([vandq_u32(t80[0], t132[0])]);
			if any(&t133) {
				t83 = R([vorrq_u32(t83[0], t133[0])]);
			}
			let t134: R<1> = R([vbicq_u32(vandq_u32(t80[0], live[0]), t83[0])]);
			if any(&t134) {
				if any(&t134) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
				if ((x2) != (0u32)) {
					let t135 = splat64(x0 as usize as u64);
					iefbd6f1376c69a03(l, lid0, t134, t135, x15);
				} else {
					x18 = a4;
					let t136 = x15 - splat64((x18 as usize as i64) as u64);
					let t137: u64 = 1i64 as u64;
					let t138 = splat(t137 as u32);
					let t139 = splat((t137 >> 32) as u32);
					let (mut t140xl, mut t140xh, mut t140yl, mut t140yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
					vst1q_u32(t140xl.as_mut_ptr().add(0), t136[0]); vst1q_u32(t140xh.as_mut_ptr().add(0), t136[1]); vst1q_u32(t140yl.as_mut_ptr().add(0), t138[0]); vst1q_u32(t140yh.as_mut_ptr().add(0), t139[0]);
					for j in 0..16 { let q = (((t140xh[j] as u64) << 32 | t140xl[j] as u64) as i64).checked_div(((t140yh[j] as u64) << 32 | t140yl[j] as u64) as i64).unwrap_or(0) as u64; t140xl[j] = q as u32; t140xh[j] = (q >> 32) as u32; }
					let t141: R<1> = R([vld1q_u32(t140xl.as_ptr().add(0))]);
					let t142: R<1> = R([vld1q_u32(t140xh.as_ptr().add(0))]);
					let t143 = cat_w(t141, t142);
					x19 = R([t143[0]]);
					let t144 = splat(40u32);
					let t145: R<1> = R([vaddq_u32(x19[0], t144[0])]);
					let t146: R<1>;
					let t147 = bits(&t134);
					if t147.count_ones() <= 2 {
						let t148 = core::mem::transmute::<R<1>, [u32; 16]>(t145);
						let mut t149 = [0u32; 16];
						let mut t150 = t147;
						while t150 != 0 {
							let j = t150.trailing_zeros() as usize;
							t150 &= t150 - 1;
							let t151 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x18, t148[j], 4u32);
							t149[j] = t151;
						}
						t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
					} else {
						let t152 = splat64(x18 as usize as u64);
						t146 = i9b1c3f4b861184ea(l, lid0, t134, t152, t145, 4u32);
					}
					let t153 = bits(&t134);
					if t153 != 0 {
					    let j = 31 - t153.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t146)[j]);
					}
					if any(&t134) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned(0u32); }
					let t154: R<1> = R([vaddq_u32(x19[0], t144[0])]);
					let t155: R<1>;
					let t156 = bits(&t134);
					if t156.count_ones() <= 2 {
						let t157 = core::mem::transmute::<R<1>, [u32; 16]>(t154);
						let mut t158 = [0u32; 16];
						let mut t159 = t156;
						while t159 != 0 {
							let j = t159.trailing_zeros() as usize;
							t159 &= t159 - 1;
							let t160 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x18, t157[j]);
							t158[j] = t160;
						}
						t155 = core::mem::transmute::<[u32; 16], R<1>>(t158);
					} else {
						let t161 = splat64(x18 as usize as u64);
						t155 = ia794f45399d118eb(l, lid0, t134, t161, t154);
					}
					let t162 = bits(&t134);
					if t162 != 0 {
					    let j = 31 - t162.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t155)[j]);
					}
				}
				x20 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
				x21 = splat((x0.wrapping_add(164usize) as *const u32).read_unaligned());
				x22 = (x0.wrapping_add(164usize) as *const u32).read_unaligned();
				let mut t163 = t134;
				loop {
					let t164: R<1> = R([vcltq_u32(x20[0], x21[0])]);
					t163 = R([vandq_u32(t163[0], t164[0])]);
					if !any(&t163) { break; }
					let t165: R<1> = R([vaddq_u32(x20[0], x21[0])]);
					x23 = R([vshlq_u32(t165[0], vdupq_n_s32(-1))]);
					let t166: R<1>;
					let t167 = bits(&t163);
					if t167.count_ones() <= 2 {
						let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t169 = [0u32; 16];
						let mut t170 = t167;
						while t170 != 0 {
							let j = t170.trailing_zeros() as usize;
							t170 &= t170 - 1;
							let t171 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, t168[j]);
							t169[j] = t171;
						}
						t166 = core::mem::transmute::<[u32; 16], R<1>>(t169);
					} else {
						let t172 = splat64(x0 as usize as u64);
						t166 = i6f93f05bd9060bb2(l, lid0, t163, t172, x23);
					}
					let t173 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t174 = i3a009b85300785f3(l, lid0, t163, x1, t166, t173);
					let t175 = lt64s(t174, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
					let t176: R<1> = R([vandq_u32(t163[0], t175[0])]);
					{
						let t177 = splat(1u32);
						let t178: R<1> = R([vaddq_u32(x23[0], t177[0])]);
						x20 = R([vbslq_u32(t176[0], t178[0], x20[0])]);
					}
					let t179: R<1> = R([vbicq_u32(t163[0], t175[0])]);
					{
						x21 = R([vbslq_u32(t179[0], x23[0], x21[0])]);
					}
				}
				let t180 = bits(&t134);
				if t180 != 0 {
				    let j = 31 - t180.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x20)[j]);
				}
				x21 = splat(x22);
				let mut t181 = t134;
				loop {
					let t182: R<1> = R([vcltq_u32(x20[0], x21[0])]);
					t181 = R([vandq_u32(t181[0], t182[0])]);
					if !any(&t181) { break; }
					let t183: R<1> = R([vaddq_u32(x20[0], x21[0])]);
					x24 = R([vshlq_u32(t183[0], vdupq_n_s32(-1))]);
					let t184: R<1>;
					let t185 = bits(&t181);
					if t185.count_ones() <= 2 {
						let t186 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t187 = [0u32; 16];
						let mut t188 = t185;
						while t188 != 0 {
							let j = t188.trailing_zeros() as usize;
							t188 &= t188 - 1;
							let t189 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, t186[j]);
							t187[j] = t189;
						}
						t184 = core::mem::transmute::<[u32; 16], R<1>>(t187);
					} else {
						let t190 = splat64(x0 as usize as u64);
						t184 = i6f93f05bd9060bb2(l, lid0, t181, t190, x24);
					}
					let t191 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t192 = i3a009b85300785f3(l, lid0, t181, x1, t184, t191);
					let t193 = ge64s(splat64((x0.wrapping_add(200usize) as *const i64).read_unaligned() as u64), t192);
					let t194: R<1> = R([vandq_u32(t181[0], t193[0])]);
					{
						let t195 = splat(1u32);
						let t196: R<1> = R([vaddq_u32(x24[0], t195[0])]);
						x20 = R([vbslq_u32(t194[0], t196[0], x20[0])]);
					}
					let t197: R<1> = R([vbicq_u32(t181[0], t193[0])]);
					{
						x21 = R([vbslq_u32(t197[0], x24[0], x21[0])]);
					}
				}
				let t198 = bits(&t134);
				if t198 != 0 {
				    let j = 31 - t198.leading_zeros() as usize;
				    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x20)[j]);
				}
				let t199 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t134[0], t199[0], res[0])]);
				live = R([vbicq_u32(live[0], t134[0])]);
			}
			let t200: R<1> = R([vandq_u32(t80[0], live[0])]);
			let t201 = x13;
			x13 = x13.wrapping_add(1u32);
			t80 = R([vandq_u32(t80[0], live[0])]);
		}
		if any(&live) {
			let t202 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t202[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a8e63d4f8652547(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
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

/// `sk_reg`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aa00a19c3fbfef0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 56u64 as u32);
	res = R([t0[0]]);
	return res;
}

/// `cand_id`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac47a3bdf59cfdc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], x2[0])]);
		res = R([vbslq_u32(t2[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = R([vsubq_u32(x2[0], t5[0])]);
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = R([vandq_u32(t6[0], t8[0])]);
			if !any(&t6) { break; }
			let t9 = iccf92246b536d40a(l, lid0, t6, arg0, x3);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 16];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 16], R<1>>(t12);
			} else {
				let t15 = ib1c631c7e82f2595(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t17: R<1> = R([vandq_u32(t6[0], t16[0])]);
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = i847ee7071c7999f0(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20: R<1> = R([vcltq_u32(x6[0], t19[0])]);
				let mut t21 = Z1;
				let t22: R<1> = R([vandq_u32(t17[0], t20[0])]);
				let t23: R<1> = R([vbicq_u32(t17[0], t20[0])]);
				{
					t21 = R([vbslq_u32(t22[0], x6[0], t21[0])]);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
				}
				res = R([vbslq_u32(t17[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			let t25: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t25) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_hole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac83b123c673d8f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) {
	let mut x4: u32 = 0;
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x2 = if5adf496533b22be(l, lid0, live, x0);
	let t0 = Z1;
	x3 = i5eb6b67aede8ef98(l, lid0, live, x0, x1, t0);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = 4294967295u32;
		} else {
			t4 = 0u32;
		}
		let t5 = splat(4u32.wrapping_mul(x4));
		let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
		let t7: R<1> = R([t6[0]]);
		let t8 = x0 + cat_w(t7, Z1);
		let t9 = splat(t4);
		sta_u32(t8, t1, t9);
		let t10: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `house_probe_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ad6e826caee1188(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z1; 6];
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
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = id6cb6480bc2e3961(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	let t15 = Z1;
	x20 = t15;
	x21 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i1f76f9f0f2c19158(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z1;
		let t21: R<1> = R([vmvnq_u32(t19[0])]);
		{
			let t22 = splat(1u32);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t21[0], t15[0], t20[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27 = i1f76f9f0f2c19158(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t23[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t23[0], t27[0])]);
		{
			let t31 = splat(1u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			t28 = R([vbslq_u32(t30[0], t15[0], t28[0])]);
		}
		let t32: R<1> = R([vaddq_u32(x20[0], t28[0])]);
		x20 = R([vbslq_u32(t23[0], t32[0], x20[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = i5867f467bf142651(l, lid0, t37, t38, x20);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44: R<1> = t43;
		if any(&t43) {
			let t45 = i1f76f9f0f2c19158(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = R([vbslq_u32(t43[0], t45[0], t44[0])]);
		}
		let mut t46 = Z1;
		let t47: R<1> = R([vmvnq_u32(t44[0])]);
		{
			let t48 = splat(1u32);
			t46 = R([vbslq_u32(t44[0], t48[0], t46[0])]);
		}
		{
			t46 = R([vbslq_u32(t47[0], t15[0], t46[0])]);
		}
		x27 = t46;
		let t49 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
		if any(&t53) {
			let t54 = splat(x23);
			let t55: R<1> = R([vaddq_u32(t54[0], x24[0])]);
			x29 = R([vaddq_u32(t55[0], x28_0[0])]);
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<2>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 32];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[16 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
				} else {
					t56 = ibe660331f38e0100(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					let t67 = splat(x30);
					ieada0311f9031904(l, lid0, t53, t66, x29, t67, t56);
				}
				let t68 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t69: R<2>;
				let t70 = bits(&t53);
				if t70.count_ones() <= 2 {
					let mut t71 = [0u32; 32];
					let mut t72 = t70;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[16 + j] = (t74 >> 32) as u32;
					}
					t69 = core::mem::transmute::<[u32; 32], R<2>>(t71);
				} else {
					let t75 = splat64(x16 as usize as u64);
					let t76 = splat(x31);
					t69 = ida10d64194e4ab8c(l, lid0, t53, t75, t41, t76);
				}
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t79 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t78[j], 4u32.wrapping_add(x31), ((t79[16 + j] as u64) << 32 | t79[j] as u64) as i64);
					}
				} else {
					let t81 = splat64(x18 as usize as u64);
					let t82 = splat(4u32.wrapping_add(x31));
					ieada0311f9031904(l, lid0, t53, t81, x29, t82, t69);
				}
				let t83 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t84 = splat64(x18 as usize as u64);
			let t85 = splat(1i32 as u32);
			i08f29643d6b14a44(l, lid0, t53, t84, x29, t85);
		}
		if (((x26) as u64 + 15) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 15) < ((x19) as u64) {
			let t86: R<1> = R([vcneq_u32(x27[0], t15[0])]);
			let t87 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t88: R<1> = R([vandq_u32(t86[0], t87[0])]);
			let mut t89 = Z1;
			let t90: R<1> = R([vmvnq_u32(t88[0])]);
			{
				let t91 = splat(1u32);
				t89 = R([vbslq_u32(t88[0], t91[0], t89[0])]);
			}
			{
				t89 = R([vbslq_u32(t90[0], t15[0], t89[0])]);
			}
			let t92: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t93 = words1(t92);
			stjf_u32(t89, |j| (x17 as *mut u8).add(t93[j] as usize * 1));
		} else {
			let t94 = splat(x19);
			let t95: R<1> = R([vcltq_u32(t41[0], t94[0])]);
			let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
			{
				let t97: R<1> = R([vcneq_u32(x27[0], t15[0])]);
				let t98 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
				let mut t100 = Z1;
				let t101: R<1> = R([vandq_u32(t96[0], t99[0])]);
				let t102: R<1> = R([vbicq_u32(t96[0], t99[0])]);
				{
					let t103 = splat(1u32);
					t100 = R([vbslq_u32(t101[0], t103[0], t100[0])]);
				}
				{
					t100 = R([vbslq_u32(t102[0], t15[0], t100[0])]);
				}
				let t104: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t105 = words1(t104);
				stj_u32(t96, t100, |j| (x17 as *mut u8).add(t105[j] as usize * 1));
			}
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `sk_varint`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ad7abb50c6bcaf2(l: &Launch, lid0: u32, x0: *const u8) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u8 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x1 = 0u64;
	x2 = 0u32;
	't0: loop {
		if !(x2 < 64u32) { break; }
		x3 = i0f21845251b93e01(l, lid0, x0);
		x1 = x1 | (((x3 as u32) & 127u32) as u64).wrapping_shl((x2 as u64) as u32);
		if ((((((x3) as u32)) & (128u32))) == (0u32)) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
	res = 0u64;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b1c99225d1588e5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i98735690a6c407b9(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b3cdf1b7f03a38b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(40u64);
	let t5 = ia1c8b69b0997968e(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(336u32);
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([t9[0]]);
	let t11 = t1 + cat_w(t10, Z1);
	res = lda_u32(t11, live);
	return res;
}

/// `ch_step_next`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b5ab549180cda2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = x1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
	return res;
}

/// `k0_is_shape`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b828c208bfaf57e(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = eq64((*x0)[28], splat64(0i64 as u64));
	let t1: R<1> = R([vbicq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = i3e691a3cc1cf10fb(l, lid0, t1, &mut (*x0), x1);
		let t4 = splat(18u32);
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vbslq_u32(t1[0], t5[0], t2[0])]);
	}
	let t6: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		x2 = i322debb8e775abfd(l, lid0, live, &mut (*x0), x1, 2u32);
		let t8 = splat(4294967295u32);
		let t9: R<1> = R([vcneq_u32(x2[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12 = i38555f512d713716(l, lid0, t10, &mut (*x0), x2);
			let t13 = eq64(t12, (*x0)[28]);
			t11 = R([vbslq_u32(t10[0], t13[0], t11[0])]);
		}
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_encruns_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b8e940c3e463458(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `wv_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b939061065d5392(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
	let t1 = i094ffa6fb960e195(l, lid0, live, t0);
	let t2: u32;
	if t1 {
		t2 = 5u32;
	} else {
		let t3 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
		t2 = id46bae68a696b38f(l, lid0, live, t3);
	}
	res = t2;
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bb5e7c796812763(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 208]; 16];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i41ff470613f9dc09(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x5 = i73db4e1a9f328985(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x5[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t7 = t3;
		loop {
			let t8: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t7 = R([vandq_u32(t7[0], t8[0])]);
			if !any(&t7) { break; }
			let t9 = splat(x7);
			let t10 = i694e1522b53c85dd(l, lid0, t7, x0, x1, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t7[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18 = splat(4u32);
			let t19 = i694e1522b53c85dd(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = i694e1522b53c85dd(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = i694e1522b53c85dd(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = i73db4e1a9f328985(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t28[0], t29[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `seq_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bbb94840f076e1b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> [u8; 32] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(68usize) as *const u32).read_unaligned();
	let mut x3_0: u32 = 0;
	let mut x3_4: u32 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: u32 = 0;
	let mut x3_20: u32 = 0;
	let mut x3_24: u32 = 0;
	let mut x3_28: u32 = 0;
	let mut live = k;
	let mut res: [u8; 32] = [0u8; 32];
	if !any(&live) { return res; }
	let t0: u32;
	if ((x2) == (0u32)) {
		t0 = 3u32;
	} else {
		t0 = 4u32;
	}
	x3_0 = t0;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t1 = ie943971df8d11813(l, lid0, live, x0, a1.wrapping_add(x1), 0u32, 0u32);
	x3_20 = (a0.wrapping_add((t1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2);
	x3_24 = i9be79de6207788fc(l, lid0, live, x0, x1, x2, 0u32);
	x3_28 = 64u32;
	let mut t2 = [0u8; 32];
	(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x3_4);
	(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16);
	(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x3_24);
	(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28);
	res = (t2.as_ptr() as *const [u8; 32]).read_unaligned();
	return res;
}

/// `phase_encruns`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bd6b9983b6b9c9e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12] = [Z1; 9];
	let [mut x11, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 192);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcgtq_u32(t2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t8, 192);
		t5 = R([vbslq_u32(t6[0], t9[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x2 = t5;
	let t10 = iota(x1);
	let mut t11x = [0u32; 16];
	let mut t11y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(16 * r), t10[r]); vst1q_u32(t11y.as_mut_ptr().add(16 * r), x2[r]); }
	for j in 0..16 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t11x.as_ptr().add(0))]);
	let mut t12x = [0u32; 16];
	let mut t12y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t12x.as_mut_ptr().add(16 * r), t10[r]); vst1q_u32(t12y.as_mut_ptr().add(16 * r), x2[r]); }
	for j in 0..16 { t12x[j] = (t12x[j] as u32).checked_rem(t12y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t12x.as_ptr().add(0))]);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(68u64 as usize) as *const u8, t13, 192);
	let t15: R<1> = R([vaddq_u32(t14[0], x3[0])]);
	let t16 = Z1;
	let t17 = i38c7001976501ebb(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t15, t16, t16);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(52u64 as usize) as *const u8, t18, 192);
	let t20 = splat(4u32);
	let t21: R<1> = R([vmulq_u32(t20[0], x3[0])]);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t22, 192);
	let t24: R<1> = R([vaddq_u32(t23[0], t3[0])]);
	let t25: R<1> = R([vmulq_u32(t21[0], t24[0])]);
	x6 = R([vaddq_u32(t19[0], t25[0])]);
	let t26 = ix_on(live, t0);
	let t27 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(56u64 as usize) as *const u8, t26, 192);
	let t28 = splat(8u32);
	let t29: R<1> = R([vmulq_u32(t28[0], x3[0])]);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t30, 192);
	let t32: R<1> = R([vmulq_u32(t29[0], t31[0])]);
	x7 = R([vaddq_u32(t27[0], t32[0])]);
	let t33: R<1> = R([vceqq_u32(x4[0], t16[0])]);
	let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
	if any(&t34) {
		let t35 = ix_on(t34, t0);
		let t36 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t35, 192);
		let t37 = ix_on(t34, t0);
		let t38 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t37, 192);
		let t39 = ix_on(t34, t0);
		let t40 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t39, 192);
		let t41 = ix_on(t34, t0);
		let t42 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(68u64 as usize) as *const u8, t41, 192);
		let t43: R<1> = R([vaddq_u32(t42[0], x3[0])]);
		let t44: R<1>;
		let t45 = bits(&t34);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
			let mut t47 = [0u32; 16];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = (x0b.wrapping_add(80u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192));
				let t50 = ie943971df8d11813(l, lid0, splat(u32::MAX), t49, t46[j], 0u32, 0u32);
				t47[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
		} else {
			t44 = ibfccb36ed2b0fad9(l, lid0, t34, x0b.wrapping_add(80u64 as usize), x0i, t43, t16, t16);
		}
		let t51 = splat(56u32);
		let t52: R<1> = R([vaddq_u32(t44[0], t51[0])]);
		let t53: R<1> = R([t52[0]]);
		let t54 = t40 + cat_w(t53, Z1);
		let t55 = lda_u32(t54, t34);
		let t56: R<1> = R([vmulq_u32(t20[0], t55[0])]);
		let t57: R<1> = R([vaddq_u32(x6[0], t56[0])]);
		let t58: R<1> = R([t57[0]]);
		let t59 = t38 + cat_w(t58, Z1);
		sta_u32(t59, t34, t36);
	}
	let t60 = splat(128u32);
	x8 = R([vmulq_u32(x4[0], t60[0])]);
	let t61 = ix_on(live, t0);
	let t62 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t61, 192);
	let t63: R<1> = R([vaddq_u32(x8[0], t60[0])]);
	x9 = i64966da535ac2d9c(l, lid0, live, t62, t63);
	let t64: R<1> = R([vcgeq_u32(x8[0], x9[0])]);
	let t65: R<1> = R([vandq_u32(live[0], t64[0])]);
	{
		live = R([vbicq_u32(live[0], t65[0])]);
	}
	if any(&live) {
		let t66 = ix_on(live, t0);
		let t67 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t66, 192);
		let t68 = ix_on(live, t0);
		let t69 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(68u64 as usize) as *const u8, t68, 192);
		let t70: R<1> = R([vaddq_u32(t69[0], x3[0])]);
		let t71 = i10f917c933bdc701(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t70, x4, t16);
		let t72 = splat(60u32);
		let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
		let t74: R<1> = R([t73[0]]);
		let t75 = t67 + cat_w(t74, Z1);
		x10 = lda_u32(t75, live);
		let t76: R<1> = R([vcgtq_u32(x8[0], t16[0])]);
		let mut t77 = Z2;
		let t78: R<1> = R([vandq_u32(live[0], t76[0])]);
		let t79: R<1> = R([vbicq_u32(live[0], t76[0])]);
		if any(&t78) {
			let t80: R<1> = R([vsubq_u32(x8[0], t3[0])]);
			let t81 = ia03328262e046c91(l, lid0, t78, x0b, x0i, t17.as_ptr() as *const u8, 0u32, t80);
			t77 = R(core::array::from_fn(|r| vbslq_u32(t78[0], t81[r], t77[r])));
		}
		{
			let t82 = splat64(0i64 as u64);
			t77 = R(core::array::from_fn(|r| vbslq_u32(t79[0], t82[r], t77[r])));
		}
		x11 = t77;
		x12 = x8;
		let mut t83 = live;
		loop {
			let t84: R<1> = R([vcltq_u32(x12[0], x9[0])]);
			t83 = R([vandq_u32(t83[0], t84[0])]);
			if !any(&t83) { break; }
			x13 = ia03328262e046c91(l, lid0, t83, x0b, x0i, t17.as_ptr() as *const u8, 0u32, x12);
			let t85: R<1> = R([vceqq_u32(x12[0], t16[0])]);
			let t86 = ne64(x13, x11);
			let t87: R<1> = R([vorrq_u32(t85[0], t86[0])]);
			let t88: R<1> = R([vandq_u32(t83[0], t87[0])]);
			if any(&t88) {
				let t89 = ix_on(t88, t0);
				let t90 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t89, 192);
				let t91: R<1> = R([vmulq_u32(t20[0], x10[0])]);
				let t92: R<1> = R([vaddq_u32(x6[0], t91[0])]);
				let t93: R<1> = R([t92[0]]);
				let t94 = t90 + cat_w(t93, Z1);
				sta_u32(t94, t88, x12);
				let t95 = ix_on(t88, t0);
				let t96 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t95, 192);
				let t97: R<1> = R([vmulq_u32(t28[0], x10[0])]);
				let t98: R<1> = R([vaddq_u32(x7[0], t97[0])]);
				let t99: R<1> = R([t98[0]]);
				let t100 = t96 + cat_w(t99, Z1);
				sta_u64(t100, t88, x13);
				let t101 = x10;
				x10 = R([vsubq_u32(x10[0], t88[0])]);
			}
			x11 = x13;
			let t102: R<1> = R([vandq_u32(t83[0], live[0])]);
			let t103: R<1> = R([vaddq_u32(x12[0], t3[0])]);
			let t104 = x12;
			x12 = t103;
		}
	}
}

/// `consolidate_place_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bff8852ccb1ac8f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `clif_col_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c06cd8fdc5c23b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
	x8 = x5;
	x9 = x6 as u64;
	x10 = x9.wrapping_shr(((x8 & 63u32) as u64) as u32);
	x11 = x10.wrapping_add(1u64);
	x12 = i5923df5ac12442c6(l, lid0, live, x11);
	x13 = 63u32.wrapping_sub(x12);
	x14 = 1u64;
	x15 = x14.wrapping_shl(((x13 & 63u32) as u64) as u32);
	x16 = x15.wrapping_add(18446744073709551615u64);
	x17 = x16.wrapping_shl(((x8 & 63u32) as u64) as u32);
	x18 = x9.wrapping_sub(x17);
	x19 = x8.wrapping_add(x13);
	x20 = x19.wrapping_add(18446744073709551614u64 as u32);
	x21 = x18.wrapping_shr(((x20 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x13.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x22 = t0;
	x23 = x22.wrapping_add(x21);
	let t1: u32;
	if ((((x20) & (63u32))) < (32u32)) {
		t1 = (x14 as u32).wrapping_shl((x20 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x24 = t1;
	x25 = x24.wrapping_add(18446744073709551615u64 as u32);
	x26 = (x18 as u32) & x25;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x23.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x27 = t2;
	x28 = x4.wrapping_add(x27);
	x29 = (x0.wrapping_add((x28.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x30 = x4.wrapping_add(x29);
	x31 = x7;
	x32 = x26.wrapping_mul(x31);
	x33 = x30.wrapping_add(x32);
	res = x33;
	return res;
}

/// `rg_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c19617aed58d7aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([vaddq_u32(t0[0], t6[0])]);
	let t8: R<1> = R([vmulq_u32(t5[0], t7[0])]);
	res = R([vaddq_u32(x1[0], t8[0])]);
	return res;
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ca1addfe31db917(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i51f172e069326144(l, lid0, live, x0, x1);
	let t1 = i39424e0107048d74(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cc621eeec140c84(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ie1eeaa6b4dd15968(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t3, 56);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t10, 56);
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

/// `ukl_ctz64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cdd584c9bcaa26f(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u64)) {
		t0 = 64u32;
	} else {
		t0 = 63u32.wrapping_sub((((x0 & 0u64.wrapping_sub(x0)) as u64).leading_zeros() as u64) as u32);
	}
	res = t0;
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cec7ee857b7521b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i5f77f6d797fbcc68(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d06686ed57f73fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = idb9eb35dcb1b2178(l, lid0, live, a0, a1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t7, 80);
		x6 = R([vsubq_u32(t6[0], t8[0])]);
		let t9: R<1>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t14 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t13);
				t11[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t9 = i80798cef8da89bec(l, lid0, t2, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t9;
		let t15: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t16: R<1> = R([vcltq_u32(x1[0], t15[0])]);
		let t17 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t2[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t19[0], t20[0], (*x3)[0])]);
			let mut t21 = Z1;
			let t22: R<1> = R([vandq_u32(t19[0], (*x3)[0])]);
			let t23: R<1> = R([vbicq_u32(t19[0], (*x3)[0])]);
			if any(&t22) {
				let t24 = ix_on(t22, t4);
				let t25 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t24, 80);
				let t26 = ix_on(t22, t4);
				let t27 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 80);
				let t28: R<1>;
				let t29 = bits(&t22);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
					let mut t31 = [0u32; 16];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
				} else {
					t28 = i802454d4e888592b(l, lid0, t22, t27);
				}
				let t34: R<1> = R([vaddq_u32(t28[0], x1[0])]);
				let t35: R<1> = R([vsubq_u32(t34[0], x6[0])]);
				let t36: R<2>;
				let t37 = bits(&t22);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
					let t39 = core::mem::transmute::<R<1>, [u32; 16]>(t35);
					let mut t40 = [0u32; 32];
					let mut t41 = t37;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j], 1u32);
						t40[j] = vgetq_lane_u32::<0>(t42[0]);
						t40[16 + j] = vgetq_lane_u32::<0>(t42[1]);
					}
					t36 = core::mem::transmute::<[u32; 32], R<2>>(t40);
				} else {
					let t43 = splat(1u32);
					t36 = ifcc406ae282bdf4e(l, lid0, t22, t25, t35, t43);
				}
				let t44: R<1> = R([t36[0]]);
				t21 = R([vbslq_u32(t22[0], t44[0], t21[0])]);
			}
			if any(&t23) {
				let t45 = ix_on(t23, t4);
				let t46 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t45, 80);
				let t47: R<1> = R([vaddq_u32(t46[0], x1[0])]);
				t21 = R([vbslq_u32(t23[0], t47[0], t21[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], t21[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
			for j in 0..16 { if t48[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t49: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t49) {
			let t50: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t50[0])]);
			let t51 = ix_on(t49, t4);
			let t52 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t51, 80);
			let t53 = splat64(a0 as usize as u64);
			let t54 = i134db8613b1ab0de(l, lid0, t49, t53, t52);
			let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t49);
			for j in 0..16 { if t55[j] != 0 { core::ptr::copy(((t54.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t56: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t57 = x5;
		x5 = x5.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `rows_rel`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d1e6755a9f85b05(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `wv_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d23f47ca5f7e560(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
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
		let t37 = i89ef6a774ae731db(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i89ef6a774ae731db(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = R([vbslq_u32(t26[0], t39[0], x14[0])]);
		let t40: R<1> = R([vandq_u32(t26[0], live[0])]);
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `pl_seen`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d2c3ac378cf3c07(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0: u64;
	if ((x2) < (64u32)) {
		t0 = (x0.wrapping_add((x1.wrapping_add(424u32).wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned() as u64;
	} else {
		t0 = 0u64;
	}
	res = t0;
	return res;
}

/// `consolidate_sketch_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d9598925ef083d8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		t4 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `clif_rows_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dc4dbab765c1694(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = icfa297f5b042d1cb(l, lid0, live, x0, x4, x6);
	let t0: R<2>;
	let t1 = bits(&live);
	let mut t2 = [0u32; 32];
	let mut t3 = t1;
	while t3 != 0 {
		let j = t3.trailing_zeros() as usize;
		t3 &= t3 - 1;
		let t4 = i6e2977ae89456c5b(l, lid0, x0, x8, x7, x5);
		t2[j] = vgetq_lane_u32::<0>(t4[0]);
		t2[16 + j] = vgetq_lane_u32::<0>(t4[1]);
	}
	t0 = core::mem::transmute::<[u32; 32], R<2>>(t2);
	x9 = t0;
	res = x9;
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dd5b04ed9453936(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = ie645b4b6c0345c91(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wv_writer`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e0933b11dac0683(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 3u32);
	if (((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) != (1610612737u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x6 = i52fcb1c89286f0bd(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t1 = ic1ed42fd1b467e8a(l, lid0, live, x6);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], x6[0], t2[0])]);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `intern_hash_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e0ae8cd6d6e8ce2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6_16: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6_16 = (x2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0d692dfd4793cfb8(l, lid0, live, t0.wrapping_add(x6_16 as usize), 24u64);
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e1824d774e8fe7c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = ic2962ed5f06e45c9(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t10 = ic2962ed5f06e45c9(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e202994b1a6b4eb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i62936d87afe5b857(l, lid0, live, x0, x1, x2);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}


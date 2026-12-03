//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_wide`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7148355ebd9a2e6(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `rr_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib746b53eb8f637aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = ief9cd10bd47b37f7(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i9ce9174f87e72815(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			t3 = i1e510b9464e7d579(l, lid0, t0, x0, x3);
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
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t19 = [0u32; 8];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i7621c10136f7c347(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t14 = id6c29f6d39ebf5e8(l, lid0, t13, x0, x1, x3);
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

/// `sk_vlen`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib74f182592f6f703(l: &Launch, lid0: u32, k: R<1>, mut x0: u64) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		if !(x0 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = x0.wrapping_shr(7u64 as u32);
	}
	res = x1;
	return res;
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib791a1749835ad77(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			't5: loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't6: {
					x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t8: R<1>;
						let t9 = bits(&live);
						let mut t10 = [0u32; 8];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
						t7 = t8;
					}
					let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							if86a1b14a932516f(l, lid0, x30, x3, 0u32);
						}
						break 't6;
					}
					let t16: R<1>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t22: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = ie92156fac86efa19(l, lid0, t0.as_ptr(), t20, t21, x3, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					x32 = t16;
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t27: R<1> = R([vbicq_u32(live[0], x32[0])]);
					{
						let t28 = splat(1u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						t25 = R([vbslq_u32(t27[0], t2[0], t25[0])]);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t25)[j]);
					}
					let t30: R<1> = R([vandq_u32(x32[0], live[0])]);
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z1;
					let t32: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t33: R<1> = R([vbicq_u32(live[0], x32[0])]);
					if any(&t32) {
						let t34: R<1>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t40: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i9af0e50f5060c569(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, x3, t40, t41);
								t36[j] = t42;
							}
							t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
						} else {
							let t43: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t45: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i9af0e50f5060c569(l, lid0, t32, t0.as_ptr(), t43, t44, x3, t45, t46);
							t34 = splat(t47);
						}
						t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
					}
					{
						t31 = R([vbslq_u32(t33[0], t2[0], t31[0])]);
					}
					let t48 = bits(&live);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						if86a1b14a932516f(l, lid0, x30, x3, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `consolidate_seal_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib79507681897a873(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = ie438fa7af748a633(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = ie438fa7af748a633(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7c24f594b631e17(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `merge_xpasses_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib884ddc258c783db(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i219b64a821183566(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i0aa8d24318f1973d(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = idf15d465efeb3803(l, lid0, live, t12.as_ptr());
		let t17 = ibb398414e703c345(l, lid0, live, t14.as_ptr());
		let t18 = if0f919d1e21f7900(l, lid0, live, t15, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t16.as_ptr() as *const u32).read_unaligned().wrapping_mul(t17));
		let t19 = i31094903b6b44f74(l, lid0, live, t14.as_ptr());
		x37 = ia4a1ab86f8177c7b(l, lid0, live, (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, t19);
		let t20 = splat(x37);
		let t21: R<1> = R([vcltq_u32(t1[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = i8193aa3baa35a18f(l, lid0, t22, t14.as_ptr());
			let t24: R<1>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t14.as_ptr());
					t26[j] = t28;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				let t29 = i31094903b6b44f74(l, lid0, t22, t14.as_ptr());
				t24 = splat(t29);
			}
			let t30 = bits(&t22);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					ic391731326a70e7b(l, lid0, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t31[j], x32.wrapping_add(j as u32));
				}
			} else {
				i3cf24734489fa67e(l, lid0, t22, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t24, x32);
			}
		}
		let t33: R<1> = R([vbicq_u32(live[0], t21[0])]);
		if any(&t33) {
			let t34 = id0bc0e032c7d5e0c(l, lid0, t33, t12.as_ptr(), x35);
			let t35 = i35cd6110cd1705aa(l, lid0, t33, t18.as_ptr(), t34.as_ptr());
			let t36 = idf15d465efeb3803(l, lid0, t33, t12.as_ptr());
			let t37: R<1>;
			let t38 = bits(&t33);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ibb398414e703c345(l, lid0, splat(u32::MAX), t14.as_ptr());
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
			} else {
				let t42 = ibb398414e703c345(l, lid0, t33, t14.as_ptr());
				t37 = splat(t42);
			}
			let t43 = splat((t36.as_ptr() as *const u32).read_unaligned());
			let t44: R<1> = R([vmulq_u32(t43[0], t37[0])]);
			let t45 = bits(&t33);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t44);
				let mut t47 = t45;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					i2f456f3044f14153(l, lid0, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t46[j], x32.wrapping_sub(x37).wrapping_add(j as u32));
				}
			} else {
				i3d2c3fbe4be5910e(l, lid0, t33, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t44, x32.wrapping_sub(x37));
			}
		}
	}
}

/// `parts_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8f6ffb1bfcd4b89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `consolidate_pscan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib97d016b9f8dd821(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = ie5efcbbcdb1812c0(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = ie5efcbbcdb1812c0(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `consolidate_places_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9b49620cbc53831(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i9ae53731cf38373c(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i4bbbd254190fb5fd(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t19, 208);
		let t21 = i288db778a902f0cd(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t21.as_ptr() as *const u8) as *const u8, t22, 184);
		let t24 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t25: R<1> = R([vmulq_u32(t23[0], t24[0])]);
		let t26 = if16c463968d46e80(l, lid0, live, t18, t20, t25);
		let t27 = ix_on(live, t14);
		let t28 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t27, 64);
		let t29 = ix_on(live, t14);
		let t30 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t14);
		let t32 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t31, 40);
		x37 = i869658fcd4733343(l, lid0, live, t28, 32u32, t30, t32);
		let t33 = iafa774092d0910a3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t34: R<1> = R([vcltq_u32(t1[0], t33[0])]);
		let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
		if any(&t35) {
			ic5ca1d73a874a011(l, lid0, t35, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t36 = i288db778a902f0cd(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t14);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40: R<1> = R([vmulq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t1[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i36d9dc4226ff27b6(l, lid0, t42, t12.as_ptr() as *const u8, 0u32, x35);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t48: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i8d405efc222a9824(l, lid0, x35, t47, t48, t45[j], x32.wrapping_add(j as u32));
				}
			} else {
				i619fef4750d4625d(l, lid0, t42, x35, t26.as_ptr() as *const u8, 0u32, t43.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
		let t49 = i288db778a902f0cd(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i36d9dc4226ff27b6(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x35);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
		let t57: R<1> = R([vmulq_u32(t51[0], t56[0])]);
		let t58: R<1> = R([vcltq_u32(t1[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		if any(&t59) {
			let t60 = i36d9dc4226ff27b6(l, lid0, t59, t12.as_ptr() as *const u8, 0u32, x35);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i63053bb417b59ad9(l, lid0, x35, t64, t65, t62[j], x32.wrapping_add(j as u32));
				}
			} else {
				i4707db31c59de181(l, lid0, t59, x35, t26.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
	}
}

/// `delta_batch_out_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba4b4a44760f47fb(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
			x4 = 0u32;
			loop {
				if !(x4 < a0) { break; }
				x5 = arg1.wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let t4: R<1>;
				let t5 = bits(&live);
				let mut t6 = [0u32; 8];
				let mut t7 = t5;
				while t7 != 0 {
					let j = t7.trailing_zeros() as usize;
					t7 &= t7 - 1;
					let t8 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x5);
					t6[j] = if t8 { u32::MAX } else { 0 };
				}
				t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
				let t9: R<1> = R([vandq_u32(t4[0], live[0])]);
				if any(&t9) {
					(arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x6 = 0u32;
				loop {
					if !(x6 < a1) { break; }
					x7 = (arg2.wrapping_add((a2.wrapping_add(x4.wrapping_mul(a1)).wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x7) != (4294967295u32)) {
						(arg2.wrapping_add((65u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x5.wrapping_add((60u32.wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t10 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t11 = x4;
				x4 = x4.wrapping_add(1u32);
			}
		}
	}
}

/// `side_a`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba981afb3b278e7a(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa008ab1e0cd56f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25] = [Z1; 19];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x7 = lda_u32(t1, live);
	x8 = x7;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x11 = R([vmulq_u32(x8[0], t2[0])]);
	let t3 = splat(x10);
	x12 = R([vaddq_u32(t3[0], x11[0])]);
	x13 = x5;
	let t4 = splat(120u32);
	x14 = R([vmulq_u32(x13[0], t4[0])]);
	x15 = R([vaddq_u32(x12[0], x14[0])]);
	let t5 = splat(40u32);
	let t6: R<1> = R([vaddq_u32(x15[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x16 = lda_u32(t8, live);
	x17 = x16;
	x18 = R([vaddq_u32(x15[0], t5[0])]);
	let t9 = splat(18446744073709551612u64 as u32);
	x19 = R([vandq_u32(x18[0], t9[0])]);
	let t10 = splat(4u32);
	x20 = R([vmulq_u32(x17[0], t10[0])]);
	x21 = R([vaddq_u32(x19[0], x20[0])]);
	x22 = x6;
	x23 = R([vmulq_u32(x22[0], t10[0])]);
	x24 = R([vaddq_u32(x21[0], x23[0])]);
	let t11: R<1> = R([x24[0]]);
	let t12 = x0 + cat_w(t11, Z1);
	x25 = lda_u32(t12, live);
	res = x25;
	return res;
}

/// `merge_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaaaf19fd47083b3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x38_0: *const u8 = core::ptr::null();
	let mut x38_24: u32 = 0;
	let mut x38_28: u32 = 0;
	let mut x38_32: u32 = 0;
	let mut x37_204: u32 = 0;
	let mut x44 = Z1;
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
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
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
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i219b64a821183566(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	x37_204 = (t16.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t17, x37_204);
	x38_0 = (t18.as_ptr() as *const *const u8).read_unaligned();
	x38_24 = (t18.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x38_28 = (t18.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x38_32 = (t18.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = 0u32;
	x41 = 0u32;
	x42 = 0u32;
	loop {
		if !(x42 < 64u32) { break; }
		x43 = x30.wrapping_add(x35.wrapping_mul(64u32).wrapping_add(x42));
		let t19 = iota(x30.wrapping_add(x42));
		let t20 = splat(64u32);
		let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
		let t22 = iota(x43);
		let t23 = splat(x37_204);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t21[0], t24[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vmvnq_u32(t25[0])]);
		if any(&t25) {
			let t28: R<1>;
			if (4u32) == 4u32 && ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
				let t29 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
				t28 = R(core::array::from_fn(|r| vld1q_u32((t29 as *const u32).add(8 * r))));
			} else {
				let mut t30 = Z1;
				if ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
					let t31 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
					let t32 = (4u32 as usize) * 1;
					t30 = ldj_u32(|j| t31.add(j * t32) as *const u8);
				} else {
					let t33: R<1> = R([vmlaq_u32(vdupq_n_u32(x43.wrapping_mul(4u32).wrapping_add(x38_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t34 = ix_on(t25, t33);
					t30 = ld_u32(x38_0 as *const u8, t34, 1);
				}
				t28 = t30;
			}
			t26 = R([vbslq_u32(t25[0], t28[0], t26[0])]);
		}
		{
			let t35 = splat(0i32 as u32);
			t26 = R([vbslq_u32(t27[0], t35[0], t26[0])]);
		}
		x44 = t26;
		let t36 = splat(0i32 as u32);
		let t37: R<1> = R([vcneq_u32(x44[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vmvnq_u32(t37[0])]);
		{
			let t40 = splat(1u32);
			t38 = R([vbslq_u32(t37[0], t40[0], t38[0])]);
		}
		{
			let t41 = Z1;
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		let t42 = iff7496fbc7e43228(l, lid0, splat(u32::MAX), t38, x30, x31, arg29);
		x40 = x40.wrapping_add(t42);
		let t43: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x44[0]), vreinterpretq_s32_u32(t36[0]))]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		{
			let t46 = splat(1u32);
			t44 = R([vbslq_u32(t43[0], t46[0], t44[0])]);
		}
		{
			let t47 = Z1;
			t44 = R([vbslq_u32(t45[0], t47[0], t44[0])]);
		}
		let t48 = iff7496fbc7e43228(l, lid0, splat(u32::MAX), t44, x30, x31, arg29);
		x41 = x41.wrapping_add(t48);
		x42 = x42.wrapping_add(x31);
	}
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t49 = iota(x30);
		let t50 = Z1;
		let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
		let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
		{
			if any(&t52) { (x38_0.wrapping_add((x38_28.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x40); }
			if any(&t52) { (x38_0.wrapping_add((x38_32.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x41); }
		}
	}
}

/// `kill_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaf11408bb982f28(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i77a8abf871356497(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
			} else {
				t14 = id6c3322b79c14b0c(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t22: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t23 = splat(1u32);
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			let t24 = Z1;
			t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
		}
		let t25: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		x5 = R([vbslq_u32(t9[0], t25[0], x5[0])]);
		let t26: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t27 = splat(1u32);
		let t28: R<1> = R([vaddq_u32(x6[0], t27[0])]);
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `n_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb398414e703c345(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f17_byte`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb83af5f8487db75(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if247f00e12432f3f(l, lid0, live, x0, x3, x4, 1u32);
	res = R([t0[0]]);
	return res;
}

/// `k0_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbaa6124b7512ad7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let [mut x4, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = idd9b98f534274e77(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t10[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t11 = splat(4u32);
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
			t10 = R([vandq_u32(t10[0], live[0])]);
			if any(&t10) {
				let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = R([vandq_u32(t10[0], t12[0])]);
			}
			if !any(&t10) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = Z1;
		x6 = t14;
		let t15: R<1>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2e4f061657cf5f73(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t15 = ief9cd10bd47b37f7(l, lid0, live, x4, x2);
		}
		x7 = t15;
		let mut t22 = live;
		loop {
			let t23: R<1> = R([vcneq_u32(x7[0], t13[0])]);
			t22 = R([vandq_u32(t22[0], t23[0])]);
			if !any(&t22) { break; }
			let t24: R<1>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i9ce9174f87e72815(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t24 = i1e510b9464e7d579(l, lid0, t22, x4, x7);
			}
			let t31 = splat(26u32);
			let t32: R<1> = R([vceqq_u32(t24[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t22[0], t32[0])]);
			{
				let t34: R<1> = R([vceqq_u32(x6[0], t14[0])]);
				let mut t35 = Z1;
				let t36: R<1> = R([vandq_u32(t33[0], t34[0])]);
				let t37: R<1> = R([vbicq_u32(t33[0], t34[0])]);
				{
					t35 = R([vbslq_u32(t36[0], x7[0], t35[0])]);
				}
				{
					t35 = R([vbslq_u32(t37[0], x5[0], t35[0])]);
				}
				x5 = R([vbslq_u32(t33[0], t35[0], x5[0])]);
				let t38 = x6;
				x6 = R([vsubq_u32(x6[0], t33[0])]);
			}
			let t39: R<1> = R([vandq_u32(t22[0], live[0])]);
			let t40: R<1>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t45 = [0u32; 8];
				let mut t46 = t41;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i7621c10136f7c347(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j]);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
				}
				t40 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				t40 = id6c29f6d39ebf5e8(l, lid0, t39, x4, x2, x7);
			}
			x7 = t40;
		}
		let t48 = splat(1u32);
		let t49: R<1> = R([vcneq_u32(x6[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
		if any(&t50) {
			let mut t51 = t50;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t51[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t52 = splat(5u32);
				res = R([vbslq_u32(t51[0], t52[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
				t51 = R([vandq_u32(t51[0], live[0])]);
				if any(&t51) {
					let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t51 = R([vandq_u32(t51[0], t53[0])]);
				}
				if !any(&t51) { break; }
			}
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t57 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t58 = [0u32; 8];
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = i41d91046a7bdb515(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 29u32);
					t58[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = core::mem::transmute::<[u32; 8], R<1>>(t58);
			} else {
				t54 = ib746b53eb8f637aa(l, lid0, live, x4, x5, 29u32);
			}
			let t61: R<1> = R([vcneq_u32(t54[0], t13[0])]);
			let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
			if any(&t62) {
				let mut t63 = t62;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t63[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t64 = splat(6u32);
					res = R([vbslq_u32(t63[0], t64[0], res[0])]);
					live = R([vbicq_u32(live[0], t63[0])]);
					t63 = R([vandq_u32(t63[0], live[0])]);
					if any(&t63) {
						let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t63 = R([vandq_u32(t63[0], t65[0])]);
					}
					if !any(&t63) { break; }
				}
			}
			if any(&live) {
				let t66: R<1>;
				let t67 = bits(&live);
				if t67.count_ones() <= 2 {
					let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t70 = [0u32; 8];
					let mut t71 = t67;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i41d91046a7bdb515(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], 28u32);
						t70[j] = vgetq_lane_u32::<0>(t72[0]);
					}
					t66 = core::mem::transmute::<[u32; 8], R<1>>(t70);
				} else {
					t66 = ib746b53eb8f637aa(l, lid0, live, x4, x2, 28u32);
				}
				let t73: R<1> = R([vcneq_u32(t66[0], t13[0])]);
				let t74: R<1> = R([vandq_u32(live[0], t73[0])]);
				if any(&t74) {
					let mut t75 = t74;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t75[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t76 = splat(7u32);
						res = R([vbslq_u32(t75[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t75[0])]);
						t75 = R([vandq_u32(t75[0], live[0])]);
						if any(&t75) {
							let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t75 = R([vandq_u32(t75[0], t77[0])]);
						}
						if !any(&t75) { break; }
					}
				}
				if any(&live) {
					let mut t78 = live;
					loop {
						x9 = i8c31310e597670ba(l, lid0, t78, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t79: R<1> = R([vcneq_u32(x9[0], t13[0])]);
						let t80: R<1> = R([vandq_u32(t78[0], t79[0])]);
						{
							res = R([vbslq_u32(t80[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t80[0])]);
						}
						t78 = R([vandq_u32(t78[0], live[0])]);
						if any(&t78) {
							let t81 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t78 = R([vandq_u32(t78[0], t81[0])]);
						}
						if !any(&t78) { break; }
					}
					if any(&live) {
						let t82 = ix_on(live, t0);
						let t83 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t82, 200);
						let t84 = bits(&live);
						if t84.count_ones() <= 2 {
							let t85 = core::mem::transmute::<R<2>, [u32; 16]>(t83);
							let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
							let t87 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
							let mut t88 = t84;
							while t88 != 0 {
								let j = t88.trailing_zeros() as usize;
								t88 &= t88 - 1;
								id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 0u32, ((t85[8 + j] as u64) << 32 | t85[j] as u64) as i64, ((t86[j] as usize).wrapping_mul(1) as u64) as i64, ((t87[8 + j] as u64) << 32 | t87[j] as u64) as i64, 0i64, 0i64, 0i64);
							}
						} else {
							let t89 = cat_w(lo(x2), Z1);
							let t90 = splat64(0i64 as u64);
							i0e6e5d808e3990d6(l, lid0, live, x1b, x1i, 0u32, t83, t89, x8, 0i64, t90, t90);
						}
						let t91: R<1>;
						let t92 = bits(&live);
						if t92.count_ones() <= 2 {
							let t93 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
							let t94 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
							let mut t95 = [0u32; 8];
							let mut t96 = t92;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = i41d91046a7bdb515(l, lid0, splat(u32::MAX), ((t93[8 + j] as u64) << 32 | t93[j] as u64) as usize as *const u8, t94[j], 30u32);
								t95[j] = vgetq_lane_u32::<0>(t97[0]);
							}
							t91 = core::mem::transmute::<[u32; 8], R<1>>(t95);
						} else {
							t91 = ib746b53eb8f637aa(l, lid0, live, x4, x5, 30u32);
						}
						x10 = t91;
						let t98: R<1> = R([vcneq_u32(x10[0], t13[0])]);
						let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
						if any(&t99) {
							let mut t100 = t99;
							loop {
								let t101 = splat((-1i32) as u32);
								x11 = i150008959f663101(l, lid0, t100, x0b, x0i, x1b, x1i, x2, t101, x10, &mut (*x3));
								let t102: R<1> = R([vcneq_u32(x11[0], t13[0])]);
								let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
								{
									res = R([vbslq_u32(t103[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t103[0])]);
								}
								t100 = R([vandq_u32(t100[0], live[0])]);
								if any(&t100) {
									let t104 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t100 = R([vandq_u32(t100[0], t104[0])]);
								}
								if !any(&t100) { break; }
							}
						}
						if any(&live) {
							let t105: R<1>;
							let t106 = bits(&live);
							if t106.count_ones() <= 2 {
								let t107 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
								let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
								let mut t109 = [0u32; 8];
								let mut t110 = t106;
								while t110 != 0 {
									let j = t110.trailing_zeros() as usize;
									t110 &= t110 - 1;
									let t111 = i41d91046a7bdb515(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], 27u32);
									t109[j] = vgetq_lane_u32::<0>(t111[0]);
								}
								t105 = core::mem::transmute::<[u32; 8], R<1>>(t109);
							} else {
								t105 = ib746b53eb8f637aa(l, lid0, live, x4, x2, 27u32);
							}
							x12 = t105;
							let t112: R<1> = R([vceqq_u32(x12[0], t13[0])]);
							let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
							{
								res = R([vbslq_u32(t113[0], t13[0], res[0])]);
								live = R([vbicq_u32(live[0], t113[0])]);
							}
							if any(&live) {
								let t114: R<1>;
								let t115 = bits(&live);
								if t115.count_ones() <= 2 {
									let t116 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
									let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
									let mut t118 = [0u32; 8];
									let mut t119 = t115;
									while t119 != 0 {
										let j = t119.trailing_zeros() as usize;
										t119 &= t119 - 1;
										let t120 = i1680339e20bf4ebb(l, lid0, splat(u32::MAX), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t117[j]);
										t118[j] = vgetq_lane_u32::<0>(t120[0]);
									}
									t114 = core::mem::transmute::<[u32; 8], R<1>>(t118);
								} else {
									t114 = idd9b98f534274e77(l, lid0, live, x4, x12);
								}
								let t121 = splat(23u32);
								let t122: R<1> = R([vcneq_u32(t114[0], t121[0])]);
								let t123: R<1> = R([vandq_u32(live[0], t122[0])]);
								if any(&t123) {
									let mut t124 = t123;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t124[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t125 = splat(8u32);
										res = R([vbslq_u32(t124[0], t125[0], res[0])]);
										live = R([vbicq_u32(live[0], t124[0])]);
										t124 = R([vandq_u32(t124[0], live[0])]);
										if any(&t124) {
											let t126 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t124 = R([vandq_u32(t124[0], t126[0])]);
										}
										if !any(&t124) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									let t127: R<1>;
									let t128 = bits(&live);
									if t128.count_ones() <= 2 {
										let t129 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
										let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
										let mut t131 = [0u32; 8];
										let mut t132 = t128;
										while t132 != 0 {
											let j = t132.trailing_zeros() as usize;
											t132 &= t132 - 1;
											let t133 = i2e4f061657cf5f73(l, lid0, splat(u32::MAX), ((t129[8 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j]);
											t131[j] = vgetq_lane_u32::<0>(t133[0]);
										}
										t127 = core::mem::transmute::<[u32; 8], R<1>>(t131);
									} else {
										t127 = ief9cd10bd47b37f7(l, lid0, live, x4, x12);
									}
									x14 = t127;
									let mut t134 = live;
									loop {
										let t135: R<1> = R([vcneq_u32(x14[0], t13[0])]);
										t134 = R([vandq_u32(t134[0], t135[0])]);
										if !any(&t134) { break; }
										let mut t136 = Z1;
										let t137: R<1>;
										let t138 = bits(&t134);
										if t138.count_ones() <= 2 {
											let t139 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
											let t140 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
											let mut t141 = [0u32; 8];
											let mut t142 = t138;
											while t142 != 0 {
												let j = t142.trailing_zeros() as usize;
												t142 &= t142 - 1;
												let t143 = i978b506c0594aa95(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j]);
												t141[j] = vgetq_lane_u32::<0>(t143[0]);
											}
											t137 = core::mem::transmute::<[u32; 8], R<1>>(t141);
										} else {
											t137 = i4a81e0b00cbe5801(l, lid0, t134, x4, x14);
										}
										let t144: R<1> = R([vmvnq_u32(t137[0])]);
										let t145: R<1> = R([vandq_u32(t134[0], t144[0])]);
										if any(&t145) {
											t136 = R([vorrq_u32(t136[0], t145[0])]);
										}
										let t146: R<1> = R([vbicq_u32(vandq_u32(t134[0], live[0]), t136[0])]);
										if any(&t146) {
											let t147: R<1>;
											let t148 = bits(&t146);
											if t148.count_ones() <= 2 {
												let t149 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
												let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
												let mut t151 = [0u32; 8];
												let mut t152 = t148;
												while t152 != 0 {
													let j = t152.trailing_zeros() as usize;
													t152 &= t152 - 1;
													let t153 = i1680339e20bf4ebb(l, lid0, splat(u32::MAX), ((t149[8 + j] as u64) << 32 | t149[j] as u64) as usize as *const u8, t150[j]);
													t151[j] = vgetq_lane_u32::<0>(t153[0]);
												}
												t147 = core::mem::transmute::<[u32; 8], R<1>>(t151);
											} else {
												t147 = idd9b98f534274e77(l, lid0, t146, x4, x14);
											}
											x15 = t147;
											let t154 = splat(25u32);
											let t155: R<1> = R([vceqq_u32(x15[0], t154[0])]);
											let t156: R<1> = R([vandq_u32(t146[0], t155[0])]);
											if any(&t156) {
												let mut t157 = t156;
												loop {
													let t158 = ix_on(t157, t0);
													let t159 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t158, 200);
													x16 = iaf36312f4ef9972b(l, lid0, t157, x0b, x0i, x1b, x1i, x2, x13, t159, x14, &mut (*x3));
													let t160: R<1> = R([vcneq_u32(x16[0], t13[0])]);
													let t161: R<1> = R([vandq_u32(t157[0], t160[0])]);
													{
														res = R([vbslq_u32(t161[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t161[0])]);
													}
													t157 = R([vandq_u32(t157[0], live[0])]);
													if any(&t157) {
														let t162 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t157 = R([vandq_u32(t157[0], t162[0])]);
													}
													if !any(&t157) { break; }
												}
											}
											let t163: R<1> = R([vbicq_u32(t146[0], t155[0])]);
											if any(&t163) {
												let t164 = splat(26u32);
												let t165: R<1> = R([vceqq_u32(x15[0], t164[0])]);
												let t166: R<1> = R([vandq_u32(t163[0], t165[0])]);
												if any(&t166) {
													let t167: R<1>;
													let t168 = bits(&t166);
													if t168.count_ones() <= 2 {
														let t169 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
														let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
														let mut t171 = [0u32; 8];
														let mut t172 = t168;
														while t172 != 0 {
															let j = t172.trailing_zeros() as usize;
															t172 &= t172 - 1;
															let t173 = i41d91046a7bdb515(l, lid0, splat(u32::MAX), ((t169[8 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j], 33u32);
															t171[j] = vgetq_lane_u32::<0>(t173[0]);
														}
														t167 = core::mem::transmute::<[u32; 8], R<1>>(t171);
													} else {
														t167 = ib746b53eb8f637aa(l, lid0, t166, x4, x14, 33u32);
													}
													x17 = t167;
													let t174: R<1> = R([vceqq_u32(x17[0], t13[0])]);
													let t175: R<1> = R([vandq_u32(t166[0], t174[0])]);
													if any(&t175) {
														let mut t176 = t175;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t176[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t177 = splat(9u32);
															res = R([vbslq_u32(t176[0], t177[0], res[0])]);
															live = R([vbicq_u32(live[0], t176[0])]);
															t176 = R([vandq_u32(t176[0], live[0])]);
															if any(&t176) {
																let t178 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t176 = R([vandq_u32(t176[0], t178[0])]);
															}
															if !any(&t176) { break; }
														}
													}
													let t179: R<1> = R([vbicq_u32(vandq_u32(t166[0], live[0]), t136[0])]);
													if any(&t179) {
														let t180: R<1>;
														let t181 = bits(&t179);
														if t181.count_ones() <= 2 {
															let t182 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
															let t183 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
															let mut t184 = [0u32; 8];
															let mut t185 = t181;
															while t185 != 0 {
																let j = t185.trailing_zeros() as usize;
																t185 &= t185 - 1;
																let t186 = i1680339e20bf4ebb(l, lid0, splat(u32::MAX), ((t182[8 + j] as u64) << 32 | t182[j] as u64) as usize as *const u8, t183[j]);
																t184[j] = vgetq_lane_u32::<0>(t186[0]);
															}
															t180 = core::mem::transmute::<[u32; 8], R<1>>(t184);
														} else {
															t180 = idd9b98f534274e77(l, lid0, t179, x4, x17);
														}
														let t187: R<1> = R([vcneq_u32(t180[0], t154[0])]);
														let t188: R<1> = R([vandq_u32(t179[0], t187[0])]);
														if any(&t188) {
															let mut t189 = t188;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t189[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t190 = splat(10u32);
																res = R([vbslq_u32(t189[0], t190[0], res[0])]);
																live = R([vbicq_u32(live[0], t189[0])]);
																t189 = R([vandq_u32(t189[0], live[0])]);
																if any(&t189) {
																	let t191 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t189 = R([vandq_u32(t189[0], t191[0])]);
																}
																if !any(&t189) { break; }
															}
														}
														let t192: R<1> = R([vbicq_u32(vandq_u32(t179[0], live[0]), t136[0])]);
														if any(&t192) {
															let mut t193 = t192;
															loop {
																let t194 = ix_on(t193, t0);
																let t195 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t194, 200);
																x18 = iaf36312f4ef9972b(l, lid0, t193, x0b, x0i, x1b, x1i, x2, x13, t195, x17, &mut (*x3));
																let t196: R<1> = R([vcneq_u32(x18[0], t13[0])]);
																let t197: R<1> = R([vandq_u32(t193[0], t196[0])]);
																{
																	res = R([vbslq_u32(t197[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t197[0])]);
																}
																t193 = R([vandq_u32(t193[0], live[0])]);
																if any(&t193) {
																	let t198 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t193 = R([vandq_u32(t193[0], t198[0])]);
																}
																if !any(&t193) { break; }
															}
														}
													}
												}
												let t199: R<1> = R([vbicq_u32(t163[0], t165[0])]);
												if any(&t199) {
													let t200 = splat(27u32);
													let t201: R<1> = R([vceqq_u32(x15[0], t200[0])]);
													let t202: R<1> = R([vandq_u32(t199[0], t201[0])]);
													if any(&t202) {
														let t203: R<1>;
														let t204 = bits(&t202);
														if t204.count_ones() <= 2 {
															let t205 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
															let t206 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
															let mut t207 = [0u32; 8];
															let mut t208 = t204;
															while t208 != 0 {
																let j = t208.trailing_zeros() as usize;
																t208 &= t208 - 1;
																let t209 = i41d91046a7bdb515(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j], 35u32);
																t207[j] = vgetq_lane_u32::<0>(t209[0]);
															}
															t203 = core::mem::transmute::<[u32; 8], R<1>>(t207);
														} else {
															t203 = ib746b53eb8f637aa(l, lid0, t202, x4, x14, 35u32);
														}
														x19 = t203;
														let t210: R<1> = R([vceqq_u32(x19[0], t13[0])]);
														let t211: R<1> = R([vandq_u32(t202[0], t210[0])]);
														if any(&t211) {
															let mut t212 = t211;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t212[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t213 = splat(11u32);
																res = R([vbslq_u32(t212[0], t213[0], res[0])]);
																live = R([vbicq_u32(live[0], t212[0])]);
																t212 = R([vandq_u32(t212[0], live[0])]);
																if any(&t212) {
																	let t214 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t212 = R([vandq_u32(t212[0], t214[0])]);
																}
																if !any(&t212) { break; }
															}
														}
														let t215: R<1> = R([vbicq_u32(vandq_u32(t202[0], live[0]), t136[0])]);
														if any(&t215) {
															let t216 = ix_on(t215, t0);
															let t217 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t216, 200);
															let t218 = sx64(x13);
															let t219 = ix_on(t215, t0);
															let t220 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t219, 200);
															let t221: R<2>;
															let t222 = bits(&t215);
															if t222.count_ones() <= 2 {
																let t223 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
																let mut t224 = [0u32; 16];
																let mut t225 = t222;
																while t225 != 0 {
																	let j = t225.trailing_zeros() as usize;
																	t225 &= t225 - 1;
																	let t226 = i080fc3b2be3fca85(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t223[j]);
																	let t227: u64 = t226 as u64;
																	t224[j] = t227 as u32;
																	t224[8 + j] = (t227 >> 32) as u32;
																}
																t221 = core::mem::transmute::<[u32; 16], R<2>>(t224);
															} else {
																t221 = ie25c15c8f4d8ca93(l, lid0, t215, x0b, x0i, x19);
															}
															let t228 = bits(&t215);
															if t228.count_ones() <= 2 {
																let t229 = core::mem::transmute::<R<2>, [u32; 16]>(t217);
																let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
																let t231 = core::mem::transmute::<R<2>, [u32; 16]>(t218);
																let t232 = core::mem::transmute::<R<2>, [u32; 16]>(t220);
																let t233 = core::mem::transmute::<R<2>, [u32; 16]>(t221);
																let mut t234 = t228;
																while t234 != 0 {
																	let j = t234.trailing_zeros() as usize;
																	t234 &= t234 - 1;
																	id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, ((t229[8 + j] as u64) << 32 | t229[j] as u64) as i64, ((t230[j] as usize).wrapping_mul(1) as u64) as i64, ((t231[8 + j] as u64) << 32 | t231[j] as u64) as i64, (-1i32) as i64, ((t232[8 + j] as u64) << 32 | t232[j] as u64) as i64, ((t233[8 + j] as u64) << 32 | t233[j] as u64) as i64);
																}
															} else {
																let t235 = cat_w(lo(x2), Z1);
																i0e6e5d808e3990d6(l, lid0, t215, x1b, x1i, 1u32, t217, t235, t218, (-1i32) as i64, t220, t221);
															}
															x20 = 0u32;
															let mut t236 = t215;
															loop {
																let t237 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t236 = R([vandq_u32(t236[0], t237[0])]);
																if !any(&t236) { break; }
																let t238: u32;
																if ((x20) == (0u32)) {
																	t238 = 34u32;
																} else {
																	t238 = 36u32;
																}
																let t239: R<1>;
																let t240 = bits(&t236);
																if t240.count_ones() <= 2 {
																	let t241 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																	let t242 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
																	let mut t243 = [0u32; 8];
																	let mut t244 = t240;
																	while t244 != 0 {
																		let j = t244.trailing_zeros() as usize;
																		t244 &= t244 - 1;
																		let t245 = i41d91046a7bdb515(l, lid0, splat(u32::MAX), ((t241[8 + j] as u64) << 32 | t241[j] as u64) as usize as *const u8, t242[j], t238);
																		t243[j] = vgetq_lane_u32::<0>(t245[0]);
																	}
																	t239 = core::mem::transmute::<[u32; 8], R<1>>(t243);
																} else {
																	t239 = ib746b53eb8f637aa(l, lid0, t236, x4, x14, t238);
																}
																x21 = t239;
																let t246: R<1> = R([vceqq_u32(x21[0], t13[0])]);
																let t247: R<1> = R([vandq_u32(t236[0], t246[0])]);
																if any(&t247) {
																	let mut t248 = t247;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t248[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t249 = splat(12u32);
																		res = R([vbslq_u32(t248[0], t249[0], res[0])]);
																		live = R([vbicq_u32(live[0], t248[0])]);
																		t248 = R([vandq_u32(t248[0], live[0])]);
																		if any(&t248) {
																			let t250 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t248 = R([vandq_u32(t248[0], t250[0])]);
																		}
																		if !any(&t248) { break; }
																	}
																}
																let t251: R<1> = R([vandq_u32(t236[0], live[0])]);
																if any(&t251) {
																	let t252 = ix_on(t251, t0);
																	let t253 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t252, 200);
																	let t254 = sx64(x13);
																	let t255 = bits(&t251);
																	if t255.count_ones() <= 2 {
																		let t256 = core::mem::transmute::<R<2>, [u32; 16]>(t253);
																		let t257 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
																		let t258 = core::mem::transmute::<R<2>, [u32; 16]>(t254);
																		let t259 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
																		let mut t260 = t255;
																		while t260 != 0 {
																			let j = t260.trailing_zeros() as usize;
																			t260 &= t260 - 1;
																			id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t256[8 + j] as u64) << 32 | t256[j] as u64) as i64, ((t257[j] as usize).wrapping_mul(1) as u64) as i64, ((t258[8 + j] as u64) << 32 | t258[j] as u64) as i64, (-1i32) as i64, x20 as i64, ((t259[j] as usize).wrapping_mul(1) as u64) as i64);
																		}
																	} else {
																		let t261 = cat_w(lo(x2), Z1);
																		let t262 = splat64((x20 as i64) as u64);
																		let t263 = cat_w(lo(x21), Z1);
																		i0e6e5d808e3990d6(l, lid0, t251, x1b, x1i, 2u32, t253, t261, t254, (-1i32) as i64, t262, t263);
																	}
																	let mut t264 = t251;
																	loop {
																		x22 = icada5cf21da33cfc(l, lid0, t264, x0b, x0i, x1b, x1i, x21, &mut (*x3));
																		let t265: R<1> = R([vcneq_u32(x22[0], t13[0])]);
																		let t266: R<1> = R([vandq_u32(t264[0], t265[0])]);
																		{
																			res = R([vbslq_u32(t266[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t266[0])]);
																		}
																		t264 = R([vandq_u32(t264[0], live[0])]);
																		if any(&t264) {
																			let t267 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t264 = R([vandq_u32(t264[0], t267[0])]);
																		}
																		if !any(&t264) { break; }
																	}
																}
																let t268: R<1> = R([vandq_u32(t236[0], live[0])]);
																let t269 = x20;
																x20 = x20.wrapping_add(1u32);
																t236 = R([vandq_u32(t236[0], live[0])]);
															}
														}
													}
													let t270: R<1> = R([vbicq_u32(t199[0], t201[0])]);
													if any(&t270) {
														let mut t271 = t270;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t271[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t272 = splat(13u32);
															res = R([vbslq_u32(t271[0], t272[0], res[0])]);
															live = R([vbicq_u32(live[0], t271[0])]);
															t271 = R([vandq_u32(t271[0], live[0])]);
															if any(&t271) {
																let t273 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t271 = R([vandq_u32(t271[0], t273[0])]);
															}
															if !any(&t271) { break; }
														}
													}
												}
											}
											let t274: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t136[0])]);
											if any(&t274) {
												let t275 = x13;
												x13 = R([vsubq_u32(x13[0], t274[0])]);
											}
										}
										let t276: R<1> = R([vandq_u32(t134[0], live[0])]);
										let t277: R<1>;
										let t278 = bits(&t276);
										if t278.count_ones() <= 2 {
											let t279 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
											let t280 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
											let t281 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
											let mut t282 = [0u32; 8];
											let mut t283 = t278;
											while t283 != 0 {
												let j = t283.trailing_zeros() as usize;
												t283 &= t283 - 1;
												let t284 = i7621c10136f7c347(l, lid0, splat(u32::MAX), ((t279[8 + j] as u64) << 32 | t279[j] as u64) as usize as *const u8, t280[j], t281[j]);
												t282[j] = vgetq_lane_u32::<0>(t284[0]);
											}
											t277 = core::mem::transmute::<[u32; 8], R<1>>(t282);
										} else {
											t277 = id6c29f6d39ebf5e8(l, lid0, t276, x4, x12, x14);
										}
										x14 = R([vbslq_u32(t276[0], t277[0], x14[0])]);
										t134 = R([vandq_u32(t134[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t13[0], res[0])]);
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

/// `semi_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbafb232cc02556c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: &mut R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 1i32 != 0;
	let t1 = i480db0fd1462173c(l, lid0, live, x0, x1, x2, t0, x3, &mut (*x4));
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1i32 as u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i480db0fd1462173c(l, lid0, live, x0, x1, x2, t4, x3, &mut (*x4));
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

/// `sk_vlen`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbee39a3eaa4acd2(l: &Launch, lid0: u32, k: R<1>, mut x0: R<2>) -> R<1> {
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut x0_j: u64 = (t3[8 + j] as u64) << 32 | t3[j] as u64;
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words2(x0);
				t6[j] = x0_j as u32;
				t6[8 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs2(t6);
				let mut t7 = words1(x1);
				t7[j] = x1_j as u32;
				x1 = regs1(t7);
			}
			break;
		}
		let t8 = ge64(x0, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `sk_page_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc27f6f1b4d57d64(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<2> = t0;
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z1;
		let t7 = words1(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z1);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z2;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], x2_w[r], t9[r])));
		}
		{
			t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], x4[r], t9[r])));
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z1;
			let t24 = words1(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<1> = R([x2_w[0]]);
			let t26: R<1> = R([vsubq_u32(t23[0], t25[0])]);
			let t27 = words1(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z1;
			let t31 = words1(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z1;
			let t33: R<1> = R([vceqq_u32(t30[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `clif_f17_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc875e02d9557c8d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i4c166f9168df7e51(l, lid0, live, x0, x1, x2, x3);
	let t1 = i82c1ad7c78d343c8(l, lid0, live, x0, x1, x2, x3);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `clif_f17_side`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibca73547d2ce5fb6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32, x4: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z1; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (24u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(8u32.wrapping_mul(x3));
	x5 = R([vaddq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t2 = Z1;
	let t3 = if247f00e12432f3f(l, lid0, live, x0, x5, t2, 4u32);
	x6 = R([t3[0]]);
	let t4 = splat(4u32);
	let t5 = if247f00e12432f3f(l, lid0, live, x0, x5, t4, 4u32);
	x7 = R([t5[0]]);
	x8 = R([vshlq_u32(x4[0], vdupq_n_s32(-10))]);
	let t6: R<1> = R([vmulq_u32(t4[0], x8[0])]);
	let t7 = if247f00e12432f3f(l, lid0, live, x0, x6, t6, 4u32);
	x9 = R([t7[0]]);
	let t8: R<1> = R([vmulq_u32(t4[0], x8[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], t4[0])]);
	let t10 = if247f00e12432f3f(l, lid0, live, x0, x6, t9, 4u32);
	x10 = R([t10[0]]);
	x11 = x10;
	let mut t11 = live;
	loop {
		let t12: R<1> = R([vcltq_u32(x9[0], x10[0])]);
		t11 = R([vandq_u32(t11[0], t12[0])]);
		if !any(&t11) { break; }
		let t13: R<1> = R([vaddq_u32(x9[0], x10[0])]);
		x12 = R([vshlq_u32(t13[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
		let t14 = splat(8u32);
		let t15: R<1> = R([vmulq_u32(t14[0], x12[0])]);
		let t16: R<2>;
		let t17 = bits(&t11);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t21 = [0u32; 16];
			let mut t22 = t17;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i026e828e67d22b49(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], t20[j], 4u32);
				let t24: u64 = t23;
				t21[j] = t24 as u32;
				t21[8 + j] = (t24 >> 32) as u32;
			}
			t16 = core::mem::transmute::<[u32; 16], R<2>>(t21);
		} else {
			t16 = if247f00e12432f3f(l, lid0, t11, x0, x7, t15, 4u32);
		}
		let t25: R<1> = R([t16[0]]);
		let t26: R<1> = R([vcltq_u32(t25[0], x4[0])]);
		let t27: R<1> = R([vandq_u32(t11[0], t26[0])]);
		{
			let t28 = splat(1u32);
			let t29: R<1> = R([vaddq_u32(x12[0], t28[0])]);
			x9 = R([vbslq_u32(t27[0], t29[0], x9[0])]);
		}
		let t30: R<1> = R([vbicq_u32(t11[0], t26[0])]);
		{
			x10 = R([vbslq_u32(t30[0], x12[0], x10[0])]);
		}
	}
	let t31: R<1> = R([vcltq_u32(x9[0], x11[0])]);
	let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
	let mut t33: R<1> = t31;
	if any(&t32) {
		let t34 = splat(8u32);
		let t35: R<1> = R([vmulq_u32(t34[0], x9[0])]);
		let t36: R<2>;
		let t37 = bits(&t32);
		if t37.count_ones() <= 2 {
			let t38 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t35);
			let mut t41 = [0u32; 16];
			let mut t42 = t37;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i026e828e67d22b49(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j], t40[j], 4u32);
				let t44: u64 = t43;
				t41[j] = t44 as u32;
				t41[8 + j] = (t44 >> 32) as u32;
			}
			t36 = core::mem::transmute::<[u32; 16], R<2>>(t41);
		} else {
			t36 = if247f00e12432f3f(l, lid0, t32, x0, x7, t35, 4u32);
		}
		let t45: R<1> = R([t36[0]]);
		let t46: R<1> = R([vceqq_u32(t45[0], x4[0])]);
		t33 = R([vbslq_u32(t32[0], t46[0], t33[0])]);
	}
	let t47: R<1> = R([vandq_u32(live[0], t33[0])]);
	if any(&t47) {
		let t48 = splat(8u32);
		let t49: R<1> = R([vmulq_u32(t48[0], x9[0])]);
		let t50: R<1> = R([vaddq_u32(t49[0], t4[0])]);
		let t51: R<2>;
		let t52 = bits(&t47);
		if t52.count_ones() <= 2 {
			let t53 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t50);
			let mut t56 = [0u32; 16];
			let mut t57 = t52;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i026e828e67d22b49(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], 4u32);
				let t59: u64 = t58;
				t56[j] = t59 as u32;
				t56[8 + j] = (t59 >> 32) as u32;
			}
			t51 = core::mem::transmute::<[u32; 16], R<2>>(t56);
		} else {
			t51 = if247f00e12432f3f(l, lid0, t47, x0, x7, t50, 4u32);
		}
		let t60: R<1> = R([t51[0]]);
		res = R([vbslq_u32(t47[0], t60[0], res[0])]);
		live = R([vbicq_u32(live[0], t47[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `syms_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcbfef696fbc0c02(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `own_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd3faaeea963d9a4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 16];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, x1, x2, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t4[j] = vgetq_lane_u32::<0>(t6[0]);
				t4[8 + j] = vgetq_lane_u32::<0>(t6[1]);
			}
			t2 = core::mem::transmute::<[u32; 16], R<2>>(t4);
		} else {
			t2 = i7a883994139c7412(l, lid0, t0, x0, x1, x2, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		}
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 16];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, x1, x3, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			t7 = i7a883994139c7412(l, lid0, t0, x0, x1, x3, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		}
		let t12 = ne64(t2, t7);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_rows_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibda38fae827ca1ee(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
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
	let mut t2 = [0u32; 16];
	let mut t3 = t1;
	while t3 != 0 {
		let j = t3.trailing_zeros() as usize;
		t3 &= t3 - 1;
		let t4 = i1e345e2bc00b7dd2(l, lid0, x0, x8, x7, x5);
		t2[j] = vgetq_lane_u32::<0>(t4[0]);
		t2[8 + j] = vgetq_lane_u32::<0>(t4[1]);
	}
	t0 = core::mem::transmute::<[u32; 16], R<2>>(t2);
	x9 = t0;
	res = x9;
	return res;
}

/// `ukl_tg_reduce64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibde301271fb2d3ab(l: &Launch, lid0: u32, x0: u32, mut x1: R<2>, x2: u32, x3: u32, arg29_x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x5 = x2 & 7u32;
	x6 = x2 >> 3;
	x7 = x3.checked_div(8u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		let t0 = i29748e4104ce3d49(l, lid0, x1, x8);
		x1 = i0c8f0abfc36d3c6c(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 7))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let t5: R<1> = R([x1[0]]);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg29_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<1> = R([t7[0]]);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg29_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t8)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x9 = ((arg29_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg29_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg29_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg29_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		x9 = if46d1f2ab5c86547(l, lid0, x0, x9, t10);
		let t11 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	res = splat64(x9);
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe217721c28e2e56(l: &Launch, lid0: u32, x0: R<1>, x1: u32) -> R<1> {
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let t1 = splat(x1 & 7u32);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(t1);
	let mut t3 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some((j ^ t2[j] as usize) & 7) { Some(s) if (255u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = core::mem::transmute::<[u32; 8], R<1>>(t3);
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe9dc59cd4675c6d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = i055efe942d03c7e3(l, lid0, live, x0, x1, x2, 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x3[0], t2[0])]);
	let t4 = ia66c7ab3719bcb6e(l, lid0, live, x0, x1, x2, t1, t3, 1u32);
	x4 = R([t4[0]]);
	x5 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 76u32);
	let t5: R<1> = R([vcltq_u32(x4[0], x5[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7: R<2>;
		let t8 = bits(&live);
		let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
		let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
		let mut t13 = [0u32; 16];
		let mut t14 = t8;
		while t14 != 0 {
			let j = t14.trailing_zeros() as usize;
			t14 &= t14 - 1;
			let t15 = ib42f6084e5d3d392(l, lid0, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 0u32, t12[j]);
			let t16: u64 = t15;
			t13[j] = t16 as u32;
			t13[8 + j] = (t16 >> 32) as u32;
		}
		t7 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		x6 = R([t7[0]]);
		let t17: R<1> = R([vsubq_u32(x4[0], x5[0])]);
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i038efe0b189c8eaa(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, 80u32);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t18 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 80u32);
		}
		let t26: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		let t27: R<1> = R([vaddq_u32(x5[0], t26[0])]);
		let t28: R<1> = R([vaddq_u32(t27[0], x6[0])]);
		res = R([vbslq_u32(live[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `semi_change_semi_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibeb33faccd4ed79c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i423d8b5761c57d28(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i423d8b5761c57d28(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `sk_decode_cleared`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf0c11b4d563f5fb(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x4 = i2f27decf6a296e40(l, lid0, x0, x1, x2, x3, 1i32 != 0);
	if !(x4) {
		iea1a89895a6ffe6b(l, lid0, x0);
	}
	res = x4;
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic072bfaaed817b10(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i56f77ca24617b002(l, lid0, live, x0, x1, x2, x3);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `cand_id`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0b0d03188272c1b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_40: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z1; 3];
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
			let t9 = i923e9125912f276d(l, lid0, t6, x0, x3);
			x4_16 = (t9.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
			x4_40 = (t9.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 8];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), x4_16);
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
			} else {
				let t15 = ie713fe6cb41d6eb5(l, lid0, t6, x4_16);
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1>;
			let t17 = bits(&t6);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), x4_16);
					t18[j] = t20;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				let t21 = i33913ec16f0e851f(l, lid0, t6, x4_16);
				t16 = splat(t21);
			}
			x6 = R([vsubq_u32(t16[0], x5[0])]);
			let t22: R<1> = R([vcltq_u32(x2[0], x6[0])]);
			let t23: R<1> = R([vandq_u32(t6[0], t22[0])]);
			if any(&t23) {
				let t24: R<1> = R([vaddq_u32(x5[0], x2[0])]);
				let t25: R<2>;
				let t26 = bits(&t23);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
					let mut t28 = [0u32; 16];
					let mut t29 = t26;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), x4_16, t27[j], 1u32);
						t28[j] = vgetq_lane_u32::<0>(t30[0]);
						t28[8 + j] = vgetq_lane_u32::<0>(t30[1]);
					}
					t25 = core::mem::transmute::<[u32; 16], R<2>>(t28);
				} else {
					let t31 = splat64(x4_16 as usize as u64);
					let t32 = splat(1u32);
					t25 = i8662c43f4e55a1aa(l, lid0, t23, t31, t24, t32);
				}
				x7 = R([t25[0]]);
				let t33 = splat(a2);
				let t34: R<1> = R([vcltq_u32(x7[0], t33[0])]);
				let mut t35 = Z1;
				let t36: R<1> = R([vandq_u32(t23[0], t34[0])]);
				let t37: R<1> = R([vbicq_u32(t23[0], t34[0])]);
				{
					t35 = R([vbslq_u32(t36[0], x7[0], t35[0])]);
				}
				{
					let t38 = splat(4294967295u32);
					t35 = R([vbslq_u32(t37[0], t38[0], t35[0])]);
				}
				res = R([vbslq_u32(t23[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			let t39: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t39) {
				x2 = R([vsubq_u32(x2[0], x6[0])]);
				x3 = x4_40;
			}
			let t40: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t41 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t41[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1114ad83527c093(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	if7e9bece56f26c96(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i8662c43f4e55a1aa(l, lid0, live, t4, x1, x2);
	return res;
}


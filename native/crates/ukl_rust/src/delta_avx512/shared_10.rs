//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `drop_parts_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32089b6bcaa5eb68(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1258c1a83ec70fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1258c1a83ec70fba(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_walk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3209f188cf4be756(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = id4b06221d51aeabb(l, lid0, t1, t2, t3);
	}
}

/// `consolidate_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i321ea16135d219e1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = i869658fcd4733343(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 48);
		let t28 = i74984a7de449e320(l, lid0, live, t27);
		let t29 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vcltq_u32(t0[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		if any(&t32) {
			let t33 = i99f166f8ee1450ae(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			ie61d2b13833c175d(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35: R<1> = R([vcltq_u32(t0[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		if any(&t36) {
			i9948c5883f741b27(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43: R<1> = R([vaddq_u32(t39[0], t42[0])]);
		let t44 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45: R<1> = R([vmulq_u32(t43[0], t44[0])]);
		let t46: R<1> = R([vcltq_u32(t0[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48 = i99f166f8ee1450ae(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			i28cdb580463f4c79(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = i99f166f8ee1450ae(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 312);
		let t55 = splat(1u32);
		let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
		let t57: R<1> = R([vmulq_u32(t51[0], t56[0])]);
		let t58: R<1> = R([vcltq_u32(t0[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		if any(&t59) {
			let t60 = i99f166f8ee1450ae(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ie8b46ff15853b96b(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i1fd60d564db8228f(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i322688e35896253d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x3 = Z1;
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
		let t3 = id592e9fd1849dd25(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5: R<1> = R([vcgeq_u32(x2[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			let t7 = splat(x4_48);
			let t8: R<1> = R([vcltq_u32(x2[0], t7[0])]);
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(t6[0], t8[0])]);
			let t11: R<1> = R([vbicq_u32(t6[0], t8[0])]);
			{
				t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
			}
			{
				t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
			}
			res = R([vbslq_u32(t6[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t12) {
			x3 = splat(x4_52);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i322a03ab74eecfc7(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 31], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i4f2d4863c5eec2ca(l, lid0, live, &mut (*x0), x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i98bb28ed7202960f(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6: R<1> = R([vcltq_u32(t4[0], t5[0])]);
		t3 = R([vbslq_u32(t2[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `intern_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3246a152ca54efa6(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = if4f8b1f886891105(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		i15093de6593da407(l, lid0, x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	ifd980862627f80c9(l, lid0, x0, 56u32, x4.wrapping_add(x3));
	ifd980862627f80c9(l, lid0, x0, 40u32, x5.wrapping_add(x6));
	ifd980862627f80c9(l, lid0, x0, 32u32, x2.wrapping_add(x3));
}

/// `semi_change_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i326a22a398cb88ff(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib6dea6191f6242a9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib6dea6191f6242a9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_semi_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32a412e47c58f2c2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i37110869e29a0a31(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i37110869e29a0a31(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_sym_value`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32bf6400d51ced76(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i1a98d90487dd19e9(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33913ec16f0e851f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, x0);
	let t1 = i59cdcb0c9f4abee9(l, lid0, live, x0, 0u32);
	res = t0.wrapping_add(t1);
	return res;
}

/// `ch_name`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33c18fc931fb820f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

/// `reach`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33e515bd44c9eac0(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = Z1;
		let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
		let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
		{
			let t7 = splat(4294967295u32);
			t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
		}
		{
			let t8: R<1> = R([x2[0]]);
			t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
		}
		let t9 = i00ebfe2efd1583b5(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_join_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3420f5d7c8e21738(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibcfd127bb8111ebb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibcfd127bb8111ebb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3432fcb324aa684d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = iaae0f4af55811534(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `wv_levelled`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34384edc517d1117(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(128u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5 = splat(8u32);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10 = Z1;
	res = R([vcneq_u32(t9[0], t10[0])]);
	return res;
}

/// `merge_encsum_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3447de3ff7d7bf28(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i30d3db8d9022ddec(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i30d3db8d9022ddec(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_bloom_may`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i345e5da101564836(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u8 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u8 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u64;
	x5 = 0u64;
	x6 = 0u32;
	x3 = x1;
	x4 = x2;
	x7 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x7 as u64;
	x8 = (x5 == 0u64) as u8;
	if ((((x8) as i32)) != (0i32)) {
		x9 = 1u32;
		x10 = x9;
		x6 = x10;
	} else {
		x11 = x4.wrapping_shr(32u64 as u32) as u32;
		x12 = (x5 as u32).wrapping_add(18446744073709551615u64 as u32);
		x13 = x11 & x12;
		x14 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
		x15 = (x14 as i32) as u32;
		x16 = x3.wrapping_add(0u32);
		x17 = x16 & (18446744073709551608u64 as u32);
		x18 = x15.wrapping_mul(8u32);
		x19 = x17.wrapping_add(x18);
		let t0: u32;
		if ((3u32) < (32u32)) {
			t0 = x13.wrapping_shl(3u32 as u32);
		} else {
			t0 = 0u32;
		}
		x20 = t0;
		x21 = x19.wrapping_add(x20);
		x22 = (x0.wrapping_add((x21 as u64) as usize) as *const u64).read_unaligned();
		x23 = i1338ada4d665977c(l, lid0, live, x0, x3, x4);
		x24 = x22 & x23;
		x25 = (x24 == x23) as u8;
		x26 = 1u32;
		x27 = 0u32;
		let t1: u32;
		if ((((x25) as i32)) != (0i32)) {
			t1 = x26;
		} else {
			t1 = x27;
		}
		x28 = t1;
		x29 = x28;
		x6 = x29;
	}
	res = x6;
	return res;
}

/// `clif_rows_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3475f7f6d2f9e02d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	x2 = x1;
	x3 = (x0.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned();
	res = x3;
	return res;
}

/// `order_seal_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i347f21858a822334(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i945306a10887187f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i945306a10887187f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_written`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34b270b57e2bb40c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: bool = false;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = a0;
	x2 = 1i32 != 0;
	x3 = 0u32;
	loop {
		if !(x3 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x4 = i369924d78e255c9f(l, lid0, live, x1, x3);
		let mut t0: bool = x2;
		if t0 {
			let mut t1: bool = x4 == 8u32;
			if !t1 {
				t1 = x4 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x4 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x4 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x2 = t0;
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	x5 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	x6 = 0i32 != 0;
	x7 = 0u32;
	loop {
		if !(x7 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x6;
		if !t5 {
			let t6 = i369924d78e255c9f(l, lid0, live, x1, x7);
			t5 = t6 == 32u32;
		}
		x6 = t5;
		let t7 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t8: bool = x2;
	if t8 {
		t8 = x5 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x5 == 2u32;
		if t10 {
			t10 = x6;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		t11 = (x1.wrapping_add(0usize) as *const u32).read_unaligned() <= 16u32;
	}
	res = t11;
	return res;
}

/// `po_free`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34cea461ef200523(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	x3 = t0;
	x4 = 0u32;
	x5 = i94e684bc675db322(l, lid0, live, x0, x1b, x1i, x2);
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x5[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		x6 = splat64(0i64 as u64);
		let t4 = i554bd7cfb84d2ea9(l, lid0, t1, x0, x1b, x1i, x2, x4, &mut x6);
		let t5 = splat(6u32);
		let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
		{
			let t8 = splat(1u32);
			x3 = R([vbslq_u32(t7[0], t8[0], x3[0])]);
		}
		let t9: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t10 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = R([vcneq_u32(x3[0], t0[0])]);
	return res;
}

/// `rows_init`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34d323c57ea661fb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: *const u8, x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = splat(x6.wrapping_mul(776u32));
		let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
		let t2 = Z1;
		let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
		let t4 = splat((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t5 = words1(t3);
		stj_u32(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t6 = -2147483648i32;
		} else {
			t6 = 0i32;
		}
		let t7 = splat(x6.wrapping_mul(776u32));
		let t8: R<1> = R([vaddq_u32(x2[0], t7[0])]);
		let t9 = splat(4u32);
		let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
		let t11 = splat(t6 as u32);
		let t12 = words1(t10);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(8u32);
	let t15: R<1> = R([vaddq_u32(x1[0], t14[0])]);
	let t16 = words1(t15);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t16[j] as usize * 1));
	let t17 = splat(20u32);
	let t18: R<1> = R([vaddq_u32(x1[0], t17[0])]);
	let t19 = splat(x4);
	let t20 = words1(t18);
	stj_u32(live, t19, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	let t21 = splat(24u32);
	let t22: R<1> = R([vaddq_u32(x1[0], t21[0])]);
	let t23 = splat(x4);
	ie9bd61efa50485c8(l, lid0, live, x0, t22, x2, t23, 8u32);
}

/// `wv_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34da050ef7470ebe(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x4 = [[0u8; 24]; 16];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if ((x1) <= (1u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	if ((x1) == (2u32)) {
		let t0 = i0b136280c447bdd3(l, lid0, live, x0, x2);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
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
					let t9 = i047ccdaf7eab61d0(l, lid0, splat(u32::MAX), x0, x2);
					t7[j] = vgetq_lane_u32::<0>(t9[0]);
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
			} else {
				t5 = i047ccdaf7eab61d0(l, lid0, t3, x0, x2);
			}
			let t10 = splat(4294967295u32);
			let t11: R<1> = R([vcneq_u32(t5[0], t10[0])]);
			t4 = R([vbslq_u32(t3[0], t11[0], t4[0])]);
		}
		res = t4;
		return res;
	}
	if ((x1) == (3u32)) {
		let t12 = i44cc0483fd77e7fd(l, lid0, live, x0, x2);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15: R<1>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let mut t17 = [0u32; 16];
				let mut t18 = t16;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i047ccdaf7eab61d0(l, lid0, splat(u32::MAX), x0, x2);
					t17[j] = vgetq_lane_u32::<0>(t19[0]);
				}
				t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
			} else {
				t15 = i047ccdaf7eab61d0(l, lid0, t13, x0, x2);
			}
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vcneq_u32(t15[0], t20[0])]);
			t14 = R([vbslq_u32(t13[0], t21[0], t14[0])]);
		}
		res = t14;
		return res;
	}
	if ((x1) == (4u32)) {
		let t22 = i1cba9b614f67d330(l, lid0, live, x0, x2);
		res = splat(if t22 != 0u32 { u32::MAX } else { 0 });
		return res;
	}
	if ((x1) == (5u32)) {
		x3 = splat64(0i64 as u64);
		let t23 = splat64(x0 as usize as u64);
		let t24 = splat(x2);
		let t25 = i3f48bb5b4428981e(l, lid0, live, t23, t24, &mut x3);
		let t26: R<1> = R([vbicq_u32(live[0], t25[0])]);
		let mut t27: R<1> = t25;
		if any(&t26) {
			let t28: R<1>;
			let t29 = bits(&t26);
			if t29.count_ones() <= 2 {
				let mut t30 = [0u32; 16];
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t33 = i07636ba9ae713800(l, lid0, x0, x2, t32);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t28 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				let t34 = splat64(x0 as usize as u64);
				let t35 = splat(x2);
				let t36 = iota(0u32);
				let t37: R<1> = R([vmulq_u32(t36[0], vdupq_n_u32(24))]);
				let t38: R<1> = R([vmulhiq_u32(t36[0], vdupq_n_u32(24))]);
				let t39 = cat_w(lo(t37), lo(t38));
				let t40 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t39;
				let t41 = cat_w(lo(t40), hi(t40));
				t28 = i17c56f7c2c958498(l, lid0, t26, t34, t35, t41);
			}
			t27 = R([vbslq_u32(t26[0], t28[0], t27[0])]);
		}
		res = t27;
		return res;
	}
	res = splat(if x2 == 0u32 { u32::MAX } else { 0 });
	return res;
}

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3506d59df6f58c19(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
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
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 112);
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
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 112);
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
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 112);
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
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 112);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 112);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 112);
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
					let t54 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = i5152a721f343c588(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 112);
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
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t64 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t57 = i192e163e66e030c3(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					let t71 = i83b7fa12e9656e69(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 112);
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
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 112);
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
						let t100 = ld_u64(x0b as *const u8, t99, 112);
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
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 112);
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
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t117 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t112[16 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = core::mem::transmute::<[u32; 16], R<1>>(t114);
					} else {
						t110 = i192e163e66e030c3(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 112);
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
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 112);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 112);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 112);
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
					let t149 = i7f7bb4e2fd673500(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = bits(&t95);
					if t150.count_ones() <= 2 {
						let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t153 = t150;
						while t153 != 0 {
							let j = t153.trailing_zeros() as usize;
							t153 &= t153 - 1;
							let t154: *const u8 = ((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i8e574a2edd9c500c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t154, t151[j], t152[j]);
						}
					} else {
						let t155 = iota(0u32);
						let t156: R<1> = R([vmulq_u32(t155[0], vdupq_n_u32(200))]);
						let t157: R<1> = R([vmulhiq_u32(t155[0], vdupq_n_u32(200))]);
						let t158 = cat_w(lo(t156), lo(t157));
						let t159 = splat64((t149.as_ptr() as *const u8) as usize as u64) + t158;
						let t160 = cat_w(lo(t159), hi(t159));
						iab1fccd90e13eae9(l, lid0, t95, x0b, x0i, t160, x5, x12);
					}
					x15 = i3f6105b1c25b736d(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t161 = t95;
					loop {
						let t162: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t161 = R([vandq_u32(t161[0], t162[0])]);
						if !any(&t161) { break; }
						let mut t163 = Z1;
						let t164: R<1> = R([vandq_u32(t161[0], x9[0])]);
						let mut t165: R<1> = x9;
						if any(&t164) {
							let t166: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t167: R<1> = R([vbicq_u32(t164[0], t166[0])]);
							let mut t168: R<1> = t166;
							if any(&t167) {
								let t169 = ix_on(t167, t0);
								let t170 = ld_u64(x0b as *const u8, t169, 112);
								let t171 = ic8804ddb89aa1363(l, lid0, t167, t170, x10, x15);
								let t172: R<1> = R([vmvnq_u32(t171[0])]);
								t168 = R([vbslq_u32(t167[0], t172[0], t168[0])]);
							}
							t165 = R([vbslq_u32(t164[0], t168[0], t165[0])]);
						}
						let t173: R<1> = R([vandq_u32(t161[0], t165[0])]);
						if any(&t173) {
							t163 = R([vorrq_u32(t163[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t163[0])]);
						if any(&t174) {
							let t175 = i930c6980a72f0193(l, lid0, t174, x0b, x0i, x1, x5, x7, x15);
							let t176: R<1> = R([vmvnq_u32(t175[0])]);
							let t177: R<1> = R([vandq_u32(t174[0], t176[0])]);
							if any(&t177) {
								t163 = R([vorrq_u32(t163[0], t177[0])]);
							}
							let t178: R<1> = R([vbicq_u32(vandq_u32(t174[0], live[0]), t163[0])]);
							if any(&t178) {
								let t179: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t180: R<1> = R([vandq_u32(t178[0], t179[0])]);
								let mut t181: R<1> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t0);
									let t183 = ld_u64(x0b as *const u8, t182, 112);
									let t184 = ix_on(t180, t0);
									let t185 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t184, 112);
									let t186 = i3f8586912ec0f8ce(l, lid0, t180, t183, t185, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t187: R<1> = R([vmvnq_u32(t186[0])]);
									t181 = R([vbslq_u32(t180[0], t187[0], t181[0])]);
								}
								let t188: R<1> = R([vandq_u32(t178[0], t181[0])]);
								if any(&t188) {
									t163 = R([vorrq_u32(t163[0], t188[0])]);
								}
								let t189: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t163[0])]);
								if any(&t189) {
									let t190: R<1>;
									let t191 = bits(&t189);
									if t191.count_ones() <= 2 {
										let t192 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t193 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
										let t194 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t195 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t196 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t197 = [0u32; 16];
										let mut t198 = t191;
										while t198 != 0 {
											let j = t198.trailing_zeros() as usize;
											t198 &= t198 - 1;
											let t199 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t192[j], t193[j], 1i32, ((t194[16 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8, t195[j], t196[j]);
											t197[j] = t199;
										}
										t190 = core::mem::transmute::<[u32; 16], R<1>>(t197);
									} else {
										let t200 = splat(1i32 as u32);
										t190 = ib81a92c4e6269298(l, lid0, t189, x0b, x0i, x1, x15, t200, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t189[0], t190[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t189[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t189[0])]);
									}
								}
							}
						}
						let t201: R<1> = R([vandq_u32(t161[0], live[0])]);
						let t202 = i3f6105b1c25b736d(l, lid0, t201, t149.as_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t201[0], t202[0], x15[0])]);
						t161 = R([vandq_u32(t161[0], live[0])]);
					}
					let t203: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t203) {
						let t204: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t205 = Z1;
						let t206: R<1> = R([vandq_u32(t203[0], t204[0])]);
						let t207: R<1> = R([vbicq_u32(t203[0], t204[0])]);
						if any(&t206) {
							let t208 = i83b7fa12e9656e69(l, lid0, t206, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t205 = R([vbslq_u32(t206[0], t208[0], t205[0])]);
						}
						{
							t205 = R([vbslq_u32(t207[0], x6[0], t205[0])]);
						}
						res = R([vbslq_u32(t203[0], t205[0], res[0])]);
						live = R([vbicq_u32(live[0], t203[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t209 = ix_on(live, t0);
			let t210 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t209, 112);
			let t211: R<1>;
			let t212 = bits(&live);
			if t212.count_ones() <= 2 {
				let t213 = core::mem::transmute::<R<2>, [u32; 32]>(t210);
				let t214 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t215 = [0u32; 16];
				let mut t216 = t212;
				while t216 != 0 {
					let j = t216.trailing_zeros() as usize;
					t216 &= t216 - 1;
					let t217: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t218 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t213[16 + j] as u64) << 32 | t213[j] as u64) as usize as *const u8, t217, t214[j]);
					t215[j] = t218;
				}
				t211 = core::mem::transmute::<[u32; 16], R<1>>(t215);
			} else {
				t211 = i293d7a00d2d7d386(l, lid0, live, t210, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t211;
			let t219: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t220: R<1> = R([vandq_u32(live[0], t219[0])]);
			if any(&t220) {
				let t221: R<1>;
				let t222 = bits(&t220);
				if t222.count_ones() <= 2 {
					let t223 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t224 = [0u32; 16];
					let mut t225 = t222;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t227 = i652e6620f433241a(l, lid0, splat(u32::MAX), t226, t223[j]);
						t224[j] = t227;
					}
					t221 = core::mem::transmute::<[u32; 16], R<1>>(t224);
				} else {
					t221 = i4b4dc79fae64c8b7(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t221;
				let t228: R<1>;
				let t229 = bits(&t220);
				if t229.count_ones() <= 2 {
					let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t231 = [0u32; 16];
					let mut t232 = t229;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t234 = if8f43676eb316925(l, lid0, splat(u32::MAX), t233, t230[j]);
						t231[j] = t234;
					}
					t228 = core::mem::transmute::<[u32; 16], R<1>>(t231);
				} else {
					t228 = i1c4b07a04c32ba84(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t228;
				let t235: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t236: R<1> = R([vandq_u32(t220[0], t235[0])]);
				{
					res = R([vbslq_u32(t236[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t236[0])]);
				}
				let t237: R<1> = R([vandq_u32(t220[0], live[0])]);
				if any(&t237) {
					let t238 = ix_on(t237, t0);
					let t239 = ld_u64(x0b as *const u8, t238, 112);
					let t240: R<2>;
					let t241 = bits(&t237);
					if t241.count_ones() <= 2 {
						let t242 = core::mem::transmute::<R<2>, [u32; 32]>(t239);
						let t243 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut t244 = [0u32; 32];
						let mut t245 = t241;
						while t245 != 0 {
							let j = t245.trailing_zeros() as usize;
							t245 &= t245 - 1;
							let t246: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t247 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t242[16 + j] as u64) << 32 | t242[j] as u64) as usize as *const u8, t246, t243[j]);
							let t248: u64 = t247 as usize as u64;
							t244[j] = t248 as u32;
							t244[16 + j] = (t248 >> 32) as u32;
						}
						t240 = core::mem::transmute::<[u32; 32], R<2>>(t244);
					} else {
						t240 = i5b4c7d73de043efb(l, lid0, t237, t239, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t240;
					let t249 = addrs_w(x19, t237);
					x20 = x17;
					let mut t250 = t237;
					loop {
						let t251: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t250 = R([vandq_u32(t250[0], t251[0])]);
						if !any(&t250) { break; }
						let mut t252 = Z1;
						let t253 = ix_on(t250, t0);
						let t254 = ld_u64(x0b as *const u8, t253, 112);
						let t255: R<2>;
						let t256 = bits(&t250);
						if t256.count_ones() <= 2 {
							let t257 = core::mem::transmute::<R<2>, [u32; 32]>(t254);
							let mut t258 = [0u32; 32];
							let mut t259 = t256;
							while t259 != 0 {
								let j = t259.trailing_zeros() as usize;
								t259 &= t259 - 1;
								let t260 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t257[16 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8);
								let t261: u64 = t260 as usize as u64;
								t258[j] = t261 as u32;
								t258[16 + j] = (t261 >> 32) as u32;
							}
							t255 = core::mem::transmute::<[u32; 32], R<2>>(t258);
						} else {
							t255 = i524ceb8a82eb5d04(l, lid0, t250, t254);
						}
						i17ff651b8f259c45(l, lid0, t250, t255, 1u32);
						let t262 = i0fc1a851953186e5(l, lid0, t250, x0b, x0i, x1, x19, x20);
						let t263: R<1> = R([vmvnq_u32(t262[0])]);
						let t264: R<1> = R([vandq_u32(t250[0], t263[0])]);
						if any(&t264) {
							t252 = R([vorrq_u32(t252[0], t264[0])]);
						}
						let t265: R<1> = R([vbicq_u32(vandq_u32(t250[0], live[0]), t252[0])]);
						if any(&t265) {
							let t266: R<1>;
							let t267 = bits(&t265);
							if t267.count_ones() <= 2 {
								let t268 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
								let t269 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t270 = [0u32; 16];
								let mut t271 = t267;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t268[16 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j]);
									t270[j] = t272 as u32;
								}
								t266 = core::mem::transmute::<[u32; 16], R<1>>(t270);
							} else {
								t266 = i1c16358baa90b734(l, lid0, t265, x19, x20);
							}
							let t273: R<1>;
							let t274 = bits(&t265);
							if t274.count_ones() <= 2 {
								let t275 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t276 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let t277 = core::mem::transmute::<R<1>, [u32; 16]>(t266);
								let t278 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t279 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t280 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t281 = [0u32; 16];
								let mut t282 = t274;
								while t282 != 0 {
									let j = t282.trailing_zeros() as usize;
									t282 &= t282 - 1;
									let t283 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t275[j], t276[j], t277[j] as i32, ((t278[16 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], t280[j]);
									t281[j] = t283;
								}
								t273 = core::mem::transmute::<[u32; 16], R<1>>(t281);
							} else {
								t273 = ib81a92c4e6269298(l, lid0, t265, x0b, x0i, x1, x20, t266, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t265[0], t273[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t265[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t265[0])]);
							}
						}
						let t284: R<1> = R([vandq_u32(t250[0], live[0])]);
						let t285 = x20;
						x20 = R([vsubq_u32(x20[0], t284[0])]);
						t250 = R([vandq_u32(t250[0], live[0])]);
					}
					let t286: R<1> = R([vandq_u32(t237[0], live[0])]);
					if any(&t286) {
						res = R([vbslq_u32(t286[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t286[0])]);
					}
				}
			}
			if any(&live) {
				let t287: R<1>;
				let t288 = bits(&live);
				if t288.count_ones() <= 2 {
					let mut t289 = [0u32; 16];
					let mut t290 = t288;
					while t290 != 0 {
						let j = t290.trailing_zeros() as usize;
						t290 &= t290 - 1;
						let t291: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t292 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t291);
						t289[j] = if t292 { u32::MAX } else { 0 };
					}
					t287 = core::mem::transmute::<[u32; 16], R<1>>(t289);
				} else {
					t287 = i1a5f7af55f8b9e8e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t293: R<1> = R([vmvnq_u32(t287[0])]);
				let t294: R<1> = R([vandq_u32(live[0], t293[0])]);
				{
					res = R([vbslq_u32(t294[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t294[0])]);
				}
				if any(&live) {
					let t295 = ix_on(live, t0);
					let t296 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t295, 112);
					let t297: R<1>;
					let t298 = bits(&live);
					if t298.count_ones() <= 2 {
						let t299 = core::mem::transmute::<R<2>, [u32; 32]>(t296);
						let t300 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t301 = [0u32; 16];
						let mut t302 = t298;
						while t302 != 0 {
							let j = t302.trailing_zeros() as usize;
							t302 &= t302 - 1;
							let t303 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t299[16 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, t300[j], 2u32);
							t301[j] = t303;
						}
						t297 = core::mem::transmute::<[u32; 16], R<1>>(t301);
					} else {
						t297 = i5fc9e3d704c246fd(l, lid0, live, t296, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t297[0], x21[0])]);
					let t304 = ix_on(live, t0);
					let t305 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t304, 112);
					let t306: R<1>;
					let t307 = bits(&live);
					if t307.count_ones() <= 2 {
						let t308 = core::mem::transmute::<R<2>, [u32; 32]>(t305);
						let t309 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t310 = [0u32; 16];
						let mut t311 = t307;
						while t311 != 0 {
							let j = t311.trailing_zeros() as usize;
							t311 &= t311 - 1;
							let t312 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t308[16 + j] as u64) << 32 | t308[j] as u64) as usize as *const u8, t309[j], 3u32);
							t310[j] = t312;
						}
						t306 = core::mem::transmute::<[u32; 16], R<1>>(t310);
					} else {
						t306 = i5fc9e3d704c246fd(l, lid0, live, t305, x5, 3u32);
					}
					x22 = t306;
					let t313 = ix_on(live, t0);
					let t314 = ld_u64(x0b as *const u8, t313, 112);
					let t315: R<1>;
					let t316 = bits(&live);
					if t316.count_ones() <= 2 {
						let t317 = core::mem::transmute::<R<2>, [u32; 32]>(t314);
						let t318 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t319 = [0u32; 16];
						let mut t320 = t316;
						while t320 != 0 {
							let j = t320.trailing_zeros() as usize;
							t320 &= t320 - 1;
							let t321 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t317[16 + j] as u64) << 32 | t317[j] as u64) as usize as *const u8, t318[j]);
							t319[j] = vgetq_lane_u32::<0>(t321[0]);
						}
						t315 = core::mem::transmute::<[u32; 16], R<1>>(t319);
					} else {
						t315 = i1076c85d08a18ff8(l, lid0, live, t314, x21);
					}
					x23 = t315;
					let t322 = ix_on(live, t0);
					let t323 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t322, 112);
					let t324: R<1>;
					let t325 = bits(&live);
					if t325.count_ones() <= 2 {
						let t326 = core::mem::transmute::<R<2>, [u32; 32]>(t323);
						let t327 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t328 = [0u32; 16];
						let mut t329 = t325;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t326[16 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, t327[j]);
							t328[j] = if t330 { u32::MAX } else { 0 };
						}
						t324 = core::mem::transmute::<[u32; 16], R<1>>(t328);
					} else {
						t324 = i9b718872bf565273(l, lid0, live, t323, x1);
					}
					let mut t331 = Z1;
					let t332: R<1> = R([vandq_u32(live[0], t324[0])]);
					let t333: R<1> = R([vbicq_u32(live[0], t324[0])]);
					{
						let t334 = splat((-1i32) as u32);
						t331 = R([vbslq_u32(t332[0], t334[0], t331[0])]);
					}
					{
						let t335 = splat(1i32 as u32);
						t331 = R([vbslq_u32(t333[0], t335[0], t331[0])]);
					}
					x24 = t331;
					let t336: R<1>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let mut t338 = [0u32; 16];
						let mut t339 = t337;
						while t339 != 0 {
							let j = t339.trailing_zeros() as usize;
							t339 &= t339 - 1;
							let t340 = i01089102cb6f5ae7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)));
							t338[j] = vgetq_lane_u32::<0>(t340[0]);
						}
						t336 = core::mem::transmute::<[u32; 16], R<1>>(t338);
					} else {
						t336 = i73121896beded335(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t336[0], x25[0])]);
					let t341: R<1>;
					let t342 = bits(&live);
					if t342.count_ones() <= 2 {
						let t343 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t344 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t345 = [0u32; 16];
						let mut t346 = t342;
						while t346 != 0 {
							let j = t346.trailing_zeros() as usize;
							t346 &= t346 - 1;
							let t347: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t348 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t347, t343[j] as i32, t344[j] != 0);
							t345[j] = if t348 { u32::MAX } else { 0 };
						}
						t341 = core::mem::transmute::<[u32; 16], R<1>>(t345);
					} else {
						t341 = i0d3979b85dfbf37b(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t341;
					let t349: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t350: R<1>;
					let t351 = bits(&live);
					if t351.count_ones() <= 2 {
						let t352 = core::mem::transmute::<R<1>, [u32; 16]>(t349);
						let t353 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t354 = [0u32; 16];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t357 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t356, t352[j] as i32, t353[j] != 0);
							t354[j] = if t357 { u32::MAX } else { 0 };
						}
						t350 = core::mem::transmute::<[u32; 16], R<1>>(t354);
					} else {
						t350 = i0d3979b85dfbf37b(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t349, x25);
					}
					x27 = t350;
					let t358: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t359: R<1> = R([vandq_u32(live[0], t358[0])]);
					if any(&t359) {
						let t360: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t361: R<1> = R([vmvnq_u32(x27[0])]);
						let t362: R<1> = R([vorrq_u32(t360[0], t361[0])]);
						let t363: R<1> = R([vandq_u32(t359[0], t362[0])]);
						{
							res = R([vbslq_u32(t363[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t363[0])]);
						}
						let t364: R<1> = R([vandq_u32(t359[0], live[0])]);
						if any(&t364) {
							let t365 = ix_on(t364, t0);
							let t366 = ld_u64(x0b as *const u8, t365, 112);
							let t367 = i0533ed96cd310afb(l, lid0, t364, t366, x21);
							x29 = i3f6105b1c25b736d(l, lid0, t364, t367.as_ptr() as *const u8, 0u32);
							let mut t368 = t364;
							loop {
								let t369: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t368 = R([vandq_u32(t368[0], t369[0])]);
								if !any(&t368) { break; }
								let mut t370 = Z1;
								let t371 = i930c6980a72f0193(l, lid0, t368, x0b, x0i, x1, x5, x21, x29);
								let t372: R<1> = R([vmvnq_u32(t371[0])]);
								let t373: R<1> = R([vbicq_u32(t368[0], t372[0])]);
								let mut t374: R<1> = t372;
								if any(&t373) {
									let t375 = i89c082118f31457e(l, lid0, t373, x0b, x0i, x1, x5, x29, -1i32);
									let t376: R<1> = R([vmvnq_u32(t375[0])]);
									t374 = R([vbslq_u32(t373[0], t376[0], t374[0])]);
								}
								let t377: R<1> = R([vandq_u32(t368[0], t374[0])]);
								if any(&t377) {
									t370 = R([vorrq_u32(t370[0], t377[0])]);
								}
								let t378: R<1> = R([vbicq_u32(vandq_u32(t368[0], live[0]), t370[0])]);
								if any(&t378) {
									let t379: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t380: R<1>;
									let t381 = bits(&t378);
									if t381.count_ones() <= 2 {
										let t382 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t383 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
										let t384 = core::mem::transmute::<R<1>, [u32; 16]>(t379);
										let t385 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t386 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t387 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t388 = [0u32; 16];
										let mut t389 = t381;
										while t389 != 0 {
											let j = t389.trailing_zeros() as usize;
											t389 &= t389 - 1;
											let t390 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t382[j], t383[j], t384[j] as i32, ((t385[16 + j] as u64) << 32 | t385[j] as u64) as usize as *const u8, t386[j], t387[j]);
											t388[j] = t390;
										}
										t380 = core::mem::transmute::<[u32; 16], R<1>>(t388);
									} else {
										t380 = ib81a92c4e6269298(l, lid0, t378, x0b, x0i, x1, x29, t379, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t378[0], t380[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t378[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t378[0])]);
									}
								}
								let t391: R<1> = R([vandq_u32(t368[0], live[0])]);
								let t392 = i3f6105b1c25b736d(l, lid0, t391, t367.as_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t391[0], t392[0], x29[0])]);
								t368 = R([vandq_u32(t368[0], live[0])]);
							}
							let t393: R<1> = R([vandq_u32(t364[0], live[0])]);
							if any(&t393) {
								res = R([vbslq_u32(t393[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t393[0])]);
							}
						}
					}
					if any(&live) {
						let t394 = ix_on(live, t0);
						let t395 = ld_u64(x0b as *const u8, t394, 112);
						let t396: R<2>;
						let t397 = bits(&live);
						if t397.count_ones() <= 2 {
							let t398 = core::mem::transmute::<R<2>, [u32; 32]>(t395);
							let mut t399 = [0u32; 32];
							let mut t400 = t397;
							while t400 != 0 {
								let j = t400.trailing_zeros() as usize;
								t400 &= t400 - 1;
								let t401 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t398[16 + j] as u64) << 32 | t398[j] as u64) as usize as *const u8);
								let t402: u64 = t401 as usize as u64;
								t399[j] = t402 as u32;
								t399[16 + j] = (t402 >> 32) as u32;
							}
							t396 = core::mem::transmute::<[u32; 32], R<2>>(t399);
						} else {
							t396 = i524ceb8a82eb5d04(l, lid0, live, t395);
						}
						x30 = t396;
						let t403 = addrs_w(x30, live);
						x31 = R([vbslq_u32(live[0], x23[0], x31[0])]);
						let mut t404 = Z1;
						let t405: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t406: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t405) {
							let t407 = ix_on(t405, t0);
							let t408 = ld_u64(x0b as *const u8, t407, 112);
							let t409: R<1>;
							let t410 = bits(&t405);
							if t410.count_ones() <= 2 {
								let t411 = core::mem::transmute::<R<2>, [u32; 32]>(t408);
								let t412 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let mut t413 = [0u32; 16];
								let mut t414 = t410;
								while t414 != 0 {
									let j = t414.trailing_zeros() as usize;
									t414 &= t414 - 1;
									let t415 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t411[16 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j]);
									t413[j] = vgetq_lane_u32::<0>(t415[0]);
								}
								t409 = core::mem::transmute::<[u32; 16], R<1>>(t413);
							} else {
								t409 = i1076c85d08a18ff8(l, lid0, t405, t408, x22);
							}
							t404 = R([vbslq_u32(t405[0], t409[0], t404[0])]);
						}
						{
							t404 = R([vbslq_u32(t406[0], x23[0], t404[0])]);
						}
						x32 = R([vbslq_u32(live[0], t404[0], x32[0])]);
						let mut t416 = live;
						loop {
							let t417: R<1> = R([vcltq_u32(x31[0], x32[0])]);
							t416 = R([vandq_u32(t416[0], t417[0])]);
							if !any(&t416) { break; }
							let mut t418 = Z1;
							i17ff651b8f259c45(l, lid0, t416, x30, 1u32);
							let t419 = ix_on(t416, t0);
							let t420 = ld_u64(x0b as *const u8, t419, 112);
							let t421 = ic8804ddb89aa1363(l, lid0, t416, t420, x22, x31);
							let t422: R<1> = R([vmvnq_u32(t421[0])]);
							let t423: R<1> = R([vbicq_u32(t416[0], t422[0])]);
							let mut t424: R<1> = t422;
							if any(&t423) {
								let t425 = i930c6980a72f0193(l, lid0, t423, x0b, x0i, x1, x5, x22, x31);
								let t426: R<1> = R([vmvnq_u32(t425[0])]);
								t424 = R([vbslq_u32(t423[0], t426[0], t424[0])]);
							}
							let t427: R<1> = R([vbicq_u32(t416[0], t424[0])]);
							let mut t428: R<1> = t424;
							if any(&t427) {
								let t429 = i89c082118f31457e(l, lid0, t427, x0b, x0i, x1, x5, x31, 1i32);
								let t430: R<1> = R([vmvnq_u32(t429[0])]);
								t428 = R([vbslq_u32(t427[0], t430[0], t428[0])]);
							}
							let t431: R<1> = R([vandq_u32(t416[0], t428[0])]);
							if any(&t431) {
								t418 = R([vorrq_u32(t418[0], t431[0])]);
							}
							let t432: R<1> = R([vbicq_u32(vandq_u32(t416[0], live[0]), t418[0])]);
							if any(&t432) {
								let t433: R<1>;
								let t434 = bits(&t432);
								if t434.count_ones() <= 2 {
									let t435 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t436 = core::mem::transmute::<R<1>, [u32; 16]>(x31);
									let t437 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t438 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t439 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t440 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t441 = [0u32; 16];
									let mut t442 = t434;
									while t442 != 0 {
										let j = t442.trailing_zeros() as usize;
										t442 &= t442 - 1;
										let t443 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t435[j], t436[j], t437[j] as i32, ((t438[16 + j] as u64) << 32 | t438[j] as u64) as usize as *const u8, t439[j], t440[j]);
										t441[j] = t443;
									}
									t433 = core::mem::transmute::<[u32; 16], R<1>>(t441);
								} else {
									t433 = ib81a92c4e6269298(l, lid0, t432, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t432[0], t433[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t432[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t432[0])]);
								}
							}
							let t444: R<1> = R([vandq_u32(t416[0], live[0])]);
							let t445 = x31;
							x31 = R([vsubq_u32(x31[0], t444[0])]);
							t416 = R([vandq_u32(t416[0], live[0])]);
						}
						if any(&live) {
							let t446: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t447: R<1> = R([vmvnq_u32(x27[0])]);
							let t448: R<1> = R([vorrq_u32(t446[0], t447[0])]);
							let t449: R<1> = R([vandq_u32(live[0], t448[0])]);
							{
								res = R([vbslq_u32(t449[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t449[0])]);
							}
							if any(&live) {
								x33 = R([vbslq_u32(live[0], x22[0], x33[0])]);
								let mut t450 = live;
								loop {
									let t451: R<1> = R([vcneq_u32(x33[0], t7[0])]);
									let t452: R<1> = R([vcneq_u32(x33[0], x21[0])]);
									let t453: R<1> = R([vandq_u32(t451[0], t452[0])]);
									t450 = R([vandq_u32(t450[0], t453[0])]);
									if !any(&t450) { break; }
									let t454 = ix_on(t450, t0);
									let t455 = ld_u64(x0b as *const u8, t454, 112);
									let t456 = i134db8613b1ab0de(l, lid0, t450, t455, x33);
									let t457 = iota(0u32);
									let t458 = ix_on(t450, t457);
									let t459 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t458, 80);
									x33 = R([vbslq_u32(t450[0], t459[0], x33[0])]);
								}
								let t460: R<1> = R([vceqq_u32(x33[0], x21[0])]);
								let t461: R<1> = R([vandq_u32(live[0], t460[0])]);
								if any(&t461) {
									x33 = x22;
									let mut t462 = t461;
									loop {
										let t463: R<1> = R([vcneq_u32(x33[0], x21[0])]);
										t462 = R([vandq_u32(t462[0], t463[0])]);
										if !any(&t462) { break; }
										let mut t464 = Z1;
										let t465 = ix_on(t462, t0);
										let t466 = ld_u64(x0b as *const u8, t465, 112);
										let t467 = i134db8613b1ab0de(l, lid0, t462, t466, x33);
										x35 = 0u32;
										let t468: R<1>;
										let t469 = bits(&t462);
										if t469.count_ones() <= 2 {
											let mut t470 = [0u32; 16];
											let mut t471 = t469;
											while t471 != 0 {
												let j = t471.trailing_zeros() as usize;
												t471 &= t471 - 1;
												let t472: *const u8 = ((t467.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t473 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t472);
												t470[j] = t473;
											}
											t468 = core::mem::transmute::<[u32; 16], R<1>>(t470);
										} else {
											t468 = i042de1e4b481dca5(l, lid0, t462, t467.as_ptr() as *const u8, 0u32);
										}
										x36 = t468;
										let mut t474 = t462;
										loop {
											let t475 = splat(x35);
											let t476: R<1> = R([vcltq_u32(t475[0], x36[0])]);
											t474 = R([vandq_u32(t474[0], t476[0])]);
											if !any(&t474) { break; }
											let mut t477 = Z1;
											i17ff651b8f259c45(l, lid0, t474, x30, 1u32);
											let t478 = ix_on(t474, t0);
											let t479 = ld_u64(x0b as *const u8, t478, 112);
											let t480 = splat(x35);
											x37 = id89523e91c215e86(l, lid0, t474, t479, t467.as_ptr() as *const u8, 0u32, t480);
											let t481: R<1> = R([vceqq_u32(x37[0], t7[0])]);
											let t482: R<1> = R([vcgeq_u32(x37[0], x23[0])]);
											let t483: R<1> = R([vorrq_u32(t481[0], t482[0])]);
											let t484: R<1> = R([vbicq_u32(t474[0], t483[0])]);
											let mut t485: R<1> = t483;
											if any(&t484) {
												let t486 = ix_on(t484, t0);
												let t487 = ld_u64(x0b as *const u8, t486, 112);
												let t488 = iota(0u32);
												let t489 = ix_on(t484, t488);
												let t490 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t489, 80);
												let t491 = ic8804ddb89aa1363(l, lid0, t484, t487, t490, x37);
												let t492: R<1> = R([vmvnq_u32(t491[0])]);
												t485 = R([vbslq_u32(t484[0], t492[0], t485[0])]);
											}
											let t493: R<1> = R([vbicq_u32(t474[0], t485[0])]);
											let mut t494: R<1> = t485;
											if any(&t493) {
												let t495 = i930c6980a72f0193(l, lid0, t493, x0b, x0i, x1, x5, x21, x37);
												let t496: R<1> = R([vmvnq_u32(t495[0])]);
												t494 = R([vbslq_u32(t493[0], t496[0], t494[0])]);
											}
											let t497: R<1> = R([vbicq_u32(t474[0], t494[0])]);
											let mut t498: R<1> = t494;
											if any(&t497) {
												let t499 = i89c082118f31457e(l, lid0, t497, x0b, x0i, x1, x5, x37, -1i32);
												let t500: R<1> = R([vmvnq_u32(t499[0])]);
												t498 = R([vbslq_u32(t497[0], t500[0], t498[0])]);
											}
											let t501: R<1> = R([vandq_u32(t474[0], t498[0])]);
											if any(&t501) {
												t477 = R([vorrq_u32(t477[0], t501[0])]);
											}
											let t502: R<1> = R([vbicq_u32(vandq_u32(t474[0], live[0]), t477[0])]);
											if any(&t502) {
												let t503: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t504: R<1>;
												let t505 = bits(&t502);
												if t505.count_ones() <= 2 {
													let t506 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t507 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
													let t508 = core::mem::transmute::<R<1>, [u32; 16]>(t503);
													let t509 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t510 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t511 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t512 = [0u32; 16];
													let mut t513 = t505;
													while t513 != 0 {
														let j = t513.trailing_zeros() as usize;
														t513 &= t513 - 1;
														let t514 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t506[j], t507[j], t508[j] as i32, ((t509[16 + j] as u64) << 32 | t509[j] as u64) as usize as *const u8, t510[j], t511[j]);
														t512[j] = t514;
													}
													t504 = core::mem::transmute::<[u32; 16], R<1>>(t512);
												} else {
													t504 = ib81a92c4e6269298(l, lid0, t502, x0b, x0i, x1, x37, t503, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t502[0], t504[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t502[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t502[0])]);
												}
											}
											let t515: R<1> = R([vandq_u32(t474[0], live[0])]);
											let t516 = x35;
											x35 = x35.wrapping_add(1u32);
											t474 = R([vandq_u32(t474[0], live[0])]);
										}
										let t517: R<1> = R([vbicq_u32(vandq_u32(t462[0], live[0]), t464[0])]);
										if any(&t517) {
											let t518 = iota(0u32);
											let t519 = ix_on(t517, t518);
											let t520 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t519, 80);
											x33 = R([vbslq_u32(t517[0], t520[0], x33[0])]);
										}
										let t521: R<1> = R([vandq_u32(t462[0], live[0])]);
										t462 = R([vandq_u32(t462[0], live[0])]);
									}
									let t522: R<1> = R([vandq_u32(t461[0], live[0])]);
									if any(&t522) {
										res = R([vbslq_u32(t522[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t522[0])]);
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t523 = live;
									loop {
										let t524 = splat(x38);
										let t525: R<1> = R([vcltq_u32(t524[0], x23[0])]);
										t523 = R([vandq_u32(t523[0], t525[0])]);
										if !any(&t523) { break; }
										let mut t526 = Z1;
										i17ff651b8f259c45(l, lid0, t523, x30, 1u32);
										let t527 = ix_on(t523, t0);
										let t528 = ld_u64(x0b as *const u8, t527, 112);
										let t529 = splat(x38);
										let t530 = ic8804ddb89aa1363(l, lid0, t523, t528, x21, t529);
										let t531: R<1> = R([vmvnq_u32(t530[0])]);
										let t532: R<1> = R([vbicq_u32(t523[0], t531[0])]);
										let mut t533: R<1> = t531;
										if any(&t532) {
											let t534 = ix_on(t532, t0);
											let t535 = ld_u64(x0b as *const u8, t534, 112);
											let t536 = splat(x38);
											let t537 = ic8804ddb89aa1363(l, lid0, t532, t535, x22, t536);
											t533 = R([vbslq_u32(t532[0], t537[0], t533[0])]);
										}
										let t538: R<1> = R([vbicq_u32(t523[0], t533[0])]);
										let mut t539: R<1> = t533;
										if any(&t538) {
											let t540 = splat(x38);
											let t541 = i930c6980a72f0193(l, lid0, t538, x0b, x0i, x1, x5, x21, t540);
											let t542: R<1> = R([vmvnq_u32(t541[0])]);
											t539 = R([vbslq_u32(t538[0], t542[0], t539[0])]);
										}
										let t543: R<1> = R([vbicq_u32(t523[0], t539[0])]);
										let mut t544: R<1> = t539;
										if any(&t543) {
											let t545 = splat(x38);
											let t546 = i89c082118f31457e(l, lid0, t543, x0b, x0i, x1, x5, t545, -1i32);
											let t547: R<1> = R([vmvnq_u32(t546[0])]);
											t544 = R([vbslq_u32(t543[0], t547[0], t544[0])]);
										}
										let t548: R<1> = R([vandq_u32(t523[0], t544[0])]);
										if any(&t548) {
											t526 = R([vorrq_u32(t526[0], t548[0])]);
										}
										let t549: R<1> = R([vbicq_u32(vandq_u32(t523[0], live[0]), t526[0])]);
										if any(&t549) {
											let t550: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t551: R<1>;
											let t552 = bits(&t549);
											if t552.count_ones() <= 2 {
												let t553 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t554 = core::mem::transmute::<R<1>, [u32; 16]>(t550);
												let t555 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t556 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t557 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t558 = [0u32; 16];
												let mut t559 = t552;
												while t559 != 0 {
													let j = t559.trailing_zeros() as usize;
													t559 &= t559 - 1;
													let t560 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t553[j], x38, t554[j] as i32, ((t555[16 + j] as u64) << 32 | t555[j] as u64) as usize as *const u8, t556[j], t557[j]);
													t558[j] = t560;
												}
												t551 = core::mem::transmute::<[u32; 16], R<1>>(t558);
											} else {
												let t561 = splat(x38);
												t551 = ib81a92c4e6269298(l, lid0, t549, x0b, x0i, x1, t561, t550, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t549[0], t551[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t549[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t549[0])]);
											}
										}
										let t562: R<1> = R([vandq_u32(t523[0], live[0])]);
										let t563 = x38;
										x38 = x38.wrapping_add(1u32);
										t523 = R([vandq_u32(t523[0], live[0])]);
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

/// `ch_view_node_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i353605ab1b6da8e1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(3u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(3u32);
		let t7: R<1> = R([vceqq_u32(x0[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			t8 = R([vbslq_u32(t9[0], t0[0], t8[0])]);
		}
		{
			let t11 = splat(6u32);
			let t12: R<1> = R([vceqq_u32(x0[0], t11[0])]);
			let mut t13 = Z1;
			let t14: R<1> = R([vandq_u32(t10[0], t12[0])]);
			let t15: R<1> = R([vbicq_u32(t10[0], t12[0])]);
			{
				let t16 = splat(4294967295u32);
				t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
			}
			{
				let t17 = splat(1u32);
				t13 = R([vbslq_u32(t15[0], t17[0], t13[0])]);
			}
			t8 = R([vbslq_u32(t10[0], t13[0], t8[0])]);
		}
		t2 = R([vbslq_u32(t4[0], t8[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3537ed7bc29a6d45(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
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
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t10: R<1> = R([vaddq_u32(t9[0], t5[0])]);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], t10[0])]);
		let t13 = splat(480u32);
		let t14: R<1> = R([vaddq_u32(t13[0], t12[0])]);
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<1>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t24: R<1> = R([vaddq_u32(t23[0], t2[0])]);
		let t25: R<1> = R([vmulq_u32(t11[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t13[0], t25[0])]);
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30: R<1> = R([vcltq_u32(t29[0], x6[0])]);
			t28 = R([vandq_u32(t28[0], t30[0])]);
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = ic6e3d9144be532e0(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = iota(x5i);
			let t34 = ix_on(t28, t33);
			let t35 = ld_u64(x5b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *const u8, t34, 128);
			let t36 = ne64(t32, t35);
			let t37: R<1> = R([vandq_u32(t28[0], t36[0])]);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t37[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t37[0])]);
			}
			let t39: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		let t41: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t41) {
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t41[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t41[0])]);
		}
	}
	if any(&live) {
		let t43: R<2>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t47 = [0u32; 32];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t45[16 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, x2, t46[j]);
				let t50: u64 = t49 as usize as u64;
				t47[j] = t50 as u32;
				t47[16 + j] = (t50 >> 32) as u32;
			}
			t43 = core::mem::transmute::<[u32; 32], R<2>>(t47);
		} else {
			t43 = i60db4647eb154cc9(l, lid0, live, x0, x2, x3);
		}
		x12 = t43;
		let t51 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x13);
			let t54: R<1> = R([vcltq_u32(t53[0], x6[0])]);
			t52 = R([vandq_u32(t52[0], t54[0])]);
			if !any(&t52) { break; }
			let t55: R<2>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t59 = [0u32; 32];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t57[16 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], x13);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[16 + j] = (t62 >> 32) as u32;
				}
				t55 = core::mem::transmute::<[u32; 32], R<2>>(t59);
			} else {
				let t63 = splat(x13);
				t55 = ida10d64194e4ab8c(l, lid0, t52, x12, x7, t63);
			}
			let t64 = iota(x5i);
			let t65 = ix_on(t52, t64);
			let t66 = ld_u64(x5b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t65, 128);
			let t67 = ne64(t55, t66);
			let t68: R<1> = R([vandq_u32(t52[0], t67[0])]);
			{
				let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t68[0], t69[0], res[0])]);
				live = R([vbicq_u32(live[0], t68[0])]);
			}
			let t70: R<1> = R([vandq_u32(t52[0], live[0])]);
			let t71 = x13;
			x13 = x13.wrapping_add(1u32);
			t52 = R([vandq_u32(t52[0], live[0])]);
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t72[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `delta_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3582eea3a10c77e6(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i17446045e25d06db(l, lid0, arg5, x1);
	res = (t0.wrapping_add(3u64.wrapping_mul(4u64) as usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `umax`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3587e9efd9ca59e9(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `intern_hash_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i359b593ba5af7f05(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5e0ae8cd6d6e8ce2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5e0ae8cd6d6e8ce2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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


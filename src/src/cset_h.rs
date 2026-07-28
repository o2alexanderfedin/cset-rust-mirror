use super::*;
use crate::{__builtin___memcpy_chk, __builtin_object_size};

pub const XXH_PRIME64_1: u64 = 0x9E3779B185EBCA87;

pub const XXH_PRIME64_2: u64 = 0xC2B2AE3D27D4EB4F;

pub const XXH_PRIME64_3: u64 = 0x165667B19E3779F9;

pub const XXH_PRIME64_4: u64 = 0x85EBCA77C2B2AE63;

pub const XXH_PRIME64_5: u64 = 0x27D4EB2F165667C5;

pub const XXH_CPU_LITTLE_ENDIAN: i32 = 1;

/// xxhash algorithm
pub(crate) type XXH64HashT = u64;

pub(crate) type XxhU64 = XXH64HashT;

#[inline]
pub(crate) extern "C" fn xxh_rotl64(x: XxhU64, r: i32) -> XxhU64 {
    return x << r | x >> 64 - r;
}

pub const cset__DEFAULT_SEED: i32 = 2718182;

pub(crate) type XxhU8 = u8;

#[inline]
pub(crate) extern "C" fn xxh_read_le64(mem_ptr_1: *const ()) -> XxhU64 {
    let byte_ptr: *const XxhU8 = mem_ptr_1 as *const XxhU8;
    return unsafe { *byte_ptr.offset(0 as isize) } as XxhU64 |
                                    (unsafe { *byte_ptr.offset(1 as isize) } as XxhU64) << 8 |
                                (unsafe { *byte_ptr.offset(2 as isize) } as XxhU64) << 16 |
                            (unsafe { *byte_ptr.offset(3 as isize) } as XxhU64) << 24 |
                        (unsafe { *byte_ptr.offset(4 as isize) } as XxhU64) << 32 |
                    (unsafe { *byte_ptr.offset(5 as isize) } as XxhU64) << 40 |
                (unsafe { *byte_ptr.offset(6 as isize) } as XxhU64) << 48 |
            (unsafe { *byte_ptr.offset(7 as isize) } as XxhU64) << 56;
}

#[inline]
pub(crate) extern "C" fn xxh_read_le64_align(ptr: *const ()) -> XxhU64 {
    return xxh_read_le64(ptr);
}

pub(crate) type XXH32HashT = u32;

pub(crate) type XxhU32 = XXH32HashT;

pub(crate) extern "C" fn xxh_swap32(x: XxhU32) -> XxhU32 {
    return x << 24 & 4278190080u32 | x << 8 & 16711680 as XxhU32 |
                x >> 8 & 65280 as XxhU32 | x >> 24 & 255 as XxhU32;
}

pub(crate) extern "C" fn xxh_read32(mem_ptr_1: *const ()) -> XxhU32 {
    let mut val: XxhU32 = 0 as XxhU32;
    unsafe {
        __builtin___memcpy_chk(&raw mut val as *mut (), mem_ptr_1,
            core::mem::size_of::<XxhU32>() as u64,
            unsafe { __builtin_object_size(&raw mut val as *const (), 0) })
    };
    return val;
}

pub(crate) extern "C" fn xxh64_round(mut acc: XxhU64, input: XxhU64)
    -> XxhU64 {
    acc = acc.wrapping_add(input.wrapping_mul(XXH_PRIME64_2 as u64));
    acc = xxh_rotl64(acc, 31);
    acc = acc.wrapping_mul(XXH_PRIME64_1 as u64);
    return acc;
}

pub(crate) extern "C" fn xxh64_merge_round(mut acc: XxhU64, mut val: XxhU64)
    -> XxhU64 {
    val = xxh64_round(0 as XxhU64, val);
    acc ^= val;
    acc =
        acc.wrapping_mul(XXH_PRIME64_1 as
                    u64).wrapping_add(XXH_PRIME64_4 as u64);
    return acc;
}

#[inline]
pub(crate) extern "C" fn xxh_read_le32(ptr: *const ()) -> XxhU32 {
    return if XXH_CPU_LITTLE_ENDIAN != 0 {
            xxh_read32(ptr)
        } else { xxh_swap32(xxh_read32(ptr)) };
}

#[inline]
pub(crate) extern "C" fn xxh_read_le32_align(ptr: *const ()) -> XxhU32 {
    return xxh_read_le32(ptr);
}

pub(crate) extern "C" fn xxh64_avalanche(mut h64: XxhU64) -> XxhU64 {
    h64 ^= h64 >> 33;
    h64 = h64.wrapping_mul(XXH_PRIME64_2 as u64);
    h64 ^= h64 >> 29;
    h64 = h64.wrapping_mul(XXH_PRIME64_3 as u64);
    h64 ^= h64 >> 32;
    return h64;
}

pub(crate) extern "C" fn xxh64_finalize(mut h64: XxhU64,
    mut ptr: *const XxhU8, mut len: u64) -> XxhU64 {
    len &= 31 as u64;
    while len >= 8 as u64 {
        let k1: XxhU64 =
            xxh64_round(0 as XxhU64, xxh_read_le64_align(ptr as *const ())) as
                XxhU64;
        {
            let __n = 8;
            let __p = &mut ptr;
            *__p = unsafe { (*__p).offset(__n as isize) };
        };
        h64 ^= k1 as XxhU64;
        h64 =
            xxh_rotl64(h64,
                        27).wrapping_mul(XXH_PRIME64_1 as
                        u64).wrapping_add(XXH_PRIME64_4 as u64);
        len = len.wrapping_sub(8 as u64);
    }
    if len >= 4 as u64 {
        h64 ^=
            (xxh_read_le32_align(ptr as *const ()) as
                    XxhU64).wrapping_mul(XXH_PRIME64_1 as u64);
        {
            let __n = 4;
            let __p = &mut ptr;
            *__p = unsafe { (*__p).offset(__n as isize) };
        };
        h64 =
            xxh_rotl64(h64,
                        23).wrapping_mul(XXH_PRIME64_2 as
                        u64).wrapping_add(XXH_PRIME64_3 as u64);
        len = len.wrapping_sub(4 as u64);
    }
    while len > 0 as u64 {
        h64 ^=
            (unsafe {
                        *{
                                let __p = &mut ptr;
                                let __t = *__p;
                                *__p = unsafe { (*__p).offset(1) };
                                __t
                            }
                    } as u64).wrapping_mul(XXH_PRIME64_5 as u64);
        h64 = xxh_rotl64(h64, 11).wrapping_mul(XXH_PRIME64_1 as u64);
        { let __p = &mut len; *__p = (*__p).wrapping_sub(1); *__p };
    }
    return xxh64_avalanche(h64);
}

#[inline]
pub(crate) extern "C" fn xxh64_endian_align(mut input: *const XxhU8, len: u64,
    seed: XxhU64) -> XxhU64 {
    let b_end: *const XxhU8 =
        if !(input).is_null() {
            unsafe { input.add(len as usize) }
        } else { 0 as *mut () as *const XxhU8 };
    let mut h64: XxhU64 = 0 as XxhU64;
    if len >= 32 as u64 {
        let limit: *const XxhU8 = unsafe { b_end.offset(-(32 as isize)) };
        let mut v1: XxhU64 =
            seed.wrapping_add(XXH_PRIME64_1 as
                        u64).wrapping_add(XXH_PRIME64_2 as u64);
        let mut v2: XxhU64 = seed.wrapping_add(XXH_PRIME64_2 as u64);
        let mut v3: XxhU64 = seed.wrapping_add(0 as XxhU64);
        let mut v4: XxhU64 = seed.wrapping_sub(XXH_PRIME64_1 as u64);
        '__b2: loop {
            '__c2: loop {
                v1 = xxh64_round(v1, xxh_read_le64_align(input as *const ()));
                {
                    let __n = 8;
                    let __p = &mut input;
                    *__p = unsafe { (*__p).offset(__n as isize) };
                };
                v2 = xxh64_round(v2, xxh_read_le64_align(input as *const ()));
                {
                    let __n = 8;
                    let __p = &mut input;
                    *__p = unsafe { (*__p).offset(__n as isize) };
                };
                v3 = xxh64_round(v3, xxh_read_le64_align(input as *const ()));
                {
                    let __n = 8;
                    let __p = &mut input;
                    *__p = unsafe { (*__p).offset(__n as isize) };
                };
                v4 = xxh64_round(v4, xxh_read_le64_align(input as *const ()));
                {
                    let __n = 8;
                    let __p = &mut input;
                    *__p = unsafe { (*__p).offset(__n as isize) };
                };
                break '__c2;
            }
            if !(input <= limit) { break '__b2; }
        }
        h64 =
            xxh_rotl64(v1,
                            1).wrapping_add(xxh_rotl64(v2,
                            7)).wrapping_add(xxh_rotl64(v3,
                        12)).wrapping_add(xxh_rotl64(v4, 18));
        h64 = xxh64_merge_round(h64, v1);
        h64 = xxh64_merge_round(h64, v2);
        h64 = xxh64_merge_round(h64, v3);
        h64 = xxh64_merge_round(h64, v4);
    } else { h64 = seed.wrapping_add(XXH_PRIME64_5 as u64); }
    h64 = h64.wrapping_add(len as XxhU64);
    return xxh64_finalize(h64, input, len);
}

#[inline]
pub(crate) extern "C" fn xxh64_endian_align_h(mut input: *const XxhU8,
    len: u64, seed: XxhU64) -> XxhU64 {
    let b_end: *const XxhU8 =
        if !(input).is_null() {
            unsafe { input.add(len as usize) }
        } else { 0 as *mut () as *const XxhU8 };
    let mut h64: XxhU64 = 0 as XxhU64;
    if len >= 32 as u64 {
        let limit: *const XxhU8 = unsafe { b_end.offset(-(32 as isize)) };
        let mut v1: XxhU64 =
            seed.wrapping_add(XXH_PRIME64_1 as
                        u64).wrapping_add(XXH_PRIME64_2 as u64);
        let mut v2: XxhU64 = seed.wrapping_sub(XXH_PRIME64_2 as u64);
        let mut v3: XxhU64 = seed.wrapping_add(XXH_PRIME64_3 as u64);
        let mut v4: XxhU64 = seed.wrapping_sub(XXH_PRIME64_1 as u64);
        '__b3: loop {
            '__c3: loop {
                v1 = xxh64_round(v1, xxh_read_le64_align(input as *const ()));
                {
                    let __n = 8;
                    let __p = &mut input;
                    *__p = unsafe { (*__p).offset(__n as isize) };
                };
                v2 = xxh64_round(v2, xxh_read_le64_align(input as *const ()));
                {
                    let __n = 8;
                    let __p = &mut input;
                    *__p = unsafe { (*__p).offset(__n as isize) };
                };
                v3 = xxh64_round(v3, xxh_read_le64_align(input as *const ()));
                {
                    let __n = 8;
                    let __p = &mut input;
                    *__p = unsafe { (*__p).offset(__n as isize) };
                };
                v4 = xxh64_round(v4, xxh_read_le64_align(input as *const ()));
                {
                    let __n = 8;
                    let __p = &mut input;
                    *__p = unsafe { (*__p).offset(__n as isize) };
                };
                break '__c3;
            }
            if !(input <= limit) { break '__b3; }
        }
        h64 =
            xxh_rotl64(v1,
                            1).wrapping_add(xxh_rotl64(v2,
                            7)).wrapping_add(xxh_rotl64(v3,
                        12)).wrapping_add(xxh_rotl64(v4, 18));
        h64 = xxh64_merge_round(h64, v1);
        h64 = xxh64_merge_round(h64, v2);
        h64 = xxh64_merge_round(h64, v3);
        h64 = xxh64_merge_round(h64, v4);
    } else { h64 = seed.wrapping_add(XXH_PRIME64_1 as u64); }
    h64 = h64.wrapping_add(len as XxhU64);
    return xxh64_finalize(h64, input, len);
}

pub(crate) extern "C" fn xxh64(input: *const (), len: u64, seed: XXH64HashT)
    -> XXH64HashT {
    return xxh64_endian_align(input as *const XxhU8, len, seed);
}

pub(crate) extern "C" fn xxh64_h(input: *const (), len: u64, seed: XXH64HashT)
    -> XXH64HashT {
    return xxh64_endian_align_h(input as *const XxhU8, len, seed);
}

pub(crate) type CsetU8 = u8;

pub(crate) type CsetU64 = u64;

pub(crate) extern "C" fn cset__hash1_callback(memptr: *mut (), size: u64)
    -> CsetU64 {
    return xxh64(memptr as *const (), size, cset__DEFAULT_SEED as XXH64HashT);
}

pub(crate) extern "C" fn cset__hash2_callback(memptr: *mut (), size: u64)
    -> CsetU64 {
    return xxh64_h(memptr as *const (), size,
                cset__DEFAULT_SEED as XXH64HashT) | 1 as XXH64HashT;
}

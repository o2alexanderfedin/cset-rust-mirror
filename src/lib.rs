#![allow(unused_imports, dead_code)]

mod src;
mod test;
use crate::test::{
    BucketsCharN12bucketsChar, BucketsNodeN12bucketsNode,
    CsetValueCharN15csetValueChar, CsetValueIntN14csetValueInt,
    CsetValueNodeN15csetValueNode,
    TestCsetAddBucketsIntN26testCsetAddBucketsInt,
    TestCsetAddCsetValueIntN29testCsetAddCsetValueInt,
    TestCsetClearBucketsIntN28testCsetClearBucketsInt,
    TestCsetClearCsetValueIntN31testCsetClearCsetValueInt,
    TestCsetContainsBucketsIntN31testCsetContainsBucketsInt,
    TestCsetContainsCsetValueIntN34testCsetContainsCsetValueInt,
    TestCsetDifferenceBucketsIntN33testCsetDifferenceBucketsInt,
    TestCsetDifferenceCsetValueIntN36testCsetDifferenceCsetValueInt,
    TestCsetIntersectionBucketsIntN35testCsetIntersectionBucketsInt,
    TestCsetIntersectionCsetValueIntN38testCsetIntersectionCsetValueInt,
    TestCsetIterationBucketsIntN32testCsetIterationBucketsInt,
    TestCsetIterationCsetValueIntN35testCsetIterationCsetValueInt,
    TestCsetRemoveBucketsIntN29testCsetRemoveBucketsInt,
    TestCsetRemoveCsetValueIntN32testCsetRemoveCsetValueInt,
    TestCsetResizeBucketsIntN29testCsetResizeBucketsInt,
    TestCsetResizeCsetValueIntN32testCsetResizeCsetValueInt,
    TestCsetUnionBucketsIntN28testCsetUnionBucketsInt,
    TestCsetUnionCsetValueIntN31testCsetUnionCsetValueInt,
    TestCsetUniqueBucketsIntN29testCsetUniqueBucketsInt,
    TestCsetUniqueCsetValueIntN32testCsetUniqueCsetValueInt,
    TestCustomComparatorBucketsNodeN36testCustomComparatorBucketsNode,
    TestCustomComparatorCsetValueNodeN39testCustomComparatorCsetValueNode,
    TestDefaultBytesComparatorBucketsIntN42testDefaultBytesComparatorBucketsInt,
    TestDefaultBytesComparatorCsetValueIntN45testDefaultBytesComparatorCsetValueInt,
    __main_inner,
};

pub(crate) type DarwinSizeT = u64;

#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 { return __main_inner(); }

pub(crate) type BucketsNode = BucketsNodeN12bucketsNode;

pub(crate) type BucketsChar = BucketsCharN12bucketsChar;

pub(crate) type CsetValueNode = CsetValueNodeN15csetValueNode;

pub(crate) type CsetValueChar = CsetValueCharN15csetValueChar;

pub(crate) type CsetValueInt = CsetValueIntN14csetValueInt;

pub(crate) type TestCsetAddBucketsInt =
    TestCsetAddBucketsIntN26testCsetAddBucketsInt;

pub(crate) type TestCsetAddCsetValueInt =
    TestCsetAddCsetValueIntN29testCsetAddCsetValueInt;

pub(crate) type TestCsetClearBucketsInt =
    TestCsetClearBucketsIntN28testCsetClearBucketsInt;

pub(crate) type TestCsetClearCsetValueInt =
    TestCsetClearCsetValueIntN31testCsetClearCsetValueInt;

pub(crate) type TestCsetContainsBucketsInt =
    TestCsetContainsBucketsIntN31testCsetContainsBucketsInt;

pub(crate) type TestCsetContainsCsetValueInt =
    TestCsetContainsCsetValueIntN34testCsetContainsCsetValueInt;

pub(crate) type TestCsetDifferenceBucketsInt =
    TestCsetDifferenceBucketsIntN33testCsetDifferenceBucketsInt;

pub(crate) type TestCsetDifferenceCsetValueInt =
    TestCsetDifferenceCsetValueIntN36testCsetDifferenceCsetValueInt;

pub(crate) type TestCsetIntersectionBucketsInt =
    TestCsetIntersectionBucketsIntN35testCsetIntersectionBucketsInt;

pub(crate) type TestCsetIntersectionCsetValueInt =
    TestCsetIntersectionCsetValueIntN38testCsetIntersectionCsetValueInt;

pub(crate) type TestCsetIterationBucketsInt =
    TestCsetIterationBucketsIntN32testCsetIterationBucketsInt;

pub(crate) type TestCsetIterationCsetValueInt =
    TestCsetIterationCsetValueIntN35testCsetIterationCsetValueInt;

pub(crate) type TestCsetRemoveBucketsInt =
    TestCsetRemoveBucketsIntN29testCsetRemoveBucketsInt;

pub(crate) type TestCsetRemoveCsetValueInt =
    TestCsetRemoveCsetValueIntN32testCsetRemoveCsetValueInt;

pub(crate) type TestCsetResizeBucketsInt =
    TestCsetResizeBucketsIntN29testCsetResizeBucketsInt;

pub(crate) type TestCsetResizeCsetValueInt =
    TestCsetResizeCsetValueIntN32testCsetResizeCsetValueInt;

pub(crate) type TestCsetUnionBucketsInt =
    TestCsetUnionBucketsIntN28testCsetUnionBucketsInt;

pub(crate) type TestCsetUnionCsetValueInt =
    TestCsetUnionCsetValueIntN31testCsetUnionCsetValueInt;

pub(crate) type TestCsetUniqueBucketsInt =
    TestCsetUniqueBucketsIntN29testCsetUniqueBucketsInt;

pub(crate) type TestCsetUniqueCsetValueInt =
    TestCsetUniqueCsetValueIntN32testCsetUniqueCsetValueInt;

pub(crate) type TestCustomComparatorBucketsNode =
    TestCustomComparatorBucketsNodeN36testCustomComparatorBucketsNode;

pub(crate) type TestCustomComparatorCsetValueNode =
    TestCustomComparatorCsetValueNodeN39testCustomComparatorCsetValueNode;

pub(crate) type TestDefaultBytesComparatorBucketsInt =
    TestDefaultBytesComparatorBucketsIntN42testDefaultBytesComparatorBucketsInt;

pub(crate) type TestDefaultBytesComparatorCsetValueInt =
    TestDefaultBytesComparatorCsetValueIntN45testDefaultBytesComparatorCsetValueInt;

extern "C" {
    fn __transpiler_isa(child: i32, ancestor: i32)
    -> bool;
    fn __builtin_object_size(_: *const (), _: i32)
    -> u64;
    fn __builtin___memcpy_chk(_: *mut (), _: *const (), _: u64, _: u64)
    -> *mut ();
    fn malloc(__size: u64)
    -> *mut ();
    fn free(_: *mut ())
    -> ();
    fn __assert_rtn(_: *const i8, _: *const i8, _: i32, _: *const i8)
    -> ();
    fn memcmp(__s1: *const (), __s2: *const (), __n: u64)
    -> i32;
    fn __builtin_expect(_: i64, _: i64)
    -> i64;
}

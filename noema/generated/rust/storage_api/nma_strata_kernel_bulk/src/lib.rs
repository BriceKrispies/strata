#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_cmp::*;
use nma_std_eq::*;
use nma_std_set::*;
use nma_strata_types::*;

#[derive(Clone)]
pub struct Tstrata_kernel_bulk_BatchSpec {
pub f_0: Tstrata_kernel_bulk_BulkKind,
pub f_1: Tstrata_types_ObjectTypeId,
pub f_2: u32,
}

impl Tstrata_kernel_bulk_BatchSpec {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_bulk_BatchSpec { f_0: Tstrata_kernel_bulk_BulkKind { v: Arc::new(__nm_Tstrata_kernel_bulk_BulkKind::C0) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u32 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_bulk_BulkKind {
C0,
C1,
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_bulk_BulkKind { pub v: Arc<__nm_Tstrata_kernel_bulk_BulkKind> }

impl Tstrata_kernel_bulk_BulkKind {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_bulk_BulkKind { v: Arc::new(__nm_Tstrata_kernel_bulk_BulkKind::C0) } }
}


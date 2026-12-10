//! orbecore's hole stacks ([`HoleStacks`]): the orbecore-ops call this crate's callers made
//! before the interface existed, its refusal's words kept whole.

use orbecore_record::brep::Brep;
use orbecore_record::hole_stacks::{Options, Stacks};
use orbe_kernel_api::hole_stacks::{HoleStacks, HoleStacksRefused};

use super::Orbecore;

impl HoleStacks for Orbecore {
    fn hole_stacks(&self, records: &[&Brep], o: &Options) -> Result<Stacks, HoleStacksRefused> {
        orbecore_ops::hole_stacks::hole_stacks(records, o).map_err(|e| HoleStacksRefused(e.to_string()))
    }
}

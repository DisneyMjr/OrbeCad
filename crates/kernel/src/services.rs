//! orbecore's services that the application still uses beside the kernel interface's families
//! (`crate::route`), until each moves behind it: helpers and the display plan.
//! They read records and data; none
//! makes a body, so none is routed (`docs/design/kernel-layer.md` §2).
//!
//! The rest of OrbeCad takes them from here, never from orbecore's crates directly: this
//! crate is orbecore's adapter, and `cargo xtask layers` keeps the other crates off orbecore.
//! Grouped as `orbecore-ops` groups them, under the same module names, so a call keeps its
//! path below `services`.

use orbecore_record::Vec3;

use crate::body::Body;

pub use orbecore_ops::ClassifiedPoint;
pub use orbecore_ops::Error;
pub use orbecore_ops::ErrorClass;
pub use orbecore_ops::FailureCode;
pub use orbecore_ops::PointNormalFace;
pub use orbecore_ops::cancel;
pub use orbecore_ops::constraint;
pub use orbecore_ops::dxf;
pub use orbecore_ops::face_pair;
pub use orbecore_ops::face_surface;
pub use orbecore_ops::joint_turn;
pub use orbecore_ops::mesh;
pub use orbecore_ops::mid_joint;
pub use orbecore_ops::mid_sheet;
pub use orbecore_ops::paper_gaps;
pub use orbecore_ops::profile;
pub use orbecore_ops::round_face;
pub use orbecore_ops::section_corners;
pub use orbecore_ops::session;
pub use orbecore_ops::shaft_spline;
pub use orbecore_ops::sketch_arc;
pub use orbecore_ops::sweep;
pub use orbecore_ops::tube_cope;
pub use orbecore_ops::unit_direction;
pub use orbecore_ops::{Body as ExactBody, CheckLevel, Order, Result, boolean, make_box, make_sphere, measure};

/// How far record edge `edge` of `body`, on its exact trimmed curve, passes from `point`. `None`
/// where the record doesn't convert, the index is past the edges, or the kernel finds no point.
pub fn exact_edge_distance(body: &Body, edge: usize, point: Vec3) -> Option<f64> {
    let (exact, order) = orbecore_ops::Body::from_record(body.record(), true).ok()?;
    exact.edge_closest_point(&order, edge, [point.x, point.y, point.z]).ok()?.map(|p| p.distance)
}

/// The display plan and meshes (`orbecore-tess`).
pub mod tess {
    pub use orbecore_tess::EvalCurve;
    pub use orbecore_tess::EvalSurface;
    pub use orbecore_tess::FacePlan;
    pub use orbecore_tess::Mesh;
    pub use orbecore_tess::PoleNode;
    pub use orbecore_tess::PoleRule;
    pub use orbecore_tess::ShapeLimit;
    pub use orbecore_tess::TessPlan;
    pub use orbecore_tess::Unshaped;
    pub use orbecore_tess::mesh;
    pub use orbecore_tess::plan;
    pub use orbecore_tess::simplify;
    pub use orbecore_tess::triangulate_planar;
    pub use orbecore_tess::triangulate_union;
}

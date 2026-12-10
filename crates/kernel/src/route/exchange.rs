//! The router's exchange helpers ([`orbe_kernel_api::Exchange`]).

use cadmpeg_ir::document::{CadIr, Model};
use orbecore_record::brep::Brep;
use orbe_kernel_api::{CadirBodies, CadirRefused, CadirWritten, Exchange, OpKind};

use super::{Which, which};
use crate::backend::Orbecore;

/// `text` as a STEP string literal, quoted and escaped.
pub fn step_string(text: &str) -> String {
    match which(OpKind::Exchange) {
        Which::Orbecore => Orbecore.step_string(text),
    }
}

/// Every body region of `ir` read into a record, its pcurves without a closed form made as a STEP
/// import's are ([`crate::import_trims`]).
pub fn read_cadir(ir: &CadIr) -> CadirBodies {
    match which(OpKind::Exchange) {
        Which::Orbecore => Orbecore.read_cadir(ir),
    }
}

/// `record` appended to `model` as one body named `name`, its ids `<id_prefix>:<kind>#<key>`. A
/// record CADIR cannot hold is [`CadirRefused`] with the kernel's words.
pub fn write_cadir(model: &mut Model, record: &Brep, id_prefix: &str, name: Option<&str>) -> Result<CadirWritten, CadirRefused> {
    match which(OpKind::Exchange) {
        Which::Orbecore => Orbecore.write_cadir(model, record, id_prefix, name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_routed_exchange_is_orbecores() {
        for text in ["plain", "it's", "back\\slash", "Grüße"] {
            assert_eq!(step_string(text), orbecore_step::write::string(text));
        }
        let made = crate::box_solid(orbecore_record::Vec3::new(0.0, 0.0, 0.0), orbecore_record::Vec3::new(10.0, 20.0, 30.0)).unwrap();
        let record = made.record();
        let mut routed = Model::default();
        let mut direct = Model::default();
        let w = write_cadir(&mut routed, record, "orbe:part-1", Some("box")).unwrap();
        let d = orbecore_cadir::write_body(&mut direct, record, "orbe:part-1", Some("box")).unwrap();
        assert_eq!(routed, direct);
        assert_eq!((&w.body, &w.regions, &w.faces, &w.edges), (&d.body, &d.regions, &d.faces, &d.edges));
        // a record CADIR refuses carries orbecore's words whole
        let mut bad = record.clone();
        bad.faces.clear();
        let words = orbecore_cadir::write_body(&mut Model::default(), &bad, "orbe:part-2", None).unwrap_err().to_string();
        assert_eq!(write_cadir(&mut Model::default(), &bad, "orbe:part-2", None).unwrap_err(), CadirRefused(words));
    }
}

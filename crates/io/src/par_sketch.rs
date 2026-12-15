//! Reads Solid Edge planar profile records as defined in cadmpeg's public format notes.
//! https://github.com/cadmpeg/cadmpeg/blob/v0.7.5/docs/formats/solidedge.md#3-psm-object-storage
//! The public specification is by the cadmpeg project (CC BY 4.0).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

type Point = [f64; 2];

struct Object<'a> {
    class: &'a str,
    data: &'a [u8],
}

enum Curve {
    Line(Point, Point),
    Circle(Point, f64),
    Arc(Point, f64, f64, f64),
}

fn word(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn integer(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

fn number(data: &[u8], at: usize) -> Option<f64> {
    let value = f64::from_le_bytes(data.get(at..at + 8)?.try_into().ok()?);
    (value.is_finite() && value.abs() < 1e6).then_some(value)
}

fn point(data: &[u8], at: usize) -> Option<Point> {
    Some([1000.0 * number(data, at)?, 1000.0 * number(data, at + 8)?])
}

// Conservative subset of the root directory and cluster/segment directory.
// Unknown layouts must not redirect profile recovery to another object store.
fn utf16(data: &[u8]) -> Option<String> {
    if !data.len().is_multiple_of(2) {
        return None;
    }
    let words = data.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>();
    String::from_utf16(&words).ok()
}

pub(crate) fn profile_store(roots: &[u8], clusters: &[u8], segments: &[u8]) -> Option<()> {
    let mut roots = roots.strip_prefix(b"root")?;
    let mut doc = false;
    while integer(roots, 0)? != 0 {
        let id = integer(roots, 0)?;
        let size = (integer(roots, 4)? as usize).checked_mul(2)?.checked_add(8)?;
        let name = utf16(roots.get(8..size)?)?;
        if name == "DocStore" {
            if doc || id >= 8192 {
                return None;
            }
            doc = true;
        }
        roots = roots.get(size..)?;
    }
    if !doc || roots.len() != 4 || !clusters.starts_with(b"clst") || !segments.starts_with(b"stab") {
        return None;
    }
    let flags = segments.get(8..)?;
    if integer(segments, 4)? as usize != flags.len() || flags.first() != Some(&1) {
        return None;
    }
    let count = integer(clusters, 4)? as usize;
    let mut entries = clusters.get(12..)?;
    let mut found = false;
    for _ in 0..count {
        let end = (integer(entries, 0)? as usize).checked_add(15)?;
        let name = utf16(entries.get(15..end)?)?;
        if integer(entries, 11)? == 0 {
            if found || name != "PSMcluster0\0" {
                return None;
            }
            found = true;
        }
        entries = entries.get(end..)?;
    }
    (found && entries.is_empty()).then_some(())
}

fn type_table(table: &[u8]) -> Option<(Vec<&str>, Vec<u16>)> {
    if !table.starts_with(b"ePyT") {
        return None;
    }
    let mut at = 20;
    let mut names = Vec::new();
    for index in 0..u32::from(word(table, 10)?) {
        if integer(table, at + 16)? != index {
            return None;
        }
        let size = usize::from(word(table, at + 28)?);
        let name = table.get(at + 30..at + 30 + size)?.strip_suffix(&[0])?;
        names.push(std::str::from_utf8(name).ok()?);
        at += 32 + size + usize::from(word(table, at + 30 + size)?);
    }
    let compact = table.get(at..)?;
    if !compact.starts_with(b"ePyT") {
        return None;
    }
    let forms = (0..usize::from(word(compact, 10)?)).map(|index| word(compact, 38 + 26 * index)).collect::<Option<Vec<_>>>()?;
    Some((names, forms))
}

fn objects<'a>(cluster: &'a [u8], space: &[u8], table: &'a [u8]) -> Option<BTreeMap<u32, Object<'a>>> {
    let (names, forms) = type_table(table)?;
    let count = word(space, 4)?;
    if !space.starts_with(b"sseg") || integer(cluster, 0)? != 0x6c90_f544 || integer(cluster, 4)? != u32::from(count) {
        return None;
    }
    let mut at = 12 + 2 * usize::from(word(space, 10)?);
    let mut offsets = Vec::new();
    for _ in 0..count {
        let size = usize::from(word(space, at)?);
        let item = space.get(at + 2..at + 2 + size)?;
        at += 2 + size;
        if size == 16 {
            continue;
        }
        let offset = integer(item, 0)? as usize;
        let id = integer(item, 4)?;
        let form = word(item, 8)? >> 6;
        let flags = word(item, 14)?;
        let class = if flags & 0x2000 == 0 { forms.get(usize::from(form)).copied().filter(|value| *value != u16::MAX).unwrap_or(form) } else { form };
        if offset < 8 || offset >= cluster.len() || id >= 8192 {
            return None;
        }
        offsets.push((offset, id, form, class));
    }
    if at != space.len() {
        return None;
    }
    offsets.sort_unstable();
    let mut result = BTreeMap::new();
    for (index, &(offset, id, form, class)) in offsets.iter().enumerate() {
        let end = offsets.get(index + 1).map_or(cluster.len(), |object| object.0);
        let data = cluster.get(offset..end)?;
        if word(data, 0)? != 0x5151 || word(data, 2)? != form || integer(data, 4)? != id {
            return None;
        }
        let class = *names.get(usize::from(class))?;
        if result.insert(id, Object { class, data }).is_some() {
            return None;
        }
    }
    Some(result)
}

fn curve(object: &Object<'_>) -> Option<Curve> {
    let data = object.data;
    let center = point(data, 10)?;
    match object.class {
        "CLSID_JLine2d" => Some(Curve::Line(center, point(data, 26)?)),
        "CLSID_JCircle2d" | "CLSID_JArc2d" => {
            let radius = 1000.0 * number(data, 26)?;
            if radius <= 0.0 {
                return None;
            }
            if object.class == "CLSID_JCircle2d" {
                return Some(Curve::Circle(center, radius));
            }
            let (start, end) = (number(data, 35)?, number(data, 43)?);
            let (start, end) = match *data.get(34)? {
                0 => (end, start),
                1 => (start, end),
                _ => return None,
            };
            Some(Curve::Arc(center, radius, start, end))
        }
        _ => None,
    }
}

fn curve_class(class: &str) -> bool {
    matches!(class, "CLSID_JLine2d" | "CLSID_JArc2d" | "CLSID_JCircle2d")
}

fn ends(curve: &Curve) -> Option<[Point; 2]> {
    match *curve {
        Curve::Line(a, b) => Some([a, b]),
        Curve::Arc([x, y], radius, start, end) => Some([start, end].map(|angle| [x + radius * angle.cos(), y + radius * angle.sin()])),
        Curve::Circle(_, _) => None,
    }
}

// Old standalone profiles can retain references to replaced arc IDs. Admit replacements only
// for a single profile, with one candidate arc per missing ID and a closed, unbranched result.
fn closed_after_recovery(curves: &[Curve]) -> bool {
    let endpoints: Vec<Point> = curves.iter().filter_map(ends).flatten().collect();
    endpoints.len() <= 2048
        && endpoints.len() >= 4
        && endpoints.iter().all(|[x, y]| endpoints.iter().filter(|[u, v]| (x - u).hypot(y - v) < 0.00001).count() == 2)
}

fn dxf(curves: &[Curve]) -> Option<String> {
    let mut text = String::from("0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
    for curve in curves {
        match *curve {
            Curve::Line([x, y], [ex, ey]) => writeln!(text, "0\nLINE\n8\n0\n10\n{x}\n20\n{y}\n11\n{ex}\n21\n{ey}").ok()?,
            Curve::Circle([x, y], radius) => writeln!(text, "0\nCIRCLE\n8\n0\n10\n{x}\n20\n{y}\n40\n{radius}").ok()?,
            Curve::Arc([x, y], radius, start, end) => {
                let start = start.to_degrees().rem_euclid(360.0);
                let end = end.to_degrees().rem_euclid(360.0);
                writeln!(text, "0\nARC\n8\n0\n10\n{x}\n20\n{y}\n40\n{radius}\n50\n{start}\n51\n{end}").ok()?;
            }
        }
    }
    text.push_str("0\nENDSEC\n0\nEOF\n");
    Some(text)
}

pub(crate) fn profile_dxf(cluster: &[u8], space: &[u8], table: &[u8]) -> Option<String> {
    let objects = objects(cluster, space, table)?;
    let mut profiles = objects.values().filter(|object| object.class == "CLSID_JProfile2d");
    let profile = profiles.next()?.data;
    if profiles.next().is_some() {
        return None;
    }
    let count = integer(profile, 8)? as usize;
    if count > 8192 {
        return None;
    }
    let ids = (0..count).map(|i| integer(profile, 12 + 4 * i)).collect::<Option<BTreeSet<_>>>()?;
    let mut curves = Vec::new();
    let mut missing = 0;
    for id in &ids {
        match objects.get(id) {
            Some(object) if curve_class(object.class) => curves.push(curve(object)?),
            Some(object) if matches!(object.class, "CLSID_JFilletCns2d" | "CLSID_JHoriz2d" | "CLSID_JVert2d" | "CLSID_JKeyPoint2d") => (),
            Some(_) => return None,
            None if *id == u32::MAX => (),
            None => missing += 1,
        }
    }
    if missing > 0 {
        let arcs = objects.iter().filter(|entry| entry.1.class == "CLSID_JArc2d" && !ids.contains(entry.0));
        let replacements = arcs.map(|(_, object)| curve(object)).collect::<Option<Vec<_>>>()?;
        if replacements.len() != missing {
            return None;
        }
        curves.extend(replacements);
        if !closed_after_recovery(&curves) {
            return None;
        }
    }
    if curves.is_empty() {
        return None;
    }
    dxf(&curves)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(class: u16, id: u32, size: usize) -> Vec<u8> {
        let mut data = vec![0; size];
        data[..2].copy_from_slice(&0x5151u16.to_le_bytes());
        data[2..4].copy_from_slice(&class.to_le_bytes());
        data[4..8].copy_from_slice(&id.to_le_bytes());
        data
    }

    fn fixture(arc_center: f64) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let mut types = vec![0; 20];
        types[..4].copy_from_slice(b"ePyT");
        types[10..12].copy_from_slice(&3u16.to_le_bytes());
        for (i, class) in ["CLSID_JProfile2d", "CLSID_JLine2d", "CLSID_JArc2d"].into_iter().enumerate() {
            let mut entry = [0; 30];
            entry[16..20].copy_from_slice(&(i as u32).to_le_bytes());
            entry[28..30].copy_from_slice(&((class.len() + 1) as u16).to_le_bytes());
            types.extend(entry);
            types.extend(class.bytes());
            types.extend([0, 0, 0]);
        }
        types.extend(b"ePyT");
        types.extend([0; 16]);
        let mut profile = record(0, 1, 20);
        profile[8..12].copy_from_slice(&2u32.to_le_bytes());
        profile[12..16].copy_from_slice(&2u32.to_le_bytes());
        profile[16..20].copy_from_slice(&3u32.to_le_bytes());
        let mut line = record(1, 2, 42);
        line[10..18].copy_from_slice(&(-0.01f64).to_le_bytes());
        line[26..34].copy_from_slice(&0.01f64.to_le_bytes());
        let mut arc = record(2, 4, 51);
        arc[10..18].copy_from_slice(&arc_center.to_le_bytes());
        arc[26..34].copy_from_slice(&0.01f64.to_le_bytes());
        arc[35..43].copy_from_slice(&std::f64::consts::PI.to_le_bytes());
        let mut space = Vec::from(b"sseg\x03\0\0\0\0\0\0\0");
        let mut cluster = Vec::from(0x6c90_f544u32.to_le_bytes());
        cluster.extend(3u32.to_le_bytes());
        for data in [profile, line, arc] {
            space.extend(20u16.to_le_bytes());
            space.extend((cluster.len() as u32).to_le_bytes());
            space.extend(&data[4..8]);
            let form = u16::from_le_bytes([data[2], data[3]]);
            space.extend((form << 6).to_le_bytes());
            space.extend([0; 10]);
            cluster.extend(data);
        }
        (cluster, space, types)
    }

    #[test]
    fn par_profile_recovers_a_closed_outline_with_a_replaced_arc() {
        let (cluster, space, types) = fixture(0.0);
        let text = profile_dxf(&cluster, &space, &types).unwrap();
        assert_eq!(text.matches("\nLINE\n").count(), 1);
        assert_eq!(text.matches("\nARC\n").count(), 1);
        assert!(text.contains("10\n-10\n"));
        assert!(text.contains("50\n0\n51\n180\n"));
    }

    #[test]
    fn par_profile_refuses_a_replacement_that_does_not_close_the_outline() {
        let (cluster, space, types) = fixture(0.001);
        assert!(profile_dxf(&cluster, &space, &types).is_none());
    }

    #[test]
    fn par_profile_rejects_truncated_streams() {
        let (cluster, space, types) = fixture(0.0);
        for length in 0..space.len() {
            assert!(profile_dxf(&cluster, &space[..length], &types).is_none());
        }
    }
}

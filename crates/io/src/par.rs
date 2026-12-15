//! Desktop Solid Edge import, using the separately packaged cadmpeg executable.
#[path = "par_sketch.rs"]
mod sketch;

use crate::{IoError, Result, limits};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const COMPOUND_SIGNATURE: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];
const TIMEOUT: Duration = Duration::from_secs(120);

pub(crate) fn to_step(bytes: &[u8], name: &str) -> Result<String> {
    convert(bytes, name, "solidedge")
}

fn convert(bytes: &[u8], name: &str, format: &str) -> Result<String> {
    let fail = |message: &str| IoError::Invalid(format!("{name}: {message}"));
    if format == "solidedge" && !bytes.starts_with(&COMPOUND_SIGNATURE) {
        return Err(fail("o conteúdo não corresponde a uma peça Solid Edge .par"));
    }

    let io_error = |error: std::io::Error| fail(&error.to_string());
    let executable = match std::env::var_os("ORBE_CADMPEG") {
        Some(path) => {
            if !Path::new(&path).is_absolute() {
                return Err(fail("ORBE_CADMPEG deve indicar o caminho absoluto do executável cadmpeg"));
            }
            path.into()
        }
        None => std::env::current_exe().map_err(io_error)?.with_file_name(if cfg!(windows) { "cadmpeg.exe" } else { "cadmpeg" }),
    };
    let directory = tempfile::tempdir().map_err(io_error)?;
    let source = directory.path().join(if format == "xt" { "part.x_b" } else { "part.par" });
    let output = directory.path().join("part.step");
    let diagnostics = directory.path().join("diagnostics.txt");
    fs::write(&source, bytes).map_err(io_error)?;

    let mut command = Command::new(executable);
    command
        .arg("convert")
        .arg(&source)
        .args(["--input-format", format, "-o"])
        .arg(&output)
        .args(["--reject-errors", "--reject-empty", "--reject-lossy=decode", "--reject-lossy-floor", "error"])
        .current_dir(directory.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(File::create(&diagnostics).map_err(io_error)?);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command.spawn().map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            fail("leitor .par ausente. Instale a versão do OrbeCad com o leitor incluído ou configure ORBE_CADMPEG")
        } else {
            fail(&format!("não foi possível iniciar o leitor .par: {error}"))
        }
    })?;
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < TIMEOUT => std::thread::sleep(Duration::from_millis(25)),
            result => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(match result {
                    Err(error) => fail(&format!("falha ao aguardar o leitor .par: {error}")),
                    _ => fail("o leitor .par excedeu o tempo limite"),
                });
            }
        }
    };
    {
        let mut message = Vec::new();
        File::open(diagnostics).map_err(io_error)?.take(16384).read_to_end(&mut message).map_err(io_error)?;
        let reason = String::from_utf8_lossy(&message);
        if !status.success() && format == "solidedge" && reason.contains("solidedge/body.decode-pending: document has no primary partition stream") {
            let xt = embedded_xt(bytes).map_err(|e| fail(&format!("{}; {e}", reason.trim())))?;
            return convert(&xt, name, "xt");
        }
        if !status.success() || reason.contains("geometry_transferred=false") || (format == "xt" && !reason.contains("geometry_transferred=true")) {
            return Err(fail(&format!("falha na transferência de geometria ({format}, {status}). {}", reason.trim())));
        }
    }

    let maximum = limits::max_step_bytes() as u64;
    let converted = File::open(output).map_err(|error| fail(&format!("o leitor .par não gerou STEP: {error}")))?;
    limits::check(limits::Kind::Step, converted.metadata().map_err(io_error)?.len()).map_err(IoError::Invalid)?;
    let mut data = Vec::new();
    converted.take(maximum.saturating_add(1)).read_to_end(&mut data).map_err(io_error)?;
    limits::check(limits::Kind::Step, data.len() as u64).map_err(IoError::Invalid)?;
    Ok(crate::step_text(&data))
}

// Only called after the Solid Edge codec explicitly reported no primary partition.
// Keep the CFB untouched. In particular, never promote a profile or a delta.
fn embedded_xt(bytes: &[u8]) -> std::result::Result<Vec<u8>, String> {
    find_xt(bytes)?.ok_or_else(|| "nenhum STREAM<n>.X_B ou .P_B; perfil sem sólido salvo".into())
}

fn find_xt(bytes: &[u8]) -> std::result::Result<Option<Vec<u8>>, String> {
    let mut file = cfb::CompoundFile::open_strict(std::io::Cursor::new(bytes)).map_err(|e| format!("CFB inválido: {e}"))?;
    if !matches!(file.root_entry().clsid().as_u128(), 0x23c52e80_4698_11ce_b307_0800363a1e02 | 0xdd8522e0_2375_11d0_ac05_080036fd1802) {
        return Err("documento não identificado como peça ou chapa".into());
    }
    let mut candidate = None;

    for entry in file.walk().filter(|e| e.is_stream()) {
        let path = entry.path();
        let name = entry.name().to_ascii_uppercase();
        if matches!(name.as_str(), "SKETCH.P_B" | "DESIGNREGIONS.P_B") {
            continue;
        }
        let Some(parent) = path.parent() else { continue };
        if !parent.file_name().is_some_and(|s| s.eq_ignore_ascii_case("PARASOLID")) {
            continue;
        }
        let Some(stem) = name.strip_suffix(".X_B").or_else(|| name.strip_suffix(".P_B")) else { continue };
        if !stem.strip_prefix("STREAM").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
            continue;
        }
        if candidate.is_some() {
            return Err("várias partições alternativas; estado final ambíguo".into());
        }
        candidate = Some((path.to_owned(), entry.len()));
    }
    let Some((path, len)) = candidate else { return Ok(None) };
    if len == 0 || len > bytes.len() as u64 {
        return Err("tamanho XT inválido".into());
    }
    let mut data = Vec::new();
    file.open_stream(&path).and_then(|s| s.take(len).read_to_end(&mut data)).map_err(|e| format!("{}: {e}", path.display()))?;
    if data.len() as u64 != len {
        return Err("stream XT truncado".into());
    }
    Ok(Some(data))
}

pub(crate) fn profile(bytes: &[u8]) -> Option<String> {
    // Recheck the document itself. A decode error on a solid must stay an error.
    if find_xt(bytes).ok()?.is_some() {
        return None;
    }
    let mut file = cfb::CompoundFile::open_strict(std::io::Cursor::new(bytes)).ok()?;
    if !file.is_stream("PARASOLID/SKETCH.P_B") || file.walk().any(|e| e.is_stream() && e.name().to_ascii_uppercase().ends_with(".D_B")) {
        return None;
    }
    let mut read = |path: &str| {
        let size = file.entry(path).ok()?.len();
        if size > 16 * 1024 * 1024 || size > bytes.len() as u64 {
            return None;
        }
        let mut data = Vec::new();
        file.open_stream(path).ok()?.take(size).read_to_end(&mut data).ok()?;
        (data.len() as u64 == size).then_some(data)
    };
    sketch::profile_store(&read("PSMroots")?, &read("PSMclustertable")?, &read("PSMsegmenttable")?)?;
    sketch::profile_dxf(&read("PSMcluster0")?, &read("PSMspacemap/0x00000000")?, &read("PSMtypetable")?)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    fn fixture(streams: &[(&str, usize)]) -> Vec<u8> {
        let mut file = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        file.set_storage_clsid("/", "23c52e80-4698-11ce-b307-0800363a1e02".parse().unwrap()).unwrap();
        file.create_storage_all("/Data/ParaSolid").unwrap();
        for (name, size) in streams {
            file.create_stream(format!("/Data/ParaSolid/{name}")).unwrap().write_all(&vec![7; *size]).unwrap();
        }
        file.into_inner().into_inner()
    }

    #[test]
    fn par_walk_reads_mini_and_regular_streams() {
        for (name, size) in [("stream12.x_b", 257), ("STREAM1.P_B", 9000)] {
            let bytes = fixture(&[("SKETCH.P_B", 400), (name, size)]);
            assert_eq!(embedded_xt(&bytes).unwrap(), vec![7; size]);
            assert!(embedded_xt(&bytes[..512]).is_err());
        }
    }

    #[test]
    fn par_auxiliary_streams_and_ambiguous_states_are_not_solids() {
        let bytes = fixture(&[("SKETCH.P_B", 80), ("DESIGNREGIONS.P_B", 90), ("STREAM0.D_B", 110), ("STREAM.X_B", 30)]);
        assert!(find_xt(&bytes).unwrap().is_none());
        assert!(embedded_xt(&fixture(&[("STREAM0.X_B", 50), ("STREAM1.P_B", 70)])).unwrap_err().contains("ambíguo"));
    }
}

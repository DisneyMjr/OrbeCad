//! Desktop Solid Edge import, using the separately packaged cadmpeg executable.
use crate::{IoError, Result, limits};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const COMPOUND_SIGNATURE: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];
const TIMEOUT: Duration = Duration::from_secs(120);

pub(crate) fn to_step(bytes: &[u8], name: &str) -> Result<String> {
    let fail = |message: &str| IoError::Invalid(format!("{name}: {message}"));
    if !bytes.starts_with(&COMPOUND_SIGNATURE) {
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
    let source = directory.path().join("part.par");
    let output = directory.path().join("part.step");
    let diagnostics = directory.path().join("diagnostics.txt");
    fs::write(&source, bytes).map_err(io_error)?;

    let mut command = Command::new(executable);
    command
        .arg("convert")
        .arg(&source)
        .args(["--input-format", "solidedge", "-o"])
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
    if !status.success() {
        let mut message = Vec::new();
        File::open(diagnostics).map_err(io_error)?.take(4096).read_to_end(&mut message).map_err(io_error)?;
        let reason = String::from_utf8_lossy(&message);
        return Err(fail(&format!("o leitor não conseguiu importar a peça .par ({status}). {}", reason.trim())));
    }

    let maximum = limits::max_step_bytes() as u64;
    let converted = File::open(output).map_err(|error| fail(&format!("o leitor .par não gerou STEP: {error}")))?;
    limits::check(limits::Kind::Step, converted.metadata().map_err(io_error)?.len()).map_err(IoError::Invalid)?;
    let mut data = Vec::new();
    converted.take(maximum.saturating_add(1)).read_to_end(&mut data).map_err(io_error)?;
    limits::check(limits::Kind::Step, data.len() as u64).map_err(IoError::Invalid)?;
    Ok(crate::step_text(&data))
}

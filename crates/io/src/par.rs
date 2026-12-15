//! Desktop Solid Edge import, using the separately packaged cadmpeg executable.

#[path = "par_sketch.rs"]
mod sketch;

use crate::{IoError, Result, limits};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const COMPOUND_SIGNATURE: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];
const TIMEOUT: Duration = Duration::from_secs(120);
const MAX_PROFILE_STREAM: u64 = 16 * 1024 * 1024;
const MISSING_PARTITION: &str = "[error/geometry] document has no primary partition stream";

fn error(name: &str, message: impl std::fmt::Display) -> IoError {
    IoError::Invalid(format!("{name}: {message}"))
}

struct Reader<'a> {
    name: &'a str,
    executable: PathBuf,
    directory: tempfile::TempDir,
    source: PathBuf,
}

impl<'a> Reader<'a> {
    fn new(bytes: &[u8], name: &'a str) -> Result<Self> {
        if !bytes.starts_with(&COMPOUND_SIGNATURE) {
            return Err(error(name, "o conteúdo não corresponde a uma peça Solid Edge .par"));
        }
        let executable = match std::env::var_os("ORBE_CADMPEG") {
            Some(path) => {
                if !Path::new(&path).is_absolute() {
                    return Err(error(name, "ORBE_CADMPEG deve indicar o caminho absoluto do executável cadmpeg"));
                }
                path.into()
            }
            None => std::env::current_exe()
                .map_err(|e| error(name, e))?
                .with_file_name(if cfg!(windows) { "cadmpeg.exe" } else { "cadmpeg" }),
        };
        let directory = tempfile::tempdir().map_err(|e| error(name, e))?;
        let source = directory.path().join("part.par");
        fs::write(&source, bytes).map_err(|e| error(name, e))?;
        Ok(Self { name, executable, directory, source })
    }

    fn command(&self) -> Command {
        Command::new(&self.executable)
    }

    fn run(&self, mut command: Command) -> Result<(ExitStatus, String)> {
        let name = self.name;
        let diagnostics = self.directory.path().join("diagnostics.txt");
        command
            .current_dir(self.directory.path())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(File::create(&diagnostics).map_err(|e| error(name, e))?);

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = command.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                error(name, "leitor .par ausente. Instale a versão do OrbeCad com o leitor incluído ou configure ORBE_CADMPEG")
            } else {
                error(name, format!("não foi possível iniciar o leitor .par: {e}"))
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
                        Err(e) => error(name, format!("falha ao aguardar o leitor .par: {e}")),
                        _ => error(name, "o leitor .par excedeu o tempo limite"),
                    });
                }
            }
        };

        let mut message = Vec::new();
        if !status.success() {
            File::open(diagnostics).map_err(|e| error(name, e))?.take(4096).read_to_end(&mut message).map_err(|e| error(name, e))?;
        }
        Ok((status, String::from_utf8_lossy(&message).into_owned()))
    }

    fn profile_stream(&self, stream: &str) -> Result<Vec<u8>> {
        let output = self.directory.path().join("profile-stream");
        let mut command = self.command();
        command.args(["inspect", "extract"]).arg(&self.source).args([stream, "--limits", "service", "--force", "-o"]).arg(&output);
        let (status, details) = self.run(command)?;
        if !status.success() {
            return Err(error(self.name, format!("não foi possível ler o esboço .par: {}", details.trim())));
        }
        read_limited(self.name, &output, MAX_PROFILE_STREAM)
    }
}

fn read_limited(name: &str, path: &Path, maximum: u64) -> Result<Vec<u8>> {
    let file = File::open(path).map_err(|e| error(name, e))?;
    if file.metadata().map_err(|e| error(name, e))?.len() > maximum {
        return Err(error(name, "a saída do leitor .par excedeu o limite de tamanho"));
    }
    let mut bytes = Vec::new();
    file.take(maximum.saturating_add(1)).read_to_end(&mut bytes).map_err(|e| error(name, e))?;
    if bytes.len() as u64 > maximum {
        return Err(error(name, "a saída do leitor .par excedeu o limite de tamanho"));
    }
    Ok(bytes)
}

pub(crate) fn to_step(bytes: &[u8], name: &str) -> Result<String> {
    let reader = Reader::new(bytes, name)?;
    let output = reader.directory.path().join("part.step");
    let mut command = reader.command();
    command
        .arg("convert")
        .arg(&reader.source)
        .args(["--input-format", "solidedge", "-o"])
        .arg(&output)
        .args(["--reject-errors", "--reject-empty", "--reject-lossy=decode", "--reject-lossy-floor", "error"]);
    let (status, reason) = reader.run(command)?;
    if !status.success() {
        return Err(error(name, format!("o leitor não conseguiu importar a peça .par ({status}). {}", reason.trim())));
    }
    Ok(crate::step_text(&read_limited(name, &output, limits::max_step_bytes() as u64)?))
}

pub(crate) fn profile_after_failed_import(name: &str, failure: &str) -> Result<Option<String>> {
    if !failure.lines().any(|line| line.trim() == MISSING_PARTITION) {
        return Ok(None);
    }
    let bytes = limits::read(name, limits::Kind::Step).map_err(|e| error(name, e))?;
    let reader = Reader::new(&bytes, name)?;
    let table = reader.profile_stream("PSMtypetable")?;
    let cluster = reader.profile_stream("PSMcluster0")?;
    let space = reader.profile_stream("PSMspacemap/0x00000000")?;
    sketch::profile_dxf(&cluster, &space, &table)
        .map(Some)
        .ok_or_else(|| error(name, "o arquivo não tem um corpo 3D salvo nem um perfil 2D que esta versão do OrbeCad consiga ler"))
}

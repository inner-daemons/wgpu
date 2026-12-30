use std::{
    ffi::{OsStr, OsString},
    fmt::{self, Display},
    io::Write,
    iter::once,
    ops::{Deref, DerefMut},
    process::{Command, Output, Stdio},
};

use anyhow::{ensure, Context};

#[derive(Debug)]
pub(crate) struct EasyCommand {
    inner: Command,
}

impl EasyCommand {
    pub fn new<C>(cmd: C, config: impl FnOnce(&mut Command) -> &mut Command) -> Self
    where
        C: AsRef<OsStr>,
    {
        let mut inner = Command::new(cmd);
        config(&mut inner);
        Self { inner }
    }

    pub fn simple<C, A, I>(cmd: C, args: I) -> Self
    where
        C: AsRef<OsStr>,
        A: AsRef<OsStr>,
        I: IntoIterator<Item = A>,
    {
        Self::new(cmd, |cmd| cmd.args(args))
    }

    pub fn success(&mut self) -> anyhow::Result<()> {
        self.success_with_stdout().map(|_| ())
    }

    pub fn success_with_stdout(&mut self) -> anyhow::Result<String> {
        let Self { inner } = self;
        log::debug!("running {inner:?}");
        let output = inner
            .output()
            .with_context(|| format!("failed to run {self}"))?;
        ensure!(
            output.status.success(),
            "{self} failed to run; exit code: {:?}\nstdout:\n{}\nstderr:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    pub fn output_with_stdin(&mut self, stdin: &[u8]) -> anyhow::Result<Output> {
        log::debug!("running {:?}", self.inner);
        let mut child = self
            .inner
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("failed to run {self}"))?;
        let mut child_stdin = child.stdin.take().unwrap();
        // Write from another thread, so that neither side can block on a full pipe.
        let (written, output) = std::thread::scope(|scope| {
            let writer = scope.spawn(move || child_stdin.write_all(stdin));
            let output = child.wait_with_output();
            (writer.join().unwrap(), output)
        });
        let output = output.with_context(|| format!("failed to wait for {self}"))?;
        // A process that fails early may not read all of its input.
        if output.status.success() {
            written.with_context(|| format!("failed to write to {self}"))?;
        }
        Ok(output)
    }
}

impl Deref for EasyCommand {
    type Target = Command;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for EasyCommand {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

pub(crate) fn which(binary_name: &str) -> anyhow::Result<OsString> {
    ::which::which(binary_name)
        .with_context(|| format!("unable to find `{binary_name}` binary"))
        .map(|buf| buf.file_name().unwrap().to_owned())
}

impl Display for EasyCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { inner } = self;
        let prog = inner.get_program().to_string_lossy();
        let args = inner.get_args().map(|a| a.to_string_lossy());
        let shell_words = shell_words::join(once(prog).chain(args));
        write!(f, "`{shell_words}`")
    }
}

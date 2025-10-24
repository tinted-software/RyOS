use std::sync::LazyLock;

use brush_builtins::BuiltinSet;
use brush_core::{CreateOptions, Shell, ShellVariable};
use brush_interactive::{
	BasicShell, InteractivePrompt, InteractiveShell, Options, ReadResult,
};

#[derive(PartialEq)]
enum Mode {
	Operational,
	Configuration,
}

static MODE: LazyLock<Mode> = LazyLock::new(|| Mode::Operational);

#[tokio::main]
async fn main() -> Result<(), brush_interactive::ShellError> {
	tracing_subscriber::fmt::init();

	let builtins = brush_builtins::default_builtins(BuiltinSet::BashMode);

	let mut shell = BasicShell::new(Options {
		shell: CreateOptions {
			builtins,
			..Default::default()
		},
		disable_bracketed_paste: false,
		disable_color: false,
		disable_highlighting: false,
	})
	.await
	.unwrap();

	shell.shell_mut().as_mut().set_env_global(
		"PS1",
		ShellVariable::new(format!(
			"{}@{}:{}{} ",
			whoami::username(),
			whoami::fallible::hostname()?,
			std::env::current_dir().unwrap().display(),
			if *MODE == Mode::Operational { "$" } else { "#" }
		)),
	)?;

	shell.run_interactively().await?;

	Ok(())
}

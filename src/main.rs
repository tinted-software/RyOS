use brush_builtins::BuiltinSet;
use brush_core::CreateOptions;
use brush_interactive::{Options, ReedlineShell};

#[tokio::main]
async fn main() -> Result<(), brush_core::Error> {
	tracing_subscriber::fmt::init();

	let builtins = brush_builtins::default_builtins(BuiltinSet::BashMode);

	let shell = ReedlineShell::new(Options {
		shell: CreateOptions {
			builtins,
			..Default::default()
		},
		disable_bracketed_paste: false,
		disable_color: false,
		disable_highlighting: false,
	});

	Ok(())
}

//! `cargo xtask new-op <family> [name]`: a new op family in `<px>-ops`, laid out as every family
//! is (docs: Structure → Ops):
//!
//! ```text
//! packages/<px>/lib/<px>-ops/src/<family>/
//! ├── mod.rs           the public API: `<name>` (host) and, with a GPU, `execute_<name>` (device)
//! ├── host.rs          the CPU reference: the truth the tests compare against
//! ├── device.rs        the launch: geometry, buffers, calls into kernels/      (GPU only)
//! └── kernels/
//!     ├── mod.rs       lists the kernels                                       (GPU only)
//!     └── <name>.rs    one #[cube] function per file                           (GPU only)
//! packages/<px>/lib/<px>-ops/tests/it/<family>.rs   the device against host.rs (or host.rs against
//!                                                    its reference without a GPU)
//! ```
//!
//! and registers the module in `src/lib.rs` and `tests/it/main.rs` (above their `// xtask new-op`
//! marker lines). The generated op copies its input: replace the bodies. An optimized version goes
//! in a new file beside `device.rs`, behind a variant in `mod.rs`, never as a branch inside it.

use std::path::Path;

const MARKER: &str = "// xtask new-op";

pub fn create(root: &Path, family: &str, name: &str) -> Result<(), String> {
    for word in [family, name] {
        let valid = word.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && word.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !valid {
            return Err(format!("`{word}`: a family or op name is snake_case (lowercase letters, digits, _)"));
        }
    }
    let config = crate::config(root)?;
    let px = &config.project.prefix;
    let ops = root.join("packages").join(px).join("lib").join(format!("{px}-ops"));
    let module = ops.join("src").join(family);
    if module.exists() {
        return Err(format!("{} exists already: add the op to it by hand", module.display()));
    }

    let fill = |text: &str| text.replace("__px__", px).replace("__family__", family).replace("__op__", name);
    let test = ops.join("tests").join("it").join(format!("{family}.rs"));
    write(&module.join("host.rs"), &fill(HOST))?;
    if config.project.gpu {
        write(&module.join("mod.rs"), &fill(MOD_GPU))?;
        write(&module.join("device.rs"), &fill(DEVICE))?;
        write(&module.join("kernels").join("mod.rs"), &fill(KERNELS_MOD))?;
        write(&module.join("kernels").join(format!("{name}.rs")), &fill(KERNEL))?;
        write(&test, &fill(TEST_GPU))?;
    } else {
        write(&module.join("mod.rs"), &fill(MOD_HOST))?;
        write(&test, &fill(TEST_HOST))?;
    }
    register(&ops.join("src").join("lib.rs"), &format!("pub mod {family};"))?;
    register(&ops.join("tests").join("it").join("main.rs"), &format!("mod {family};"))?;
    let what = if config.project.gpu { "host.rs, then the kernel" } else { "host.rs" };
    eprintln!(
        "xtask: added {px}_ops::{family} (src/{family}/, tests/it/{family}.rs): write {what}, then `cargo xtask test -- {family}::`"
    );
    Ok(())
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Inserts `line` above the marker line of `path`.
fn register(path: &Path, line: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let at = text
        .find(MARKER)
        .ok_or_else(|| format!("{}: no `{MARKER}` line to register the module above", path.display()))?;
    let updated = format!("{}{line}\n{}", &text[..at], &text[at..]);
    std::fs::write(path, updated).map_err(|e| format!("{}: {e}", path.display()))
}

const MOD_GPU: &str = r#"//! `__family__`: (one line: what it computes, and its reference, e.g. scipy.signal.x).
//!
//! - [`__op__`] (host): the CPU reference, on slices.
//! - [`execute___op__`] (device): the same on device buffers.

mod device;
mod host;
pub mod kernels;

pub use device::execute___op__;
pub use host::__op__;
"#;

const MOD_HOST: &str = r#"//! `__family__`: (one line: what it computes, and its reference, e.g. scipy.stats.x).

mod host;

pub use host::__op__;
"#;

const HOST: &str = r#"//! The CPU reference of `__op__`: plain, readable, the truth the device is tested against.

use num_traits::Float;

/// `__op__(input)`, in `F`'s precision.
pub fn __op__<F: Float>(input: &[F]) -> Vec<F> {
    input.to_vec()
}
"#;

const DEVICE: &str = r#"//! The launch of `__op__`: sizes, geometry, buffers; the kernel is in `kernels/__op__.rs`.

use cubecl::prelude::*;
use cubecl::server::Handle;
use __px___core::compute::LaunchGeometry;

use super::kernels;
use crate::Element;

/// `output = __op__(input)` over `len` values. `input` and `output` may be the same buffer.
pub fn execute___op__<F: Element>(client: &Client, input: &Handle, output: &Handle, len: usize) {
    let geom = LaunchGeometry::elementwise(client, len);
    // SAFETY: both buffers hold `len` values of `F` (the caller's contract)
    unsafe {
        kernels::__op__::__op___kernel::launch::<F>(
            client,
            geom.cube_count,
            geom.cube_dim,
            BufferArg::from_raw_parts(input.clone(), len),
            BufferArg::from_raw_parts(output.clone(), len),
        );
    }
}
"#;

const KERNELS_MOD: &str = r#"//! The `#[cube]` kernels of `__family__`, one per file.

pub mod __op__;
"#;

const KERNEL: &str = r#"use cubecl::prelude::*;
use __px___core::compute::element_position;

/// One unit per value (bound-checked: the grid covers at least `input.len()` units).
#[cube(launch)]
pub fn __op___kernel<F: Float + CubeElement + LaunchArg>(input: &[F], output: &mut [F]) {
    let i = element_position();
    if i < input.len() {
        output[i] = input[i];
    }
}
"#;

const TEST_GPU: &str = r#"//! `__op__` on the device against its host reference, on every compiled-in runtime.

use cubecl::prelude::*;
use __px___core::compute::{ComputeTarget, ComputeTask};
use __px___ops::__family__::{__op__, execute___op__};

use crate::common::{max_err, signal};

struct Check;

impl ComputeTask for Check {
    type Output = ();

    fn run(self, client: Client) {
        let x = signal(10_007);
        let input = client.create_from_slice(f32::as_bytes(&x));
        let output = client.empty(x.len() * size_of::<f32>());
        execute___op__::<f32>(&client, &input, &output, x.len());
        let got = f32::from_bytes(&client.read_one_unchecked(output)).to_vec();
        assert!(max_err(&got, &__op__(&x)) < 1e-5, "{}: __op__", client.name());
    }
}

#[test]
fn matches_the_host_reference_on_every_runtime() {
    __px___core::init();
    for target in ComputeTarget::for_tests() {
        target.run(Check).unwrap();
    }
}
"#;

const TEST_HOST: &str = r#"//! `__op__` against its reference.

use __px___ops::__family__::__op__;

use crate::common::{max_err, signal};

/// The reference: what the operation must compute (a direct computation, or a SciPy /
/// statsmodels result kept as a fixture).
fn reference(x: &[f32]) -> Vec<f32> {
    x.to_vec()
}

#[test]
fn matches_the_reference() {
    let x = signal(10_007);
    assert!(max_err(&__op__(&x), &reference(&x)) < 1e-6);
}
"#;

//! Kernel timings, one module per operation family. Ignored by default (they take a while and
//! need an idle machine): `cargo xtask test -- --ignored --nocapture bench_`.

mod bench_scale;

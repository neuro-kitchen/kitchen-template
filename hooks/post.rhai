// After generation. Without a GPU: the device code and the runtime choice are removed after generation. A
// `[conditional] ignore` pattern cannot name them: it does not match paths under folders whose
// names are placeholders (`packages/{{px}}/…`).
if !variable::get("gpu") {
    let px = variable::get("px");
    let ops = `packages/${px}/lib/${px}-ops/src`;
    file::delete(`${ops}/element.rs`);
    file::delete(`${ops}/scale/device.rs`);
    file::delete(`${ops}/scale/kernels`);
    file::delete(`packages/python/bindings/${px}-py-core/src/runtime.rs`);
}

// The template's hooks are not part of the project
file::delete("hooks");

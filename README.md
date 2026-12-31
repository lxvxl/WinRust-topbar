# WinRust topbar fixes

基于 [HuhDept/WinRust](https://github.com/HuhDept/WinRust) **v0.9.1** 的 topbar 补丁仓库，由 lxvxl 维护。

- 恢复 Explorer shell 缺席时的三指、四指轻点：读取 Windows 已有的自定义键盘映射。
- 修复同一程序多个窗口的任务栏缩略图：保留所有窗口，点击或悬停时可使用原有预览界面。

本仓库保留官方 Cargo workspace、公共依赖和资源，方便直接构建 topbar。其他组件沿用官方版本，不包含维护者的其它本地改动。构建命令只针对 topbar。

## Build / 构建

Windows x64，安装 Visual Studio C++ Build Tools、Windows SDK 和 Rust MSVC 工具链。
仓库通过 `rust-toolchain.toml` 固定 Rust 1.97.0，不改变系统默认工具链。

```powershell
cargo test --locked -p topbar -- --test-threads=1
cargo clippy --locked -p topbar --all-targets -- -D warnings -A clippy::nonminimal_bool -A unknown-lints
cargo build --release --locked -p topbar
```

输出：`target/release/topbar.exe`。无需构建整个 WinRust 安装器或其它插件。
若找不到 `rc.exe`，在 Visual Studio Developer PowerShell 中构建，或将当前 Windows SDK 的 x64 bin 目录加入本次会话的 `PATH`。
Clippy 的两个允许项用于此上游版本已有的 lint 问题。

构建和测试不会自动安装。替换正在使用的 shell 组件会影响桌面会话，安装前应自行备份；本仓库不包含维护者本机使用的安装脚本、任务配置、注册表快照或程序备份。官方后续更新也可能覆盖自定义构建。

## Patches and maintenance

This repository maintains two focused topbar repairs on an unmodified upstream
v0.9.1 workspace. The complete source tree is retained to preserve Cargo path
dependencies, resources and licensing. Only topbar runtime behavior is customized.

See [patch design](docs/TOPBAR-PATCHES.md) and
[source provenance and publication policy](docs/TOPBAR-PROVENANCE.md).
The original project introduction is preserved in [README.upstream.md](README.upstream.md);
other translated upstream READMEs describe the original project.

When updating, import an official release in a separate branch, reapply the two
repairs, run the topbar checks above, and review the public diff before merging.
No upstream automatic release/signing/upload workflows are inherited here.

## License

Upstream WinRust and these modifications are available under **MIT OR Apache-2.0**.
The original [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE) licenses and upstream
attribution are retained. This is an independent maintenance repository, not an
official WinRust release.

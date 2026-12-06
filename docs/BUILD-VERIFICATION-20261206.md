# PHV110 / OP561F 干净重编译验证 — 2026-12-06

## 对应源码

- 实际验证提交：[28e580a0994aaaa25df9494e1a8e3cafce30c518](https://github.com/1827214318/skyward-op561f/commit/28e580a0994aaaa25df9494e1a8e3cafce30c518)。
- Git tree：`bd2db4920c617dc6aabbb14326092e9afa024246`。
- 设备配置：[devices/OP561F.toml](../devices/OP561F.toml)。
- 构建步骤与依赖：[BUILD-PHV110.md](BUILD-PHV110.md)。

从该提交建立独立、干净的 Git checkout，并使用此前不存在的 Android 与主机测试编译输出目录。复用了 Cargo 下载缓存、NDK sysroot 与已校验的运行库；**没有复用旧 target 或编译产物**。依赖解析使用 `--locked --offline`。工作区在验证前后均无修改。

后续提交仅补充 README、构建说明和本验证记录；Rust 源码、设备配置、Cargo 依赖与构建脚本保持与上述已验证提交一致。

## 实际结果

| 检查 | 结果 |
| --- | --- |
| 宿主 | Ubuntu 24.04 / aarch64（Android proot） |
| Rust | 1.100.0，目标 aarch64-linux-android |
| Android 编译器 | 宿主 Clang 18.1.3 / LLD，NDK r29 sysroot，API 30 |
| Android 运行库 | 固定 AOSP 提交的 builtins / libunwind；大小、SHA-256 与 Git blob 全部通过 |
| 完整 Android release 编译 | 成功，4 分 24 秒 |
| Binder 主机测试 | 33 通过，0 失败 |
| 设备配置主机测试 | 39 通过，0 失败，包含 OP561F 配置解析 |
| OTA 主机测试 | 6 通过，0 失败；其余 UI 测试未在本轮执行 |
| 原有 GitHub 语法检查 | 16 个 Python 文件、6 个 shell 脚本通过 |
| 二进制格式 | AArch64 ELF，解释器 /system/bin/linker64 |
| 动态依赖 | libdl.so、libm.so、libc.so；无 glibc 依赖 |
| 二进制大小 | 10,424,176 字节 |
| vendor_boot 打包 | 成功，67,108,864 字节 |
| 原厂 DTB / bootconfig / 头字段 | 保持一致（头部 ramdisk 大小字段除外） |
| 原厂模块及模块清单 | 272 个文件逐项一致 |
| 镜像内 recovery / device.toml | 与本次编译程序、对应源码配置逐字节一致 |
| 未签名 AVB hash footer | 校验通过 |

实际执行的构建入口为 `sh tools/build_android_phone.sh`，并设置 `SKYWARD_OFFLINE=1`、新的 `CARGO_TARGET_DIR`、NDK 与 Android runtime 目录。主机测试命令：

```sh
cargo test --offline --locked -p skyward-binder -p skyward-config --lib -j 2
cargo test --offline --locked -p skyward-ui --lib ota -j 2
```

镜像打包使用 [构建说明](BUILD-PHV110.md) 中的 `tools/vendor_boot.py build` 参数及匹配的 PHV110 原厂备份，未读取或写入设备块分区。编译仍有既有的未使用变量和 dead-code 警告，无编译错误。

## 校验值

```text
skyward binary:
b07835a9502ddac3f2fb3623d03af3d54c237075ee35d33c65722e5e0e68b098

devices/OP561F.toml:
fc6ce27ff91106ce1ed8700f68e3dc719c72ccd3b02064696e8dc9020896f9aa

Cargo.lock:
1567dd923e177bb336774165639d2297323203d93ada70b168c624bc4ba56490

validation vendor_boot image (not flashed or published):
9e9035e3b8bc473da7449a48c94410123b5143d0aacdc83428d7ec99fd357f23

stock vendor_boot input:
c343e51d343012252fac1ffe4f7ee783fd6b13f3dbbca541e7c76cdf50475b9e

Android clean-build log:
c7f4e8b1c161a1b489908a1d05259568aef65b2a88bff81ae89eac325b96efab

host-test log:
ee62f958e393f9f4391f2230521b79c37960aa27634651adf4e9237bd9f0fe7a
```

这些哈希标识本次本机验证产物。不同主机或路径下再次编译不保证逐字节相同。本轮验证结论是：对应源码与仓库内构建脚本可以从新的编译输出目录完整构建并打包。

## 验证边界

本次未刷入、未重启、未运行 Recovery 真机功能测试。此前另一对话完成的刷入回读与本轮新打包镜像属于不同记录。启动、触摸、解密、Wi-Fi、MTP 完整传输及 OTA 安装结果仍须单独真机核验。

以上是本机实际构建结果。仓库现有 GitHub Actions 仅做 Python / shell 语法检查，不应将它的绿色状态当成 GitHub 服务器端完整 Android 编译成功。仓库不上传工具链、缓存、原厂固件、分区备份、私人日志或凭据。

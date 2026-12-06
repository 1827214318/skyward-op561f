# PHV110 / OP561F 从源码再次构建

设备配置是 [devices/OP561F.toml](../devices/OP561F.toml)，必须配合本仓库的 Rust 适配代码使用。这不是独立的内核 DTS 或 TWRP device tree。依赖版本由 [Cargo.lock](../Cargo.lock) 和 [rust-toolchain.toml](../rust-toolchain.toml) 锁定。

## 环境

- Rust **1.100.0**，含 `aarch64-linux-android` 目标；执行 `rustup toolchain install` 安装仓库声明的版本。
- Android NDK **r29**（标准 Linux 包，sysroot 即使在 arm64 主机上也可使用）。
- Python **3.11+**、Git、C/C++ 编译器、LLVM ar、LLD、pkg-config、CMake、Ninja、OpenSSL 开发包；打包还需要 `lz4`。
- Ubuntu 24.04 arm64 本机路径使用 **Clang/LLD 18**。可安装 `clang lld llvm pkg-config cmake ninja-build libssl-dev lz4`。
- 首次构建需联网取 crates.io 依赖与工具链。已缓存完整依赖后才可设置离线构建。

仓库不附带 NDK、Cargo 缓存、原厂固件、分区备份、Wi-Fi 信息或 TEE 持久数据。所需字体与其许可随源码保留。

## Linux / WSL x86_64

```sh
git clone https://github.com/1827214318/skyward-op561f.git
cd skyward-op561f
rustup toolchain install
export SKYWARD_SOURCE="$PWD"
export ANDROID_NDK_HOME=/path/to/android-ndk-r29
sh tools/build_android.sh
```

私有仓库需先配置有读取权限的 GitHub 认证。该脚本使用 NDK 自带的 API 30 编译器，同时运行选定的主机测试；没有刷写步骤。

## Ubuntu arm64 / Android proot（本次实际验证路径）

NDK 的 Linux 编译器可执行文件是 x86_64，不能直接在 arm64 手机上运行。此路径使用宿主 Clang、NDK sysroot，以及经 SHA-256 和 Git blob 校验的 Android builtins/libunwind：

```sh
rustup toolchain install
export SKYWARD_SOURCE="$PWD"
export ANDROID_NDK_HOME=/path/to/android-ndk-r29
export SKYWARD_ANDROID_RUNTIME_DIR="$HOME/.cache/skyward/android-runtime"
python3 tools/fetch_android_runtimes.py \
  --out "$SKYWARD_ANDROID_RUNTIME_DIR"
export SKYWARD_HOST_CLANG=clang
export SKYWARD_HOST_AR=llvm-ar
export CARGO_TARGET_DIR="$PWD/target-phv110"
sh tools/build_android_phone.sh
```

运行库固定到 AOSP 提交 `70a12c4fe88940ab2b0e6d763492dffa2f07e15a` 的 `clang-r547379`，下载脚本内同时固定两个文件的大小、SHA-256、Git blob。脚本拒绝已存在但哈希不匹配的文件。生成的 `runtime-provenance.json` 记录来源，不需要上传库二进制。单独离线核对：

```sh
python3 tools/fetch_android_runtimes.py \
  --out "$SKYWARD_ANDROID_RUNTIME_DIR" --verify-only
SKYWARD_OFFLINE=1 sh tools/build_android_phone.sh
```

输出为 `$CARGO_TARGET_DIR/aarch64-linux-android/release/skyward`。本机编译器/构建路径不同可能导致二进制哈希不同；“可以再次编译”不表示不同主机下逐字节一致。

## 主机测试与干净构建

只运行不访问设备分区的配置、Binder 与 OTA 界面测试：

```sh
cargo test --locked -p skyward-binder -p skyward-config --lib
cargo test --locked -p skyward-ui --lib ota
```

校验时从提交后的源码创建新 checkout，并使用新的 `CARGO_TARGET_DIR`，不复用旧的目标文件。Cargo 下载缓存和已校验的 NDK/sysroot 可复用；这与复用编译输出不同。本轮已完成 Android release 干净重编译、78 项主机测试和 64 MiB 镜像打包，提交号与输出哈希见 [2026-12-06 验证记录](BUILD-VERIFICATION-20261206.md)。

## 打包 PHV110 的 vendor_boot（不刷入）

使用 **PHV110_15.0.0.1800(CN01)** 原厂 `vendor_boot`，本次基线的 SHA-256 是：

```
c343e51d343012252fac1ffe4f7ee783fd6b13f3dbbca541e7c76cdf50475b9e
```

可以从自己的原厂备份取得，或从 [PHV110 官方 OTA 清单](PHV110-OTA.md) 对应的完整包使用可信 payload 提取器提取 `vendor_boot`。仓库旧 `fetch_stock.py` 的固定链接属于 PGZ110，不能原样用于本设备。原厂镜像含专有代码，本仓库不上传它。

```sh
python3 tools/vendor_boot.py build \
  --stock /path/to/stock_vendor_boot_OP561F.img \
  --binary "$CARGO_TARGET_DIR/aarch64-linux-android/release/skyward" \
  --config devices/OP561F.toml \
  --font resources/fonts/MiSansVF.ttf \
  --mono resources/fonts/KirkMono-Regular.ttf \
  --mono-license resources/fonts/KirkMono-OFL.txt \
  --avbtool tools/pgz110-repack-only/avbtool.py \
  --partition-size 67108864 \
  --ack-experimental --ack-stock-init-writes \
  --allow-unified-platform-fragment \
  --out out/vendor_boot_OP561F.img
```

输出必须是新文件。打包保留匹配原厂镜像的内核相关 DTB、bootconfig、模块及布局；生成新的未签名 AVB hash footer。上述 stock-init acknowledgment 表示保留原厂 init 的挂载/检查/持久写入行为，并不提供只读运行保证。`64 MiB` 和 unified platform fragment 参数针对已核验的此基线，不能自动推广到其它固件。新增 OTA 下载入口也不代表所有版本的安装和降级均已验证。

## 已有证据与待测项

2026-12-06 的目录版完成 Android arm64 release 构建，6 项 OTA 测试通过；A 槽 `vendor_boot_a` 写入后完整回读的 SHA-256 与新镜像一致，B 槽哈希未变。该刷入镜像 SHA-256 为 `dc20f32ca16c5a9c73ebd699c60291644d02ab3bfa037fb981a0fbd17d83f05b`。

当前可读取的 Recovery 日志仍对应修复前版本，不能据此宣称新版启动、触摸、解密、Wi-Fi 或 OTA 安装已经通过测试。编译验证与真机功能验证分开记录。

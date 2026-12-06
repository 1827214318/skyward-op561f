# PHV110 官方全量 OTA 目录

机型：OPPO Reno10 Pro（PHV110）。Recovery 分类为 **OPPO Reno10 Pro → ColorOS 15.0.0 → 具体版本**，按版本从新到旧排列。

用户提供的是 FusionUpdater 分享页。已解析 `firmware-share/coloros/<token>?download=true` 及 `/d/` 中转，目录内只存最终官方 `gauss-componentotacostmanual-cn.allawnfs.com` ZIP 直链。

8 个元数据均为该机型 `full` 全量包；全部官方 URL 的 HEAD 返回 HTTP 200、`application/zip` 和有效大小。下表 MD5 来自官方响应头 `x-amz-meta-filemd5`；未下载约 7–8 GB 的固件，因此未进行本地 MD5 计算或安装验证。

核验时间：2026-12-06T16:40:03.102635+08:00

| 版本（CN01） | 字节数 | 官方 ZIP | 分享来源 | 官方响应头 MD5 |
| --- | ---: | --- | --- | --- |
| 15.0.0.2001(CN01) | 7885567877 | [下载](https://gauss-componentotacostmanual-cn.allawnfs.com/remove-812e29b7f7b4ee49eb44e2c4a691219d/component-ota/26/09/20/5033064f2ecf4813af486427bb21fd9a.zip) | [来源](https://fusionupdater.cn/s/clFCHb9kMFQKPlXLWTfD6wp) | `91b372063bf7f05028b57be658dac817` |
| 15.0.0.1800(CN01) | 7781025446 | [下载](https://gauss-componentotacostmanual-cn.allawnfs.com/remove-4f8e839b1830bb00e4578bacb1d83323/component-ota/26/04/16/36ef3a2047bf45d69dddba3f735394b5.zip) | [来源](https://fusionupdater.cn/s/ca05b6pIo87UmwKTnf9NL7D) | `7c2af583e76c4f993ece668dd6eb1b46` |
| 15.0.0.1600(CN01) | 7741024086 | [下载](https://gauss-componentotacostmanual-cn.allawnfs.com/remove-f1372e366f16311b349587f776a8233c/component-ota/26/01/22/58727e6e7a754536966d79ff9097aaaf.zip) | [来源](https://fusionupdater.cn/s/c7CPG6XRm2fo0066xFQyqds) | `93a0a6737191a5588ebd7e093c5f4841` |
| 15.0.0.1351(CN01) | 7687214942 | [下载](https://gauss-componentotacostmanual-cn.allawnfs.com/remove-e5359d986dbf4ef7a4c2eb7d1f6b05d2/component-ota/25/10/30/a4683862a15c484fa57e5246b21a6914.zip) | [来源](https://fusionupdater.cn/s/cvdqG12knB1EJdO6VVBtt4h) | `8cef8014181f7aa5f81a21430270e912` |
| 15.0.0.1201(CN01) | 7679284431 | [下载](https://gauss-componentotacostmanual-cn.allawnfs.com/remove-7f990824a75659b4c1714fbac127785e/component-ota/25/08/18/d5cddf7cceaf4eb49c28ffee7b6b92d7.zip) | [来源](https://fusionupdater.cn/s/cJ61a4p6MR5CmiFD7wNUv20) | `7b059d9a6e0ac3ea553c63f73835deea` |
| 15.0.0.910(CN01) | 7574246195 | [下载](https://gauss-componentotacostmanual-cn.allawnfs.com/remove-cee87fee9b5f2fdf2f99bde9777d3486/component-ota/25/05/20/71b6ccddd704466e8e8cb120365a244a.zip) | [来源](https://fusionupdater.cn/s/c2mERfSfrnnHc0qBSEwjca0) | `a8767b21532a5ea52425de1bbb79e995` |
| 15.0.0.700(CN01) | 7574515755 | [下载](https://gauss-componentotacostmanual-cn.allawnfs.com/remove-fc91a2f8a75bd3bb2c97dd1a2cee4a5b/component-ota/25/04/03/7fa8abd5fad048878b07c8906ef7f243.zip) | [来源](https://fusionupdater.cn/s/cne0u4ssKIagoU3zThpcNek) | `892f4d9a0678888ef23152465fc1e0cf` |
| 15.0.0.601(CN01) | 7561238858 | [下载](https://gauss-componentotacostmanual-cn.allawnfs.com/remove-de695f4b4797b3d666bf0d15ab127660/component-ota/25/02/26/ebbdb442df9c4137be9d5d39ed2d5b3d.zip) | [来源](https://fusionupdater.cn/s/c4d9e6CNPyTfTDMDY1A4VQ1) | `b3196304c11bf1bfe2080da199c4c527` |

源码目录：[ota_catalog.rs](../crates/skyward-ui/src/ota_catalog.rs)。机器可读核验记录：[PHV110-OTA.json](PHV110-OTA.json)。

> 权威源：Recovery 实际读取的清单是 `crates/skyward-ui/src/ota_catalog.rs`。本页与 JSON 是某一时点的核验快照（字节数、MD5、分享来源、核验时间），**不驱动代码**；改动清单时以代码为准，本页随之更新。

本次只增补下载目录，实际安装仍需 Recovery 原有的签名、机型及安装条件检查。

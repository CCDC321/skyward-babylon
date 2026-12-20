# Skyward for Xiaomi MIX Fold 3 (babylon)

> 2026-12-20：配套 MIX Fold 3 系统侧 V61E / CoCo r3 MGLRU / GPU 曲线移植验证记录见 [Sailboat_kernel_5.15 release](https://github.com/CCDC321/Sailboat_kernel_5.15/releases/tag/coco-5.15.227-r3-mglru-20261219) 与 [验证文档](https://github.com/CCDC321/Sailboat_kernel_5.15/blob/main/docs/v61e_babylon_verification_20261220.md)。


[中文](#中文) | [English](#english)

## 中文

这是面向 **小米 MIX Fold 3（代号 babylon，骁龙 8 Gen 2）** 的第三方 Recovery **Skyward** 定制分支，基于 [kirklin/skyward](https://github.com/kirklin/skyward) 及 [zfgysyuef/skyward](https://github.com/zfgysyuef/skyward) 的 babylon 适配整理而来。Skyward 是用 Rust 从零编写的 Recovery，不是传统 TWRP。

### 这个分支改了什么

- **默认显示外屏（小屏）**：首次启动或 `/metadata/skyward/settings.json` 不存在时，自动在 1080×2520 的外屏点亮并进入 Recovery，不再默认展开内屏。需要时仍可在 Recovery 设置页切换，或使用 `screen: "inner"` / `screen: "cover"` 手动指定。
- **进入 Recovery 即连 root ADB**：保持 Skyward 原生设计，启动时优先拉起 `sys.usb.config=adb`，并写入 `ro.secure=0`、`ro.adb.secure=0`、`ro.debuggable=1`。不需要在屏幕上点“允许 USB 调试”，插线即可 `adb shell`，默认就是 root shell。
- **保留 babylon 双屏与硬件适配**：内屏 1916×2160 / 外屏 1080×2520、FTS 双触摸控制器、双背光、vendor_boot/vendor_dlkm/vendor 模块加载、WLAN、震动、解密服务等沿用 zfgysyuef/skyward 的 babylon 配置。
- **构建方式**：保留 GitHub Actions 工作流。在 Actions 里运行 `Build` 并填写 `device=babylon`，会从官方 `OS3.0.304.0.WMVCNXM` 提取并校验 stock recovery，再打包生成可刷入的 `skyward-babylon.img`。产物以 Actions artifact / Release 为准。

### 使用与切屏

```bash
# 进入 root shell 后执行：外屏（cover）切内屏（inner）
adb shell
mount -o remount,rw /metadata
sed -i 's/"screen": "cover"/"screen": "inner"/' /metadata/skyward/settings.json
setprop ctl.restart recovery
```

```bash
# 进入 root shell 后执行：内屏（inner）切回外屏（cover）
adb shell
mount -o remount,rw /metadata
sed -i 's/"screen": "inner"/"screen": "cover"/' /metadata/skyward/settings.json
setprop ctl.restart recovery
```

> 如果之前已经用旧版 Skyward 启动过，`/metadata/skyward/settings.json` 可能保存了旧默认值 `"screen": "inner"`，删除该文件或改成 `"cover"` 后重启 recovery 即可恢复外屏默认。

### 上游同步状态（2026-12-20）

- 当前分支基线仍为 `955a34a`（基于 `zfgysyuef/skyward` 的 babylon 移植，2026-12-19 已在 30c9 上验证外屏默认与双屏切换相关代码）。
- 检查了 `kirklin/skyward` 最新 `main` `99785c2`（v0.6.1）：与共同祖先 `ff1668f` 相比领先 81 个提交，是不含 babylon 的上游主线，且自 v0.5.0 起许可证改为 AGPL-3.0-or-later；直接合并会引入上万文件改动，当前本地构建与真机验证尚未完成，因此本轮**没有强行合并**，先保持可用基线。
- 已按上游 `.github/ISSUE_TEMPLATE/device_support.yml` 准备 MIX Fold 3 机型支持 issue（中英双语）；如上游愿意接收，再基于 v0.6.1 新基线重做 babylon 设备配置、外屏默认与 root ADB 移植并重测。
- `zfgysyuef/skyward` 的 `main` 仍停在 `36aa3d1`（即本分支 babylon 移植的父提交），本分支相对它多 4 个提交（外屏默认/文档/clippy/OTA 镜像），可整理为上游 PR。

### 注意

- 本项目仅供个人学习、备份与玩机交流，刷机有风险，请先确认自己机型和分区，并自行备份。
- 本项目不是小米官方 Recovery，也不是 TWRP；部分功能与上游 Skyward 保持一致。
- 欢迎提交 Issue / Pull Request，一起完善 MIX Fold 3 的显示、触摸、解密与外设适配。

上游说明与完整功能文档见 [README.upstream.md](README.upstream.md)。本 fork 基于 v0.2.0 时代代码，`LICENSE` 为 GPL-3.0；注意 `kirklin/skyward` 自 v0.5.0 起已改为 AGPL-3.0-or-later，若后续向上游 rebase 必须按 AGPL 处理。

## English

This is a custom branch of **Skyward Recovery** for **Xiaomi MIX Fold 3 (codename `babylon`, Snapdragon 8 Gen 2)**, based on [kirklin/skyward](https://github.com/kirklin/skyward) and the babylon port in [zfgysyuef/skyward](https://github.com/zfgysyuef/skyward). Skyward is a from-scratch Rust recovery, not a TWRP fork.

### What this branch changes

- **Boot on the cover screen by default**: on a clean boot, or when `/metadata/skyward/settings.json` does not exist, Skyward opens on the 1080×2520 outer panel instead of the inner foldable panel. You can still switch panels from the Settings page or by setting `screen` to `inner` / `cover` in the JSON file.
- **Root ADB ready immediately**: keeps Skyward's native design — `sys.usb.config=adb` is brought up first, with `ro.secure=0`, `ro.adb.secure=0` and `ro.debuggable=1`. No on-screen “Allow USB debugging” prompt is required; `adb shell` connects as root as soon as the recovery starts.
- **Babylon hardware support kept**: inner 1916×2160 / cover 1080×2520 panels, both FTS touch controllers, backlights, vendor_boot/vendor_dlkm/vendor module loading, WLAN, haptics, decryption services and other babylon entries are carried over from zfgysyuef/skyward.
- **Build**: the GitHub Actions workflow is kept. Run `Build` with `device=babylon` to download and verify the stock `OS3.0.304.0.WMVCNXM` recovery, then pack `skyward-babylon.img` as an Actions artifact / Release asset.

### Switching panels

Use the same JSON edit shown in the Chinese section: change `"screen"` to `"inner"` or `"cover"` in `/metadata/skyward/settings.json`, then `setprop ctl.restart recovery`. If an old Skyward version already wrote `"screen": "inner"`, delete the file or change it to `"cover"` to get the new default.

### Upstream status (2026-12-20)

- This branch is still based on `955a34a` (the babylon port from `zfgysyuef/skyward`, whose cover-screen-default and dual-panel switching code was verified on device 30c9 on 2026-12-19).
- `kirklin/skyward` `main` is now `99785c2` (v0.6.1): 81 commits ahead of the common ancestor `ff1668f`, without babylon support, and relicensed to AGPL-3.0-or-later since v0.5.0. Merging it would pull in tens of thousands of file changes while the current local image build and on-device validation are unfinished, so this round **does not force a rebase** and keeps the working baseline.
- A bilingual MIX Fold 3 device-support issue draft following `.github/ISSUE_TEMPLATE/device_support.yml` has been prepared. If upstream accepts it, the next step is to port babylon config, cover-screen default and root ADB onto v0.6.1 and test again.
- `zfgysyuef/skyward` `main` is still `36aa3d1` (the parent of our babylon port); this branch is 4 commits ahead of it (cover default, docs, clippy, OTA mirror) and can be submitted as a clean PR.

### Notes

- For personal research, backup and modding only. Flashing carries risk; verify your device and partitions and make your own backups first.
- This is not an official Xiaomi recovery and not TWRP; feature behaviour follows upstream Skyward.
- Issues and pull requests are welcome to improve MIX Fold 3 display, touch, decryption and peripheral support.

See [README.upstream.md](README.upstream.md) for the upstream documentation. This fork's `LICENSE` is GPL-3.0 inherited from the v0.2.0-era code; note that `kirklin/skyward` changed to AGPL-3.0-or-later in v0.5.0, so any future rebase onto upstream must follow AGPL.
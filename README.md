# Skyward for Xiaomi MIX Fold 3 (babylon)

> 2026-12-20：配套 MIX Fold 3 系统侧 V61E / CoCo r3 MGLRU / GPU 曲线移植验证记录见 [Sailboat_kernel_5.15 release](https://github.com/CCDC321/Sailboat_kernel_5.15/releases/tag/coco-5.15.227-r3-mglru-20261219) 与 [验证文档](https://github.com/CCDC321/Sailboat_kernel_5.15/blob/main/docs/v61e_babylon_verification_20261220.md)。


[中文](#中文) | [English](#english)

## 中文

这是面向 **小米 MIX Fold 3（代号 babylon，骁龙 8 Gen 2）** 的第三方 Recovery **Skyward** 定制分支，基于 [kirklin/skyward](https://github.com/kirklin/skyward) 及 [zfgysyuef/skyward](https://github.com/zfgysyuef/skyward) 的 babylon 适配整理而来。Skyward 是用 Rust 从零编写的 Recovery，不是传统 TWRP。

### 这个分支改了什么

- **默认显示外屏（小屏）**：首次启动、`/metadata/skyward/settings.json` 不存在，或配置是旧版 Skyward 留下的 `"screen": "inner"`（没有 `screen_version: 2` 标记）时，自动在 1080×2520 的外屏点亮并进入 Recovery，不再默认展开内屏；适配内屏损坏用户刷入后直接看到外屏。需要内屏时可在 Recovery 设置页主动切换，新版会写入 `screen_version: 2` 并持续记住该选择。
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

> 如果之前已经用旧版 Skyward 启动过，`/metadata/skyward/settings.json` 保存的旧默认值 `"screen": "inner"` 没有 `screen_version: 2` 标记，新镜像会把它当作旧默认值并自动迁移为外屏，无需手动删文件。若要通过改 JSON 主动固定内屏，需同时保留/写入 `"screen_version": 2`；否则下次启动仍会回到外屏。

### 上游同步状态（2026-12-20）

- 当前分支基线仍为 `955a34a`（基于 `zfgysyuef/skyward` 的 babylon 移植），并已移植 `kirklin/skyward` 的 `37ef67e` 触摸唤醒修复；外屏默认、旧配置迁移、重启后触摸唤醒已通过代码审查、单元测试与镜像重新构建，真机上的触摸滑动、内外屏切换与折叠开合复测尚未完成，不能视为实机已通过。
- 检查并按临时分支实际演练合并了 `kirklin/skyward` 最新 `main` `99785c2`（v0.6.1）：与共同祖先 `ff1668f` 相比领先 81 个提交，是不含 babylon 的上游主线，且自 v0.5.0 起许可证改为 AGPL-3.0-or-later。`git merge --no-commit --no-ff kirklin/main` 演练结果：**32 个冲突文件、14,641 个文件变化（+359,739 / -1,458 行），且 `crates/skyward-ui/src/app.rs` 在上游被删除而在本分支被修改**；因此无法直接合并，已在演练后回滚并保持可用基线。下一步若追上游，应在 v0.6.1 新树上重新移植 babylon 设备配置、外屏默认与 root ADB，并补真机验证。
- 已按上游 `.github/ISSUE_TEMPLATE/device_support.yml` 准备 MIX Fold 3 机型支持 issue（中英双语）；如上游愿意接收，再基于 v0.6.1 新基线重做 babylon 设备配置、外屏默认与 root ADB 移植并重测。
- `zfgysyuef/skyward` 的 `main` 仍停在 `36aa3d1`（即本分支 babylon 移植的父提交），本分支在其上整理外屏默认、触摸唤醒与文档修正等自有提交，可整理为上游 PR。

### 注意

- 本项目仅供个人学习、备份与玩机交流，刷机有风险，请先确认自己机型和分区，并自行备份。
- 本项目不是小米官方 Recovery，也不是 TWRP；部分功能与上游 Skyward 保持一致。
- 欢迎提交 Issue / Pull Request，一起完善 MIX Fold 3 的显示、触摸、解密与外设适配。

上游说明与完整功能文档见 [README.upstream.md](README.upstream.md)。本 fork 基于 v0.2.0 时代代码，`LICENSE` 为 GPL-3.0；注意 `kirklin/skyward` 自 v0.5.0 起已改为 AGPL-3.0-or-later，若后续向上游 rebase 必须按 AGPL 处理。

## English

This is a custom branch of **Skyward Recovery** for **Xiaomi MIX Fold 3 (codename `babylon`, Snapdragon 8 Gen 2)**, based on [kirklin/skyward](https://github.com/kirklin/skyward) and the babylon port in [zfgysyuef/skyward](https://github.com/zfgysyuef/skyward). Skyward is a from-scratch Rust recovery, not a TWRP fork.

### What this branch changes

- **Boot on the cover screen by default**: on a clean boot, when `/metadata/skyward/settings.json` does not exist, or when the file is from an older build with the legacy `"screen": "inner"` default and no `screen_version: 2` marker, Skyward opens on the 1080×2520 outer panel instead of the inner foldable panel. This lets users with a broken inner screen see and operate the recovery immediately after flashing. You can still switch to the inner panel from the Settings page; the new build writes `screen_version: 2` and remembers that explicit choice.
- **Root ADB ready immediately**: keeps Skyward's native design — `sys.usb.config=adb` is brought up first, with `ro.secure=0`, `ro.adb.secure=0` and `ro.debuggable=1`. No on-screen “Allow USB debugging” prompt is required; `adb shell` connects as root as soon as the recovery starts.
- **Babylon hardware support kept**: inner 1916×2160 / cover 1080×2520 panels, both FTS touch controllers, backlights, vendor_boot/vendor_dlkm/vendor module loading, WLAN, haptics, decryption services and other babylon entries are carried over from zfgysyuef/skyward.
- **Build**: the GitHub Actions workflow is kept. Run `Build` with `device=babylon` to download and verify the stock `OS3.0.304.0.WMVCNXM` recovery, then pack `skyward-babylon.img` as an Actions artifact / Release asset.

### Switching panels

Use the same JSON edit shown in the Chinese section: change `"screen"` to `"inner"` or `"cover"` in `/metadata/skyward/settings.json`, then `setprop ctl.restart recovery`. A legacy file without `screen_version: 2` that says `"inner"` is treated as the old default and migrated to the cover panel automatically. To pin the inner panel by editing JSON, keep or add `"screen_version": 2` alongside `"screen": "inner"`.

### Upstream status (2026-12-20)

- This branch is based on `955a34a` (the babylon port from `zfgysyuef/skyward`) and now also carries the `37ef67e` touchscreen wake fix from `kirklin/skyward`. Cover-screen default, legacy-setting migration and the restart wake path have passed code review, unit tests and a rebuilt image; touch gestures, inner/cover switching and fold/unfold retest on hardware are still pending and must not be reported as device-verified.
- `kirklin/skyward` `main` is now `99785c2` (v0.6.1): 81 commits ahead of the common ancestor `ff1668f`, without babylon support, and relicensed to AGPL-3.0-or-later since v0.5.0. A real merge rehearsal on a temporary branch (`git merge --no-commit --no-ff kirklin/main`) produced **32 conflicted files and 14,641 changed files (+359,739 / -1,458 lines)**, with `crates/skyward-ui/src/app.rs` deleted upstream but modified here. The rehearsal was aborted and the working baseline kept; following upstream requires re-porting babylon device config, cover-screen default and root ADB onto v0.6.1 with fresh on-device validation.
- A bilingual MIX Fold 3 device-support issue draft following `.github/ISSUE_TEMPLATE/device_support.yml` has been prepared. If upstream accepts it, the next step is to port babylon config, cover-screen default and root ADB onto v0.6.1 and test again.
- `zfgysyuef/skyward` `main` is still `36aa3d1` (the parent of our babylon port); this branch carries our cover-default, touchscreen-wake and documentation commits on top of it and can be submitted as a clean PR.

### Notes

- For personal research, backup and modding only. Flashing carries risk; verify your device and partitions and make your own backups first.
- This is not an official Xiaomi recovery and not TWRP; feature behaviour follows upstream Skyward.
- Issues and pull requests are welcome to improve MIX Fold 3 display, touch, decryption and peripheral support.

See [README.upstream.md](README.upstream.md) for the upstream documentation. This fork's `LICENSE` is GPL-3.0 inherited from the v0.2.0-era code; note that `kirklin/skyward` changed to AGPL-3.0-or-later in v0.5.0, so any future rebase onto upstream must follow AGPL.
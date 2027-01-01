# 简体中文（zh_cn）汉化说明与署名

本分支把 Starling v0.9.4 的界面文本汉化为简体中文，只改语言相关文件（另含构建工作流与文档），不改动任何逻辑代码。

## 改动文件

- 9 个语言文件（UTF-8、合法 JSON，键集合与占位符均与各自 `en_us.json` 一致，共 2089 条）：
  - `crates/sunrise-client/assets/sunrise/lang/zh_cn.json`（578 条）
  - `crates/starling-platform/assets/lang/zh_cn.json`（334 条）
  - `crates/sunrise-discord/assets/lang/zh_cn.json`（2 条）
  - `crates/sunrise-mod-host/assets/lang/zh_cn.json`（1 条，新建）
  - `crates/sunrise-reconnect/assets/lang/zh_cn.json`（2 条）
  - `extras/mods/controllers/assets/sunrise_controllers/lang/zh_cn.json`（279 条）
  - `extras/mods/inventory/assets/sunrise_inventory/lang/zh_cn.json`（10 条）
  - `extras/mods/jei/assets/jei/lang/zh_cn.json`（641 条，新建）
  - `packaging/lowbudget/pack/assets/minecraft/lang/zh_cn.json`（242 条，新建）
- Android 字符串资源（新建，共 21 条）：`packaging/android/res/values-zh-rCN/diagnostics.xml`、`packaging/android/res/values-zh-rCN/folders.xml`
- 构建工作流：`.github/workflows/android-zh-cn.yml`（`ubuntu-latest` 编 arm64-v8a Preview APK 并上传 artifact）
- 本说明与 `licenses/` 下新增的许可证文本；`README.md` 增加了构建与汉化说明

未改动：任何 Rust / Java / Python 逻辑代码、上游语言文件（`en_us.json` 等）、`pack.mcmeta`。不包含任何 Mojang 游戏文件或官方译文。

## 译文来源与署名

1. **旧汉化工程**：[wenrongxx/starling-zh-cn](https://github.com/wenrongxx/starling-zh-cn) 标签 `v0.9.0-zh-cn.21`（作者 wenrongxx 及贡献者）。
   - 沿用其 `key → 中文` 与 `英文原文 → 中文` 对照表或小幅修订的译文共 **1335 条**（key 相同 442 条、英文原文相同 893 条），其中 28 条按 v0.9.4 的新英文、统一术语或空格做了修订。
   - 该工程的汉化改动以 **AGPL-3.0-or-later** 发布；本分支沿用其译文的部分同样按 AGPL-3.0-or-later 提供，全文见 `licenses/AGPL-3.0-or-later.txt`。
2. **Just Enough Items 官方中文**：[mezz/JustEnoughItems](https://github.com/mezz/JustEnoughItems) 分支 `26.4` 的 `Common/src/main/resources/assets/jei/lang/zh_cn.json`（MIT License，Copyright (c) 2014-2015 mezz，全文见 `licenses/MIT-JustEnoughItems.txt`）。`extras/mods/jei` 的 641 条译文取自该文件，键集合与 v0.9.4 的 `en_us.json` 完全一致。
3. **本次新译**：其余 **75 条**（含旧译占位符修复 3 条、按 v0.9.4 新英文修订 1 条、全新条目 71 条），以及 **38 条** 上游自带中文的复核沿用（其中 4 条修正）。新增 Android 字符串 21 条也为本次新译。这些译文按 AGPL-3.0-or-later 提供。
4. **未译条目（10 条）**：`crates/sunrise-official/assets/lang/en_us.json` 的全部 10 条。该 crate 的 `src/lib.rs` 写死只嵌入 `en_us`（`static LANG: &lang::Files = &[("en_us", include_str!("../assets/lang/en_us.json"))]`），只添加 `zh_cn.json` 不会生效；按「只改语言文件、不改代码」约束保持英文。此外，`StarlingActivity.java` / `LauncherActivity.java` 等 Java 文件中约 34 处硬编码英文对话框不在 Android 字符串资源里，同样未改；Minecraft 原版 key（`book.*`、`chat_screen.*` 等）由玩家自己的游戏文件提供译文，不在本汉化内。字典中与英文相同的 39 条为专有名词、缩写或单位（如 `Vulkan`、`HDR`、`Shift`、`%s mB`），属故意保留。

## 许可与上游声明

本仓库原有的许可证文件保持原样，未被本汉化修改：

- 上游 Starling / Sunrise 的当前许可见 `LICENSE`：**PolyForm Shield License 1.0.0 + Sunrise Additional Terms 1.0**（说明见 `LICENSING.md`）；其中源自 Horizon 的部分仍按 `licenses/MIT-Horizon.txt` 的 MIT 许可提供，第三方组件见 `THIRD_PARTY_NOTICES.md`。
- 旧汉化所基于的 Starling v0.9.0 上游代码为 MIT（旧仓库附带 `LICENSE-MIT.txt`）；v0.9.4 上游已改用上述许可，本分支未改动这些许可文件，仅新增/修改语言文件与说明。
- 本分支新增或修订的译文层按 **AGPL-3.0-or-later** 提供；上游原文、代码与第三方内容仍遵循各自原有许可。键名、占位符（`%s`、`%1$s`、`{arg}`、`${...}`）及品牌名、技术名词不因翻译而改变。
- 非官方汉化，与 Mojang、Microsoft、Starling 及 Sunrise 项目没有隶属关系。

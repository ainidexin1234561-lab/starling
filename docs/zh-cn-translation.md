# 简体中文（zh_cn）汉化说明与署名

本分支把 Starling v0.9.4 的界面文本汉化为简体中文。除语言 JSON 与 Android 字符串资源外，还包括 v0.9.4 启动器外壳和部分游戏内界面里**直接写死在代码里的英文**（经文字渲染入口映射为中文），并内嵌了中文回退字体。没有改动游戏玩法逻辑；不包含任何 Mojang 游戏文件或官方译文。

## 改动文件

- **9 个语言 JSON**（UTF-8、合法 JSON，键集合与占位符均与各自 `en_us.json` 一致，共 2089 条）：
  - `crates/sunrise-client/assets/sunrise/lang/zh_cn.json`（578 条）
  - `crates/starling-platform/assets/lang/zh_cn.json`（334 条）
  - `crates/sunrise-discord/assets/lang/zh_cn.json`（2 条）
  - `crates/sunrise-mod-host/assets/lang/zh_cn.json`（1 条，新建）
  - `crates/sunrise-reconnect/assets/lang/zh_cn.json`（2 条）
  - `extras/mods/controllers/assets/sunrise_controllers/lang/zh_cn.json`（279 条）
  - `extras/mods/inventory/assets/sunrise_inventory/lang/zh_cn.json`（10 条）
  - `extras/mods/jei/assets/jei/lang/zh_cn.json`（641 条，新建）
  - `packaging/lowbudget/pack/assets/minecraft/lang/zh_cn.json`（242 条，新建）
- **Android 字符串资源**（新建，21 条）：`packaging/android/res/values-zh-rCN/diagnostics.xml`、`folders.xml`
- **启动器外壳硬编码英文的中文映射**：
  - 新增 `crates/sunrise-client/src/i18n_zh.rs`：约 2000 条英→中精确映射 + 动态模板规则（`{arg}` 占位符按顺序原样保留）。
  - 新增 `crates/sunrise-client/src/i18n_zh_font.rs`：Noto Sans SC 子集字体（SIL OFL 1.1，见 `licenses/OFL-NotoSansSC.txt`），base64 内嵌。
  - `crates/sunrise-client/src/android_control_theme.rs`：在 `fit_text` / `measure` / `text_line` 三个文字入口调用映射，并加入中文回退字形（Geist 缺字时用 Noto Sans SC）；输入框内容（用户数据）不翻译。
  - `crates/sunrise-client/src/ui_theme.rs`：在 `layout` 文字入口调用映射。
  - `crates/sunrise-client/src/client_lib.rs`：声明 `i18n_zh`、`i18n_zh_font` 模块。
  - `crates/sunrise-client/src/ha_launcher/launcher_pages.rs`：`wrap_text_lines` 增加中文按字符换行（原实现按空格分词，中文长句会溢出）。
  - `crates/sunrise-client/src/ha_launcher/mod.rs`、`crates/sunrise-client/src/android.rs`：重启/启动提示文案中文化。
- **游戏内其它可见硬编码文案**（散落于界面/通知，直接改为中文）：`crates/sunrise-client/src/import.rs`（导入成功/失败提示）、`accounts.rs` / `preparer.rs`（前台服务通知）、`touch.rs`（触控按钮标签与 F3 调试标签）。
- **Java 弹窗/通知/自绘文字中文化**：`packaging/android/java/io/github/juanluci/starling/` 下 `StarlingActivity.java`、`LauncherActivity.java`、`NativeMods.java`、`SunriseImport.java`、`WorkService.java`、`GameFolder.java`、`DiagnosticsActivity.java`、`UpdateProvider.java`。
- **资源包语言声明**：`packaging/lowbudget/pack/pack.mcmeta` 增加 `zh_cn` / `en_us` 的 `language` 段。
- **构建与文档**：`.github/workflows/android-zh-cn.yml`、`README.md`、本说明、`licenses/` 下新增的许可证文本。

未改动：游戏逻辑、玩法与数据；`en_us.json` 等其它语言文件；`sunrise-theme` 原始字体文件；不含任何 Mojang 游戏文件或官方译文。

## 译文来源与署名

1. **旧汉化工程**：[wenrongxx/starling-zh-cn](https://github.com/wenrongxx/starling-zh-cn) 标签 `v0.9.0-zh-cn.21`（作者 wenrongxx 及贡献者）。
   - 语言 JSON 中沿用其 `key → 中文` 与 `英文原文 → 中文` 对照表或小幅修订的译文共 **1335 条**（key 相同 442 条、英文原文相同 893 条），其中 28 条按 v0.9.4 新英文、统一术语或空格做了修订。
   - 该工程的汉化改动以 **AGPL-3.0-or-later** 发布；本分支沿用其译文的部分同样按 AGPL-3.0-or-later 提供，全文见 `licenses/AGPL-3.0-or-later.txt`。
2. **Just Enough Items 官方中文**：[mezz/JustEnoughItems](https://github.com/mezz/JustEnoughItems) 分支 `26.4` 的 `Common/src/main/resources/assets/jei/lang/zh_cn.json`（MIT License，Copyright (c) 2014-2015 mezz，全文见 `licenses/MIT-JustEnoughItems.txt`）。`extras/mods/jei` 的 641 条译文取自该文件。
3. **本次新译**：语言 JSON 其余 75 条（含旧译占位符修复 3 条、按 v0.9.4 新英文修订 1 条、全新 71 条）、38 条上游自带中文复核（4 条修正）、Android 资源 21 条；以及启动器/启动器触控编辑器/游戏内界面硬编码英文的中文映射约 2000 条。这些译文按 AGPL-3.0-or-later 提供。
4. **字体**：Noto Sans SC（Google / Adobe，SIL Open Font License 1.1，见 `licenses/OFL-NotoSansSC.txt`）子集，仅打包本汉化用到的字符，作为 Geist 缺字时的中文回退。
5. **未译/保留英文**：
   - `crates/sunrise-official/assets/lang/en_us.json` 的 10 条：该 crate 的 `src/lib.rs` 写死只嵌入 `en_us`，按约束不改它，保持英文。
   - Minecraft 原版 key（`selectWorld.*`、`container.*`、`menu.*` 等）：由玩家自己准备的 Minecraft 文件里的官方简体中文提供，本汉化不翻译、不内置。
   - 网络数据（Modrinth/CurseForge 项目名与简介、`notices.json` 若没有中文则回落英文）、命令用法、路径/URL、键位名（Shift/Ctrl/Tab/Esc 等）、单位/纯格式串（`MiB/s`、`16:9` 等）保持原样。
   - 与英文相同的词条是专有名词、缩写或单位（如 `Vulkan`、`HDR`、`%s mB`、`A-Z`），属故意保留。

## 许可与上游声明

本仓库原有的许可证文件保持原样，未被本汉化修改：

- 上游 Starling / Sunrise 的当前许可见 `LICENSE`：**PolyForm Shield License 1.0.0 + Sunrise Additional Terms 1.0**（说明见 `LICENSING.md`）；其中源自 Horizon 的部分仍按 `licenses/MIT-Horizon.txt` 的 MIT 许可提供，第三方组件见 `THIRD_PARTY_NOTICES.md`。
- 旧汉化所基于的 Starling v0.9.0 上游代码为 MIT；v0.9.4 上游已改用上述许可，本分支未改动这些许可文件。
- 本分支新增或修订的译文层、硬编码文案映射与字体子集按 **AGPL-3.0-or-later** 提供（字体本身为 SIL OFL 1.1，JEI 译文为 MIT）；上游原文、代码与第三方内容仍遵循各自原有许可。
- 非官方汉化，与 Mojang、Microsoft、Starling 及 Sunrise 项目没有隶属关系。

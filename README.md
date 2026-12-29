# `nsh-oreui`

[![License: MIT](https://img.shields.io/badge/License-MIT-3c8527.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.97%2B%20(Edition%202024)-orange.svg)](rust-toolchain.toml)
[![Native Shell](https://img.shields.io/badge/Native%20Shell-nsh%200.11-48494a.svg)](https://github.com/longbridge/nsh)

面向 [Native Shell (`longbridge/nsh` 0.11)](https://github.com/longbridge/nsh) 的第三方跨平台 **Minecraft Bedrock Ore UI** 设计系统与组件库。

> [!NOTE]
> **非官方社区项目声明**：本项目为独立开源 UI 组件库，灵感源自 Minecraft Bedrock Edition 的 Ore UI 设计语言，不包含任何游戏私有素材或版权字体。  
> *NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.*

---

## 核心特性

- **单一事实来源（Rust SSOT）**：覆盖 **48 个组件模块 / 60 个注册元素 + `OreFocus` 原生焦点模块**，组件 Props Schema、交互状态机与 TypeScript 类型声明（[`types/index.d.ts`](types/index.d.ts)）均由 Rust `#[component]` 自动生成，Rust 与 TSX 双端零逻辑分叉。
- **全端跨平台一致体验**：一套组件同时支持 Desktop（Windows Direct2D + DirectWrite / macOS / Linux / GPUI）、Mobile（iOS / Android，触控热区保底 `>= 44pt`）、Web（HTML）以及 Terminal（Unicode 线框、ANSI 色彩降级与字符单元格无损降级）。
- **Bedrock 1.27 高保真视觉与交互**：四向半透明叠加高光、3D 斜面按压下沉、共享 `2px` 黑框接缝、`0px` 贴边 `2px` 纯白焦点环、`4px` 间距网格与阶梯字号体系。
- **三层可定制设计令牌（Design Tokens）**：`primitive`（原始色阶与单位）→ `semantic`（深色/浅色、高对比度、RTL、减动效与字体栈）→ `component`（组件语义令牌），内置 `ThemeProvider` 与全库 `ui_scale`（GUI Scale）等比缩放。
- **版权安全默认配置**：默认使用系统安全字体栈，不内置任何专有字体或贴图，可按需通过 `ThemeProvider` 或 `OreTheme::resolve` 注入开源像素字体（如 `Fusion Pixel`、`GNU Unifont`）。

---

## 组件全景（48 模块 / 60 注册元素）

| 分类 | 模块数 | 包含元素 |
| :--- | :---: | :--- |
| **布局与表面** | 11 | `Container`、`Card`、`DetailedCard`、`ListItem`、`Avatar`、`DescriptionList` + `StatItem`、`EmptyState`、`Divider`、`Tag`、`ScrollArea`、`Carousel` + `CarouselSlide` |
| **动作与交互** | 4 | `Button`、`IconButton`、`ToggleGroup` + `ToggleItem`、`SegmentedControl` + `SegmentedControlItem` |
| **表单与输入** | 12 | `TextField`、`TextFieldWithButton`、`TextArea`、`FilterBar`、`CodeInput`、`Checkbox`、`Switch`、`RadioGroup` + `Radio`、`Slider`、`RangeSlider`、`Stepper`、`Rating` |
| **浮层与导航** | 12 | `Select`、`Dialog`、`Drawer`、`Menu` + `MenuItem`、`Bubble`、`Tooltip`、`Navigation`、`ScreenHeader`、`SideMenu` + `SideMenuItem`、`Tabs` + `Tab`、`Accordion`、`InputLegend` + `Keycap` |
| **数据、反馈与主题** | 9 | `Table` + `TableHeader` + `TableRow` + `TableCell`、`Badge`、`CalloutBanner`、`ProgressBar`、`ProgressRing`、`Spinner`、`Skeleton`、`Toast`、`ThemeProvider` |
| **原生模块** | — | `OreFocus`（统一焦点可见性与焦点环状态管理） |

---

## 项目结构

```text
OreUI-NSH/
├── src/
│   ├── theme/           # 三层设计令牌：primitive -> semantic -> component
│   ├── foundation/      # 3D 斜面、焦点环、动效曲线、尺寸与 Terminal 降级原语
│   ├── components/      # 48 个跨端 OreUI 组件实现
│   └── lib.rs           # UI Set 注册表（registry）与 TS 声明导出
├── types/index.d.ts     # 由 Rust SSOT 自动生成的 TypeScript 声明文件
├── gallery/             # 跨端 TSX 交互式组件展厅与静态 Web 预览（preview.html）
├── gallery-gpu/         # Windows 原生 GPU 桌面展厅（Win32 + Direct2D + DirectWrite）
├── examples/            # Terminal (Cells) 终端直出预览示例（gallery_terminal.rs）
├── tests/               # 组件、令牌、无硬编码颜色字面量与 Gallery 集成测试
├── open-gallery.bat     # Windows 一键启动展厅脚本
├── LICENSE              # MIT 开源协议
└── THIRD_PARTY_NOTICES.md # 第三方开源协议与商标声明
```

---

## 快速预览 Gallery

### 环境要求

- **Rust**：`1.97.0`（Rust Edition 2024，详见 [`rust-toolchain.toml`](rust-toolchain.toml)）
- **Windows GPU 展厅**：Windows 10/11 + MSVC 工具链（Direct2D / DirectWrite）

### 方式一：Windows 一键启动

双击或运行根目录 [`open-gallery.bat`](open-gallery.bat)：
- **`[1]` GPU Native Window**（默认）：编译并启动 Windows 原生 GPU 桌面窗口（`gallery-gpu`）；
- **`[2]` Web Preview**：使用默认浏览器打开 [`gallery/preview.html`](gallery/preview.html) 静态预览；
- **`[3]` Terminal Preview**：运行终端字符单元格（Cells）无损降级预览。

### 方式二：命令行直接运行

```powershell
# 1. Windows 原生 GPU 桌面展厅
cd gallery-gpu
cargo run

# 2. Terminal (Cells) 终端直出预览（支持亮色 / 高对比度 / ANSI16 / 减动效参数）
cargo run --example gallery_terminal
cargo run --example gallery_terminal -- --light --high-contrast
cargo run --example gallery_terminal -- --ansi16 --reduced-motion

# 3. NSH CLI 跨端开发预览（需安装 nsh CLI）
cd gallery
nsh dev
```

---

## 接入方式

### 1. Rust 宿主注册 UI Set

在你的 `Cargo.toml` 中引入 `nsh-oreui`，并在 `EngineConfig` 中注册 `nsh_oreui::registry()`：

```rust
use nsh_engine::EngineConfig;

let config = EngineConfig {
    ui_sets: vec![nsh_base::registry(), nsh_oreui::registry()],
    ..EngineConfig::new(bundle)
};
```

如需在 Rust 侧预设 **GUI Scale (`ui_scale`)**、高对比度或注入开源像素字体（如 `Fusion Pixel` / `GNU Unifont`）：

```rust
use nsh_oreui::{HostSignals, OreTheme, provide_theme};

let theme = OreTheme::resolve(
    HostSignals {
        ui_scale: 1.25,
        ..HostSignals::default()
    },
    Some("'Fusion Pixel', 'GNU Unifont', sans-serif"),
    None,
);
provide_theme(theme);
```

### 2. TSX 业务代码使用

所有组件均支持通过 `CommonProps` 透传 `class` / `style` / `id` / `ref`，复合组件支持标准父子 Context 受控与非受控用法，并可通过 `ThemeProvider` 在子树级别响应式切换主题与缩放比例：

```tsx
import { View, signal } from "nsh";
import {
  Button,
  MenuItem,
  SegmentedControl,
  SegmentedControlItem,
  Select,
  Slider,
  Tab,
  Tabs,
  TextField,
  ThemeProvider,
} from "nsh-oreui";

export function SettingsDemo() {
  const tab = signal("worlds");
  const scope = signal("friends");
  const mode = signal("survival");
  const renderDist = signal(16);
  const worldName = signal("新世界");

  return (
    <ThemeProvider colorScheme="dark" uiScale={1.0}>
      <View class="flex-col gap-4 p-4">
        <Tabs value={tab()} onChange={({ value }) => tab.set(value)}>
          <Tab value="worlds" count={3}>世界</Tab>
          <Tab value="realms">Realms</Tab>
          <Tab value="servers">服务器</Tab>
        </Tabs>

        <SegmentedControl
          title="玩家访问"
          value={scope()}
          maxWidth={680}
          onChange={({ value }) => scope.set(value)}
        >
          <SegmentedControlItem value="invited">受邀玩家</SegmentedControlItem>
          <SegmentedControlItem value="friends">好友</SegmentedControlItem>
          <SegmentedControlItem value="fof">好友的好友</SegmentedControlItem>
        </SegmentedControl>

        <TextField
          label="世界名称"
          isRequired={true}
          clearable={true}
          value={worldName()}
          isInvalid={worldName().trim().length === 0}
          errorMessage="世界名称不能为空"
          onChange={({ value }) => worldName.set(value)}
        />

        <Select value={mode()} onChange={({ value }) => mode.set(value)}>
          <MenuItem value="survival">生存</MenuItem>
          <MenuItem value="creative">创造</MenuItem>
          <MenuItem value="adventure">冒险</MenuItem>
        </Select>

        <Slider
          min={4}
          max={32}
          step={4}
          segmented={true}
          label="渲染距离 (区块)"
          showValue={true}
          value={renderDist()}
          onChange={({ value }) => renderDist.set(value)}
        />

        <Button variant="hero">开始游戏</Button>
      </View>
    </ThemeProvider>
  );
}
```

### 3. 导出声明与主题令牌 JSON

- `nsh_oreui::typescript_declarations()`：直接从 Rust 注册表生成最新的 TypeScript 声明文本。
- `nsh_oreui::default_theme_json()` / `nsh_oreui::high_contrast_theme_json()`：导出默认暗色与高对比度语义令牌 JSON，便于外部设计工具集成。

---

## 开发与验证

```powershell
# 运行全部单元测试与集成测试（含令牌校验、无硬编码颜色检查、组件及 TSX Gallery 测试）
cargo test

# 单独运行 TSX Gallery 集成测试
cargo test --test gallery

# 静态代码检查与格式校验
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

---

## 致谢（Acknowledgements）

感谢以下优秀的开源项目与社区为 `nsh-oreui` 提供的基座、参考与灵感：

- **[Native Shell (`longbridge/nsh`)](https://github.com/longbridge/nsh)**（Apache-2.0）：提供强大的 Rust 跨平台原生 UI 引擎、声明式组件宏系统与多端渲染能力，是本组件库得以实现 Rust SSOT 全端统一的核心基座。
- **[`katorlys/OreUI`](https://github.com/katorlys/OreUI)**（MPL-2.0）：为本项目的 Layer 1 原始设计令牌色板（`tokens.css`）以及部分核心控件的视觉结构提供了极为清晰且高质量的社区参考。
- **Mojang Studios / Minecraft Bedrock Edition**：本项目致敬并参考了 Minecraft 基岩版 Ore UI 独具特色的像素斜角、高对比度可读性与多输入端（键鼠 / 触控 / 手柄）交互美学。
- **开源像素字体社区**：感谢 **[Fusion Pixel Font](https://github.com/TakWolf/fusion-pixel-font)**（TakWolf，SIL OFL-1.1）与 **[GNU Unifont](https://unifoundry.com/unifont/)**（Unifoundry）为中文及多语言像素界面提供优质的开源字体选择。
- **Rust 开源生态**：感谢 Rust 语言团队以及 `serde_json`、`log`、Taffy、QuickJS、Direct2D / GPUI 等底层生态项目的维护者与贡献者。

---

## 开源协议与声明（License & Disclaimer）

- 本项目源代码基于 **[MIT License](LICENSE)** 开源发布。
- 上游依赖、设计令牌参考项目及外部推荐字体的许可信息与归属声明详见 **[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)**。
- **商标与非官方声明**：本项目不是 Minecraft 官方产品，未获得 Mojang Studios 或 Microsoft 的批准，也与二者没有任何关联。*Minecraft* 及相关名称均为 Mojang Synergies AB 与 Microsoft Corporation 的注册商标。

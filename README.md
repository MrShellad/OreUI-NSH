# `nsh-oreui`

面向 [Native Shell (`longbridge/nsh` 0.10)](https://github.com/longbridge/nsh) 的第三方跨平台 **Minecraft Bedrock Ore UI** 设计系统与组件库。

- **单一事实来源（Rust SSOT）**：覆盖 **41 类组件 / 46 个导出元素**，组件 Props Schema、状态机与 TypeScript 声明（[`types/index.d.ts`](types/index.d.ts)）均由 Rust `#[component]` 自动生成，零逻辑分叉。
- **全端覆盖**：Desktop（Windows Direct2D / macOS / Linux / GPUI）、Mobile（iOS / Android，触控热区保底 `>= 44pt`）、Web（HTML）与 Terminal（Unicode 线框与字符单元格无损降级）。
- **MC 基岩版 1.27 高保真细节**：四向半透明叠加高光（Hover 翻倍通透）、`4pt` 3D 按压下沉、共享 `2px` 黑框接缝、`0px` 贴边 `2px` 纯白焦点环、`4px` 间距网格与官方字号行距，以及全库 **`ui_scale`（GUI Scale）等比缩放**。

---

## 快速预览 Gallery

双击根目录 [`open-gallery.bat`](open-gallery.bat)：
- 选择 **`[1]`**：编译并启动 Windows 原生 GPU 窗口（`nsh-platform-windows` Win32 + Direct2D + DirectWrite）；
- 选择 **`[2]`**：运行 Terminal（Cells）无损降级预览。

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

如需自定义 **GUI Scale (`ui_scale`)**、高对比度或注入开源像素字体（如 `Fusion Pixel` / `GNU Unifont`）：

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

所有组件同时支持通过 `CommonProps` 透传 `class` / `style` / `id` / `ref`，复合组件支持标准父子 Context 受控与非受控写法：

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
} from "nsh-oreui";

export function SettingsDemo() {
  const tab = signal("worlds");
  const scope = signal("friends");
  const mode = signal("survival");
  const renderDist = signal(16);
  const worldName = signal("新世界");

  return (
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
  );
}
```

---

## 文档与验证

- 组件清单与状态规范：[`docs/components.md`](docs/components.md)
- 跨端开发红线与避坑规范：[`docs/nsh-ui-development.md`](docs/nsh-ui-development.md)
- 全量测试与静态检查：
  ```powershell
  cargo test
  cargo clippy --all-targets -- -D warnings
  ```

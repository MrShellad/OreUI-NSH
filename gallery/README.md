# OreUI-NSH Component Gallery

完整展示 `nsh-oreui` 全部 **27 个跨端组件**（Tier 1 全端核心 25 个 + Tier 2 图形增强含 Terminal 降级 2 个）的交互式展厅。

## 页面结构

- `catalog.ts`：27 个组件的完整目录元数据与 OreUI 原组件映射表。
- `App.tsx`：多标签页 Gallery 壳层（`Navigation` + `Tabs` + `ScrollArea`）。
- `pages/OverviewPage.tsx`：核心原型总览（按钮、选择器、连续/分段滑块、进度条、复选框、I/O 开关、45° 菱形单选、像素加载器、输入框与 Tint 标签）。
- `pages/LayoutPage.tsx`：`Container`（4 种层级）、`Card`（插槽）、`Divider`、`Tag`（7 种语义色 + 描边）、`ScrollArea`（原生滚动物理）。
- `pages/ActionsPage.tsx`：`Button`（9 种 OreUI 变体 / 3 种尺寸 / 禁用与加载 / 插槽）、`IconButton`、`ToggleGroup`（单选与多选）。
- `pages/FormsPage.tsx`：`TextField`（Label / Description / Error / Prefix）、`TextArea`、`Checkbox`（含半选）、`Switch`、`RadioGroup` + `Radio`、`Slider`（连续/分段）、`Select`。
- `pages/OverlaysNavPage.tsx`：`Dialog`（Focus Trap + Esc）、`Menu` + `MenuItem`、`Tooltip`、`Navigation`、`Tabs`、`Accordion`、`Table`。
- `pages/FeedbackPage.tsx`：`ProgressBar`、`ProgressRing`（含 `terminalFallback`）、`Spinner`（含 `terminalFallback`）、`Toast`（4 种语义色）。

## 运行方式

1. **NSH 原生跨端运行（Desktop / Mobile / Web / GPUI / Terminal）**：
   ```bash
   cd gallery
   nsh dev
   ```
2. **Cargo 无头集成测试（自动编译并渲染全部 6 个 TSX 页面）**：
   ```bash
   cargo test --test gallery
   ```
3. **Terminal (Cells) 终端直出预览**：
   ```bash
   cargo run --example gallery_terminal
   cargo run --example gallery_terminal -- --light --high-contrast
   ```
4. **浏览器静态预览**：直接打开 `gallery/preview.html`。

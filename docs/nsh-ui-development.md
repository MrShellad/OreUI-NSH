---
name: nsh-ui-development
description: Design, implement, and review cross-platform UI components for Native Shell (nsh) across Native (iOS/Android/macOS/Windows/Linux), Web (HTML), GPUI, and Terminal (Cells) with unified Rust (nshm) and TSX APIs. Use whenever creating, modifying, or reviewing UI components, design tokens, or platform adapters in this repository.
---

# nsh UI Library Development Skill

遵循以下强制规范开发与维护 `nsh`（Native Shell）UI 组件库。核心原则：**语义与逻辑统一、视觉归 App、渲染与交互归平台、Rust 为单一事实来源**。

---

## 1. 核心红线（Hard Rules）

1. **语义优先，禁止平台耦合命名**：组件名必须表达**交互意图**（如 `Menu`、`Select`、`Dialog`、`ActionSheet`），禁止在高频业务 API 中强制暴露平台形态（如让业务方自己判断渲染 `Popover` 还是 `BottomSheet`）。
2. **权责边界不可越界**：
   * **UI 库控制**：语义色彩、间距、布局流、字号层级、圆角、边框、变体（`primary`/`ghost`/`danger`）及动效意图。
   * **平台后端强制接管（禁止魔改）**：文本选区、光标、IME 输入法组合态、系统剪贴板菜单、物理滚动阻尼与回弹、系统返回手势、移动端最小触控热区（≥ 44pt）、原生无障碍树（VoiceOver / TalkBack / UIA / ARIA）。
3. **单一事实来源（SSOT）**：所有组件的 Props Schema、状态机与默认行为**必须**在 Rust（`nshm` crate）中定义；TSX 侧的 `.d.ts` 类型与绑定由工具自动生成或严格镜像，禁止两套逻辑分叉。
4. **键盘优先（Keyboard-First）**：所有交互组件必须具备 100% 纯键盘操作闭环，禁止将 Hover 作为传递关键信息或触发核心功能的唯一入口。
5. **严禁硬编码视觉值**：禁止在组件内部写死十六进制颜色、像素值或字体名，必须全部消费 Semantic / Component Design Tokens。

---

## 2. 跨平台形态映射规范

新增或修改交互组件时，必须严格对齐以下默认平台形态：

| 语义组件 | Desktop (macOS/Win/Linux/GPUI) | Mobile (iOS/Android) | Web (HTML) | Terminal (Cells) |
| :--- | :--- | :--- | :--- | :--- |
| **`Menu`** | 锚点弹出菜单 (Popup / Context) | 底部抽屉 (Bottom Sheet) | Popover / Floating Menu | 锚点或居中高亮浮层列表 |
| **`Select`** | 下拉选择框 (Dropdown) | 原生滚轮或半屏 Sheet | Select / Combobox | 键盘上下键可过滤列表 |
| **`Dialog`** | 居中模态框 + `Esc` 关闭 | 原生 Alert 或全屏 Modal | `<dialog>` 模态层 | Unicode 线框居中弹窗 |
| **`Navigation`** | 侧边栏 (Sidebar) + 顶部栏 | 底部 Tab Bar + 路由栈 | 响应式侧边/顶部导航 | 快捷键切换 Tab / 分屏 Pane |
| **`Tooltip`** | 悬停/聚焦浮层 | 长按提示或降级为辅助文案 | ARIA Tooltip | 底部状态栏提示 |

---

## 3. Rust (`nshm`) 与 TSX 双语 API 契约

### 3.1 命名与类型映射
* **属性命名**：Rust 使用 `snake_case`（`is_disabled`, `on_change`）；TSX 自动映射为 `camelCase`（`isDisabled`, `onChange`）。
* **枚举与变体**：Rust 使用强类型 `enum`（`Size::Md`, `Variant::Primary`）；TSX 映射为字符串联合类型（`'sm' | 'md' | 'lg'`）。
* **受控 / 非受控模式**：统一使用 `value` + `on_change`（受控）与 `default_value`（非受控）。
* **组合优于配置**：复杂组件优先拆分插槽（Slots），Rust 使用链式方法（`.prefix(node)` / `.footer(node)`），TSX 使用 Prop 或命名子组件（`prefix={<Icon />}` / `<Dialog.Footer>`）。

### 3.2 跨桥接层性能红线
* 高频事件（滚动偏移、拖拽坐标、文本逐帧输入）必须在 Rust / 平台原生层完成节流或状态收敛，禁止无节制地跨 JS/TSX 桥接层序列化传递。

---

## 4. Design Tokens 与 Terminal (Cells) 降级规范

### 4.1 三层 Token 结构
* `Primitive`（原始色板/4px 步进）→ `Semantic`（`bg.surface`, `text.primary`, `border.focus`, `status.danger`）→ `Component`（`button.primary.bg`）。
* 所有组件必须响应宿主环境信号：`ColorScheme` (Light/Dark)、`Contrast` (High)、`FontScale`、`ReducedMotion`、`Direction` (LTR/RTL)。

### 4.2 Terminal 后端无损退化规则
* **色彩降级**：`RGBA` → `TrueColor (24-bit)` → `ANSI 256` → `ANSI 16`，保证文字与背景对比度可读。
* **间距折叠**：`< 4px` 折叠为 `0 cell`；`4px ~ 12px` 映射为 `1 cell`；更大间距按比例向上取整。
* **层级表达**：阴影（Shadow）、毛玻璃（Blur）、圆角（Radius）不可静默丢弃导致层级丢失，必须映射为 Unicode 线框（`╭─╮` / `┌─┐`）、高亮边框色或反色背景（Reverse Video）来表达浮层与焦点。
* **组件分级**：
  * **Tier 1（全端核心）**：Layout, Text, Button, Input, Checkbox/Switch, List, Menu, Dialog, Tabs —— **必须**在含 Terminal 在内的所有后端 100% 可用。
  * **Tier 2（图形端增强）**：图表、富媒体等 —— 必须提供内置 ASCII 降级视图或强制要求 `terminal_fallback` 插槽。

---

## 5. 键盘导航与无障碍（A11y）契约

* `Tab` / `Shift+Tab`：按逻辑顺序流转焦点；浮层/模态框打开时必须启用 **Focus Trap**。
* `Arrow Keys`：在复合组件内部（Menu / Tabs / List / RadioGroup）移动选中项。
* `Enter` / `Space`：激活按钮、切换状态或确认选中。
* `Esc`：关闭最顶层浮层并将焦点归还至触发元素。
* **A11y 透传**：必须显式声明组件的 `role`、`label`、`disabled`、`expanded`、`selected` 状态并透传给原生无障碍树，禁止用无语义容器模拟交互控件。

---

## 6. Agent 执行自检清单（Definition of Done）

在提交或完成任何组件开发任务前，必须逐项核对：

- [ ] 组件与 Props 命名符合语义化规范，无平台耦合词汇。
- [ ] 状态机与 Schema 定义在 Rust (`nshm`) 层，TSX 类型已同步且命名符合双语映射规范。
- [ ] 未硬编码颜色、间距或字号，全部引用 Semantic/Component Tokens。
- [ ] 已处理 Terminal (Cells) 后端的渲染降级（线框/焦点反色/间距折叠）。
- [ ] 已验证纯键盘操作闭环（Tab / Arrows / Enter / Esc / Focus Trap）及原生 A11y 属性透传。
- [ ] 已补充 Rust 状态机单元测试及多后端（含 Terminal Cell 缓冲区）快照测试。

---

## 7. OreUI-NSH 实战布局与交互规范（避坑清单）

以下规范均来自实际踩坑与真机截图比对，新增或修改任何组件/Gallery 页面时**必须**遵守：

### 7.1 布局与防溢出
1. **禁止在按钮内层强制 `.w_full()`**：`Button` 与 `ore_bevel_box_reactive` 内部不得写死 `.w_full()`，否则在 `flex-row` 中并排放置多个按钮时首个按钮会占满 `100%` 并把后续按钮顶出容器。`flex-col` 下按钮会自动拉伸；若需要定宽按钮，由调用方外包 `<View class="w-[200px]">`。
2. **`min_h` 与 `h_full()` 禁止混用**：在 Flexbox/Taffy 中，父容器只设 `min_h` 时，子容器的 `h_full()`（`100%`）会退化为 `auto` 导致组件塌缩成细条。必须整条嵌套链统一使用 `flex_col()` + `flex_1()` 撑满 `min_h`。
3. **按钮组防挤压**：卡片/列表行右侧的动作按钮组应显式添加 `shrink-0`，并在 `tests/gallery.rs` 中校验按钮右边界不超出视口宽度。
4. **宽屏与最大化比例**：主内容区居中限宽（如 `max-w-[1120px]`）；操作栏采用「左固定图标 + 中间弹性留白 + 右侧合理宽度动作按钮」；表单类 `SegmentedControl` 使用 `max_width` 避免超宽屏拉成细条。
5. **按钮宽度与对齐决策表（对齐 MC 基岩版）**：

| 场景 | 推荐宽度模式 | 示例 |
| :--- | :--- | :--- |
| **窄卡片 / 通知堆叠底部单按钮** | `w-full` 与上方内容等宽对齐 | 通知列表底部「恢复全部通知」、成就卡片「设为进行中」 |
| **居中确认 / 操作弹窗（Modal Footer）** | **手柄优先：每按钮独占一行 `w-full` 上下堆叠**（`Dialog` 默认 `footerLayout="stacked"`，主操作在上、取消在下，`size="md"`） | 「确认删除世界？」、「创建新世界」、退出确认框 |
| **宽幅宣传弹窗 / 横幅单按钮** | 居中限宽（如 `max-w-[320px] self-center`） | 宽弹窗中的「了解更多」 |
| **列表行 / 工具栏多按钮并排** | 按内容包裹（`shrink-0`） | 卡片右侧「进入 / 编辑」、进度控制「-15% / +15% / 重置」 |
| **主页面顶部操作行** | 左固定图标 + 中间弹性留白 + 右侧定宽（如 `200px`） | 「≡   …   创建新世界 / 导入世界」 |

### 7.2 像素斜角、高光与留白（对齐官方 Bedrock 1.27 `ore-ui`）
1. **四向半透明叠加高光（禁止平涂单色高光框）**：
   - 使用 4 条 `border_width` 宽的半透明白条直接叠在 `face` 上（默认态：深/彩色面 20%/10% 白、亮色面 60%/40% 白；角像素自然叠混）。
2. **Hover 双倍通透高光 + 整档面色切换**：
   - 悬停态面色切换整档（Primary `#3C8527 → #2A641C`、Secondary `#D0D1D4 → #B1B2B5`、Neutral `#48494A → #58585A`），同时四向半透明高光翻倍跃升至 40%/30% 白（亮色面与滑块跃升至 80%/60% 白）。
3. **焦点环零间隙贴边（`0px` Gap）**：
   - `2px`（`1u`）纯白焦点环直接紧贴 `#1E1E1F` 外框外侧（`BorderImageOutset: 0.2rem`），不额外插入透明留白。
3. **内边距必须补偿高光条厚度**：
   - 由于 `2px` 高光条叠在 `face` 内侧，`Button` 内容内边距必须写成 `px(pad_x + unit)` / `py(pad_y + unit)`，确保视觉可见留白完整等于声明值。
4. **尺寸梯度统一收口至 `Size`**：
   - 高度、水平/垂直安全内边距与字号均由 `src/foundation/size.rs` 统一管理（`Sm: 40pt, px 16, py 8, font_size_sm`；`Md: 50pt, px 24, py 12, font_size_body`；`Lg: 60pt, px 32, py 16, font_size_body`）。
   - 页级主操作（如「保存设置 / 恢复默认」）应使用 `md` / `lg`，不要误用 `sm`。
5. **共享描边接缝**：
   - 相邻 `Tab` / `SegmentedControlItem` 通过容器 `.pl(px(unit))` + 子项 `.ml(px(-unit))` 重叠为单一 `2px` 黑框接缝，并设置 `.z_index(move || if is_selected.get() { 0 } else { 1 })` 让凸起项侧边压住下沉项。
6. **轨道类控件禁止边框穿透滑块**：
   - `Slider` 原生 `indicator` / `range` 保持透明无边框；视觉轨道与分段 `2px` 竖线放在独立 `z_index(0)` 背景层，不透明 3D 滑块放在 `z_index(10)` 的 `render_thumb` 中，避免横线穿透滑块。

### 7.3 官方 Bedrock 1.27 排版、字重与 `4px` 间距网格规范
依据官方 Bedrock 1.27 `menus-theme` / `index.css`（`SPACE_SCALE = [0, 4, 8, 12, 16, 20, 24, 32]` 与 `FONT_SIZE_SCALE`）：
1. **标准字号、行高与字重分级**（全部随 `ui_scale` 与 `font_scale` 等比缩放）：
   - **Tag / Badge / Keycap**：`12–13pt`（`font_size_sm`），`line_height: 16pt`，`FontWeight::BOLD`；
   - **Small / 辅助描述 / 表单校验文案**：`13–14pt`（`font_size_sm`），`line_height: 20pt`，`FontWeight::NORMAL`；
   - **Body / 表单标签 / 普通按钮（`Primary` / `Secondary` / `Neutral` / `Ghost`）**：`15–16pt`（`font_size_body`），`line_height: 20pt`（`Sm` 按钮 `18pt`），`FontWeight::NORMAL`；
   - **Display 强调按钮（`Hero` / `Dungeons` / `Legends` / `Gold` / `Danger` / `Realms`）**：`FontWeight::BOLD` + 官方对角 `2px × 2px`（`1u`）硬像素文字投影；
   - **Subheading / 面板标题（`Card` / `Dialog` / `Drawer` / `Navigation`）**：`18–20pt`（`font_size_heading`），`line_height: 24pt`，`FontWeight::BOLD`。
2. **4px 间距网格（`space_step = 4pt * ui_scale`）**：
   - 表单标签与输入框垂直间距：`4pt`（`space_step`）；
   - 列表行与分段控件内部垂直/水平紧凑间距：`8pt`（`space_step * 2`）；
   - 卡片/弹窗头部与底部条垂直留白：`12pt`（`space_step * 3`），内容主体内边距：`16pt`（`space_step * 4`）；
   - 底部 `InputLegend` 水平外边距：`20pt`（`space_step * 5`），快捷键项间距：`24pt`（`space_step * 6`）。
3. **全局 `ui_scale` 等比缩放**：
   - 全局几何尺寸（`unit`、`space_step`、`border_width`、`lip_height`、`focus_ring_width`、字号、`line_height`、`Size::scaled_height`）必须全部乘以 `t.semantic.ui_scale`（默认 `1.0`，范围 `0.5..=4.0`），移动端始终保底触控热区 `>= 44pt`。

### 7.4 官方 Bedrock 1.27 内部动效规范（UI 线程动画与 `ReducedMotion`）
所有组件内部微动效均收口在 [`src/foundation/motion.rs`](../src/foundation/motion.rs)，基于 `nsh-core` 原生 UI 线程 `AnimatedValue` + `Transition` 驱动（零 Taffy 布局重排、零主线程每帧重跑），并统一响应 `HostSignals.reduced_motion`（开启时立即降级为 `0ms` 瞬切）：
- **`Switch`（1:1 像素步进挤压拉伸 + 回弹）**：`250ms` + `Easing::Steps(1, StepPosition::JumpStart)` 4 步关键帧（`0%` 起步 → `25%` 横向拉伸 `1.25×` → `50%` 触底 → `75%` 回弹 `1u` / `-2pt` → `100%` 定格），完整支持 `Direction::Rtl` 镜像；
- **`Slider`（点击弹性过冲 / 拖拽零延迟）**：轨道点按或键盘步进使用 `300ms cubic-bezier(0.39, 1.34, 0.66, 1.02)` 柔和过冲，连续拖拽（更新间隔 `<= 80ms`）自动切为 `0ms` 即时跟手；
- **`Button` / `IconButton` / `Tab` / `SegmentedControl` / `Select` / `Checkbox`**：底座 3D 暗边静止、顶盖使用 `translate_y` + `50ms ease-out` 平滑下压，焦点环使用 `80ms ease-out` 过渡；
- **`Accordion`**：展开 `225ms cubic-bezier(0.34, 1.56, 0.64, 1)` 弹性显现，收起 `100ms linear` 利落合拢；
- **`Dialog` / `Drawer` / `Bubble` / `Toast`（按浮层场景区分入场动效）**：
  - 凡基于 `nsh_base::dialog()` 封装的浮层，必须显式设置 `.animation(ModalAnimation::None)` 关闭宿主默认「从底上滑」动效，交由组件按场景驱动：
  - **居中模态框（`Dialog`）**：遮罩 `275ms ease-out` 淡入，主体严格从窗口正中央缩放弹出（`TransformOrigin::CENTER`，`scale: 0.85 → 1.0` + `opacity: 0 → 1`，无垂直/水平漂移）；
  - **侧边/底部抽屉（`Drawer`）**：遮罩 `overflow_hidden()` + `275ms ease-out` 淡入，面板严格从停靠边滑出——`Right` 从右边缘滑入（`+W → 0`）、`Left` 从左边缘滑入（`-W → 0`）、`Bottom` 从底边缘上滑（`+H → 0`，`400ms`）；
  - **锚点引导气泡（`Bubble`）**：`350ms cubic-bezier(0.34, 1.56, 0.64, 1)` 从 `scale(0.7) + opacity(0)` 原位 Q 弹放大；
  - **通知条（`Toast`）**：`300ms easeOutCubic` 顶部滑落淡入。
- **`TextField` / `TextFieldWithButton` / `CodeInput` 校验失败**：`is_invalid` 从 `false → true` 时触发 `200ms` 水平像素抖动（`0 → +4pt → -4pt → 0`）。

### 7.5 状态切换尺寸稳定性规范（Zero Layout Shift / 零抖动原则）
任何组件在交互态、异步态、校验态或选中态切换时，**必须保持外接盒宽度与高度严格一致**，禁止因状态变化导致组件自身缩放或挤压推开同行/相邻控件：
1. **组件内置状态必须「零宽高变化」**：
   - `Normal / Hovered / Focused / Pressed / Disabled / Loading / Selected` 切换不得改变组件外部占用尺寸。
   - **`Button` `isLoading` 规范**：加载态严禁向文案同级 `flex_row` 动态追加 `⋯` 或图标节点（会撑宽按钮）；必须保持原文案行留在布局流中（`opacity: 0` 隐身占位以锁定精确宽高），并在上层用 `absolute().inset_0()` 居中叠加加载指示器。
   - **`Pressed` 下沉规范**：3D 底部暗边固定在底层，顶盖通过 GPU `translate_y` 下压（而非改变外框高度）。
2. **多态动态文案按钮必须「按最长文案锁定宽度」**：
   - 凡是点击后动态切换文案的按钮（如「加入 Realm」↔「正在连接...」、「连接」↔「断开」、「关注」↔「已关注」），必须设置 `minWidth`（如 `<Button minWidth={160}>`，自动随 `ui_scale` 缩放）或定宽外容器，使其宽度足以容纳所有状态中最长的文案并留出对称内边距，确保前后宽度误差 `<= 0.5pt`、邻近按钮零位移。
3. **条件辅助指示器不得推挤兄弟节点**：
   - 与按钮同行的条件指示器（如连接中 `<Spinner>`、状态角标），必须外包固定尺寸占位槽位（如 `w-[32px] h-[32px]`），或直接收敛进按钮内部覆盖层，禁止出现/消失时导致整行重排。
4. **边框、焦点环与字重恒定防抖**：
   - 焦点环必须在未聚焦态以同宽度（`1u`）透明边框预留占位，禁止聚焦时凭空增加边框厚度；
   - 禁止在无定宽容器中于 Hover/Selected 态将 `FontWeight::NORMAL` 临时切换为 `FontWeight::BOLD`（字宽变大会引发按钮与标签抖动）。
5. **自动化回归门禁**：
   - 任何涉及异步文案切换或 `isLoading` 切换的组件与 Gallery 场景，必须在 `tests/gallery.rs` 中校验状态切换前后的 `width`、`height` 以及相邻按钮 `x` 坐标偏移 `<= 0.5pt`。

### 7.6 `nsh` 事件载荷与交互规避
1. **Event 载荷必须为对象**：Rust `#[derive(Event)]` 变体携带参数时必须标注 `#[args(...)]`；TSX 监听必须解构对象（如 `({ value }) => ...`、`({ checked }) => ...`、`({ open }) => ...`、`({ expanded }) => ...`），禁止按裸基本类型接收。
2. **快速移入点击防丢（`PAN_SLOP / PRESS_SLOP`）**：NSH 桌面端对鼠标按下后微移 `> 6pt`（滚动容器内）或 `> 10pt` 会触发 `cancel_press`。`Tab` 与 `SegmentedControlItem` 在 `on_press_down` 时立即触发 `Select`（`on_press` 保留给键盘与无障碍兜底），并补齐 `hovered` / `pressed` 视觉反馈。
3. **桌面端鼠标光标（Cursor）语义规范**：`nsh-base` 作为无样式原语层默认仅对 `<Link>` 设置 `Cursor::Pointer`，因此 `nsh-oreui` 组件层必须统一显式声明响应式 `.cursor(...)`：
   - 所有可点击/切换/展开控件（`Button`、`IconButton`、`Tab`、`SegmentedControlItem`、`ToggleItem`、`Checkbox`、`Switch`、`Radio`、`Select`、`MenuItem`、`Accordion`、`Slider`、`ListItem`、`DetailedCard`、`Rating` 交互星级、`TextFieldWithButton` 拼接按钮、弹窗/抽屉/气泡/横幅/通知关闭按钮、清空按钮、交互式 `TableRow`）：可用态 `Cursor::Pointer`，禁用态 `Cursor::NotAllowed`，加载态 `Cursor::Wait`；
   - 文本输入控件（`TextField`、`TextArea`、`TextFieldWithButton` 输入区、`FilterBar`、`CodeInput`）：同时在外壳与内层 `input()` 上绑定可用态 `Cursor::Text`、只读态 `Cursor::Default`、禁用态 `Cursor::NotAllowed`（防止内层 `ViewKind::Input` 覆盖禁用光标）；
   - 自定义滚动条滑块（`ScrollArea`）：`Cursor::Grab`。
4. **文本选区高对比度规范（`selection_color` 强制绑定）**：NSH 全后端在文本选中态均保留原前景色 `text_color`（Windows RichEdit 若未设置 `selection_color` 会回退到面向浅色背景的淡蓝 acetate 选区，与深色主题 `#FFFFFF` 文本叠加对比度仅 `~1.8:1`）。因此所有封装 `nsh_core::element::input()` 的组件（`TextField`、`TextArea`、`TextFieldWithButton`、`FilterBar` 等）必须显式绑定 `.selection_color(it.selection_bg.into())`；且 `selection_bg` 必须使用显式非满不透明度（`0 < alpha < 0xFF`），以保证 `nsh_core::selection::highlight_color` 保留调校后的透明度，并在 Dark / Light 与 Normal / High Contrast 全矩阵下与 `input.fg` 保持 WCAG AAA（`>= 7.0:1`）对比度。
5. **Gallery 编写要求**：Gallery 应组织为按功能场景联动的交互式 Demo 页面，而非孤立组件堆砌；新增交互后必须运行 `cargo test`（含 `no_color_literals` 与 `gallery` 端到端测试）与 `cargo clippy --all-targets -- -D warnings`。

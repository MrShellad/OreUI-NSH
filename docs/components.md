# `nsh-oreui` 组件清单与标准化状态规范

`nsh-oreui` 是面向 [Native Shell (`nsh` 0.10)](https://github.com/longbridge/nsh) 的第三方 Minecraft Bedrock Ore UI 设计系统组件库，采用 **Rust (`nshm`) 单一事实来源（SSOT）**，同时支持 Rust 原生应用与 TSX 应用（通过 `nsh_oreui::typescript_declarations()` 自动生成 `types/index.d.ts`），覆盖 **Desktop (macOS/Windows/Linux/GPUI)、Mobile (iOS/Android)、Web (HTML) 与 Terminal (Cells)**。

---

## 1. 全局宿主信号与通用契约

所有组件统一通过三层 Design Token 体系（`Primitive → Semantic → Component`）响应以下 6 项宿主信号，且所有 `#[component]` 原生支持 `nsh` 标准 `CommonProps`（`class`、`style`、`id`、`ref`、`hoverStyle`、`activeStyle`、`disabledStyle` 及平台覆盖）：

| 信号 | 可选值 | 视觉与行为响应 |
| :--- | :--- | :--- |
| **`ColorScheme`** | `Dark`（基岩版默认）/ `Light` | 切换表面层级、文字对比度、边框与四向半透明高光斜面色阶 |
| **`Contrast`** | `Normal` / `High` | 提升外边框、焦点环（高对比度黄/深蓝）与辅助文案对比度 |
| **`FontScale`** | `0.75..=2.5`（默认 `1.0`） | 按比例缩放正文、小号与标题字号 |
| **`UiScale`（GUI Scale）** | `0.5..=4.0`（默认 `1.0`） | 模拟 MC 基岩版等比缩放：`unit`、`space_step`、边框、3D 暗边、控件高度与字号全量同步缩放 |
| **`ReducedMotion`** | `false` / `true` | 关闭按压下沉位移、平滑过渡与 `Spinner` 像素块轮播动画（转为静态指示） |
| **`Direction`** | `Ltr` / `Rtl` | 自动镜像 `Switch` 滑块、`Slider`/`ProgressBar` 进度条、`ScrollArea` 滚动条轨道及左右方向键导航 |

> 字体策略：默认采用无版权风险的系统安全字体回退栈，业务方可通过 `OreTheme::resolve(signals, Some("'Fusion Pixel', sans-serif"), None)` 自由注入开源像素字体。

---

## 2. 全量组件清单（45 类组件 / 51 个导出元素）

### 2.1 基础与容器（Layout & Surfaces — 10 类 / 11 个导出元素）

| 组件（Rust / TSX） | 原型映射 | 分级 | 支持状态 | 变体 / 插槽 / 核心 Props（全量响应式） | Terminal (Cells) 降级 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Container`** | `ore-container` | Tier 1 | `Normal` | `variant`: `Surface` / `Raised` / `Sunken` / `Deep`；`bordered`, `padding` | `┌─┐` 单线框 + 间距折叠 |
| **`Card`** | `ore-card` | Tier 1 | `Normal` | `title`（`24pt` 行高粗体）；按需条件挂载插槽 `header`, `footer`, `children`；官方 `16pt`/`12pt` 4px 网格留白 | 单线框 + 标题与底部分隔线 |
| **`DetailedCard`** | `bedrock-detailedCard` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**, **`Pressed`**（4px 下沉）, `Selected`, `Disabled` | `title`, `subtitle`, `description`, `media` 封面插槽, `badge` 角标插槽, `footer` 附加操作区；`4px` 暗边 + `2px` 像素投影 | `╔ * Title * ╗` 双线框卡片 |
| **`ListItem`** | `bedrock-listItem` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**, **`Pressed`**, `Selected`, `Disabled` | `title`, `description`, `leading`（如 `Avatar`/缩略图）, `trailing`, 分离式右侧 `additional_action` 操作槽；移动端保底 ≥ 44pt | `┌ > Title ┐` 单线列表行 |
| **`Avatar`** | `bedrock-avatar` | Tier 1 | `Normal`, `Online` / `Away` / `Party` / `Offline` | `name`, `initials`, `size`（`Sm` 32pt / `Md` 44pt / `Lg` 56pt）, `status`（`2px` 白色边框像素状态角标）；支持自定义 `children` 肖像 | `[AB]●` / `◐` / `◆` / `○` |
| **`DescriptionList`** + **`StatItem`** | `DescriptionList` / `StatListItem` | Tier 1 | `Normal`, `Striped`, `Highlighted` | `DescriptionList`: `title`, `bordered`；`StatItem`: `label`, `value`, `description`, `striped`, `highlight`, `divider`, `leading`, `trailing` 插槽 | `┌ Stats ┐` 键值表 |
| **`EmptyState`** | `PlayerAccordionEmptyPanel` | Tier 1 | `Normal` | `title`, `description`, `icon` 插槽（默认程序化像素方块徽章）, `action` CTA 插槽, `compact`, `bordered` | `┌ ◇ Title ┐` 空状态框 |
| **`Divider`** | `ore-divider` | Tier 1 | `Normal` | `orientation`: `Horizontal` / `Vertical` | `────` / `│` |
| **`Tag`** | `ore-tag` | Tier 1 | `Normal` | `tone`: `Neutral` / `Primary` / `Success` / `Info` / `Warning` / `Danger` / `Realms`；`outlined`；官方 `16pt` 行高粗体 | `<Label>` |
| **`ScrollArea`** | `ore-scrollbar` | Tier 1 | `Normal` | `max_height`, `bordered`；官方 `4px` 暗轨 + `12px` `#E6E8EB` 滑块；支持 `Rtl` 镜像与原生惯性滚动 | 侧边 `█` / `░` 字符滚动条 |

### 2.2 动作与分段控制（Actions — 4 类）

| 组件（Rust / TSX） | 原型映射 | 分级 | 支持状态 | 变体 / 插槽 / 核心 Props（全量响应式） | Terminal (Cells) 降级 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Button`** | `ore-button` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**（外置 2px 白框）, **`Pressed`**（4px 50ms 下沉）, **`Disabled`**（立体 4px 暗边 / `flat` 扁平）, **`Loading`**（原文案隐身占位 + 居中覆盖层，零宽高抖动）, `Selected` | `variant`: **`Hero`**（粗体+对角投影）/`Primary`/`Secondary`/`Neutral`/`Danger`/`Ghost`/`Legends`/`Dungeons`/`Gold`/`Realms`；`size`: `Sm`/`Md`/`Lg`；`flat`, **`min_width`**（多态文案锁定等宽，随 `ui_scale` 缩放）；插槽 `prefix`, `suffix` | `[ Label ]` / `[> Label <]` / `( Label )` |
| **`IconButton`** | `ore-icon-button` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**, **`Pressed`**, **`Disabled`**, `Selected` | 强制 `accessibility_label`；移动端强制 ≥ 44pt 触控热区；支持全 `OreVariant` 与 `Size` | `[ ⚙ ]` / `[> ⚙ <]` |
| **`SegmentedControl`** + **`SegmentedControlItem`** | MC 基岩版分段控制 | Tier 1 | **`Normal`**（凸起浅灰 Secondary）, **`Hovered`**, **`Focused`**, **`Pressed`**, **`Selected`**（下沉 4px Primary + 底部 2px 白条）, `Disabled` | 父子 `Context` 自动联动（子项只需传 `value`）；`title`, `description`, `active_description`；`nsh_base::tabs` WAI-ARIA 左右方向键循环切换 + 共用 `2px` 接缝描边 | `[ 受邀玩家 ]│[*好友*]│[ 好友的好友 ]` |
| **`ToggleGroup`** + **`ToggleItem`** | `ore-toggles` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**, **`Pressed`**, **`Selected`**, `Disabled` | 父子 `Context` 自动联动（`Single`: `value`/`default_value`；`Multiple`: `values`/`default_values`）；`nsh_base::toggle_group` 方向键游走焦点 | `[*A*] [ B ]` |

### 2.3 表单与输入（Forms & Inputs — 11 类）

| 组件（Rust / TSX） | 原型映射 | 分级 | 支持状态 | 变体 / 插槽 / 核心 Props（全量响应式） | Terminal (Cells) 降级 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`TextField`** | `ore-textfield` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**（0px 贴边 2px 白框）, **`Pressed`**, **`ReadOnly`**, **`Disabled`**, **`Invalid`**（红框+200ms 抖动+报错文案） | 官方 `#313233` 底 + `4px` `#242425` 顶部凹陷内阴影 + `#6CC349` 绿色光标 + **WCAG AAA 高对比度选区底色（`selection_bg`）**；`label`/`description`/`error_message`、`is_read_only`、`is_required`、`is_password`、`max_length`、`clearable`；`Change` + `Submit` | `[>Bedrock___<]` |
| **`TextFieldWithButton`** | `TextFieldWithButton` / `world-seed-with-button` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**, **`Pressed`**, **`ReadOnly`**, **`Disabled`**, **`Invalid`** | 凹陷输入框（含 WCAG AAA `selection_bg`）与右侧 3D 斜面动作按钮共享 `2px` 垂直接缝无缝拼接；`button_label`, `button_variant`, `is_button_disabled`, `clearable`；事件 `Change` / `Submit` / `Action` | `[ 86753_ ][ Roll ]` |
| **`TextArea`** | `ore-textarea` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**, **`ReadOnly`**, **`Invalid`**, **`Disabled`** | 与 `TextField` 完全对称的凹陷 4px 顶阴影、WCAG AAA `selection_bg` 与表单 Props 契约（`label`, `description`, `error_message`, `is_read_only`, `is_required`, `max_length`, `rows`） | 单线框多行输入区 |
| **`FilterBar`** | `bedrock-filterBar` | Tier 1 | **`Normal`**, **`Focused`**, **`Disabled`** | `value`/`default_value`, `placeholder`, `active_filter_count`（绿色激活过滤数徽章）, `result_count`, `trailing` 排序/筛选操作槽；内置搜索符号、清空按钮与 WCAG AAA `selection_bg`；`Change` / `Submit` / `Clear` | `[⌕ survival] (Filters: 2)` |
| **`CodeInput`** | `bedrock-codeInput` | Tier 1 | **`Normal`**, **`Focused`**, **`Invalid`**, **`Disabled`** | 基于 `nsh_base::otp_input()`；`length`, `groups`（如 `2` 组 3+3）, `mode`（`Numeric` / `Alphanumeric`）, `masked`, `label`, `description`, `error_message`；支持键盘自动跳格、退格与整段粘贴；`Change` / `Complete` | `[M] [C] [2] [·] [·] [·]` |
| **`Checkbox`** | `ore-checkbox` | Tier 1 | `Unchecked`, `Checked`, **`Indeterminate`**, **`Hovered`**, **`Focused`**, **`Pressed`**, `Invalid`, `Disabled` | 3D 斜面复选框（随 `ui_scale` 缩放）；移动端 ≥ 44pt 热区补偿 | `[ ]` / `[x]` / `[-]` |
| **`Switch`** | `ore-switch` | Tier 1 | `On` / `Off` × **`Normal`**, **`Hovered`**, **`Focused`**（滑块外置 2px 白框）, **`Pressed`**, **`Disabled`** | 官方 1:1 `60×28pt` 50/50 双色分轨（ON `#3C8527` / OFF `#8C8D90`）+ `32×32pt` 正方形 3D 滑块（顶部高出 `4pt`）+ 切角像素 `O` + `250ms step-start` 挤压拉伸回弹动画；支持 `ui_scale` 与 `Rtl` 镜像 | `[ON ]` / `[OFF]` |
| **`RadioGroup`** + **`Radio`** | `ore-radio-group`, `ore-radio` | Tier 1 | `Unchecked`（`neutral50` `#8C8D90`）, `Checked`, **`Hovered`**, **`Focused`**（整行贴边 2px 白框）, **`Pressed`**, `Disabled` | 官方 `20×20pt` 45° 旋转菱形 + 四向半透明白高光斜面 + 中心 **`8×8pt` 2×2 四象限白银像素宝石**（`#FFFFFF / #E6E8EB / #D0D1D4`）；支持 `description` 副标题、`variant`（`Primary`/`Realms`/`Neutral`）；`44pt` 最小行高 + `16pt` 间距；`nsh_base::radio_group` 方向键循环 | `(*)` / `( )` |
| **`Slider`** | `ore-slider` | Tier 1 | **`Normal`**, **`Hovered`**（滑块压暗增强对比）, **`Focused`**（滑块外置 2px 白框）, **`Pressed`**, **`Disabled`** | `label`, `show_value`, `min`, `max`, `step`, `segmented`（绿色分段 + `2px` 黑框分隔线 / 绿色连续）；点按 `300ms` 过冲 / 拖拽 `0ms` 跟手；支持 `Rtl` 镜像与 **Rust 侧拖拽步进节流** | `[===●---]` |
| **`Stepper`** | `ore-stepper` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**, **`Pressed`**, **`BoundaryDisabled`**, **`Invalid`**（200ms 抖动）, `Disabled` | 左右 3D Secondary `[-]`/`[+]` 像素步进键与中间 `#313233` 凹陷数值读数框共边拼接；`min`/`max`/`step`, `unit_label`, `min_value_width`（锁定居中宽防止数字位宽变化抖动）；支持方向键与 `Home`/`End` | `[-] [ 16 区块 ] [+]` |
| **`Select`** | `ore-select` | Tier 1 | **`Normal`**, **`Hovered`**, **`Focused`**, **`Open`**, **`Pressed`**, **`Disabled`** | 与 `MenuItem` 通过 `Context` 自动同步选中值/关闭浮层；基于 `overlay()` 脱离父级裁剪：Desktop 锚点浮层 / Mobile Bottom Sheet；支持点击外部与 `Esc` 关闭 | `┌─┐` 可过滤高亮列表 |

### 2.4 浮层、导航与数据（Overlays, Navigation & Data — 12 类 / 17 个导出元素）

| 组件（Rust / TSX） | 原型映射 | 分级 | 支持状态 | 变体 / 插槽 / 核心 Props（全量响应式） | Terminal (Cells) 降级 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Dialog`** | `ore-modal` | Tier 1 | `Closed`, `Open`（**原生 `nsh_base::dialog()` 模态层 + 窗口中心缩放弹出 + Focus Trap** + `Esc`/遮罩关闭并归还焦点） | `#[prop(lazy)] children` 支持无限次反复开合；`title`（居中标题 + 右侧 `✕`）、`footer_layout`（默认 `Stacked` 手柄友好每按钮独占一行全宽堆叠 / `Inline`）、`close_on_escape`、`close_on_outside_click`、`footer` 插槽 | `╔═╗` 双线框居中弹窗 |
| **`Drawer`** | `bedrock-drawer` | Tier 1 | `Closed`, `Open`（**原生 `nsh_base::dialog()` 侧边/底部定向滑出 + Focus Trap**） | `side`: `Right`（右滑入）/ `Left`（左滑入）/ `Bottom`（底上滑）；`title`, `width`（默认 `380pt` 随 `ui_scale` 缩放）, `footer`, `#[prop(lazy)] children`, `close_on_escape`, `close_on_outside_click` | `╔ Friends ╗` 双线侧栏 |
| **`Bubble`** | `bubbleBase` / `bubbleAction` | Tier 1 | `Closed`, `Open`（**锚点 Q 弹弹出 + 自动翻转**） | 官方 `2px` `#1E1E1F` 外框 + `4px` `#8B8B8B` 内像素边 + `#5D5D5D` 主体；`title`, `placement`, `align`, `max_width`, `trigger`, `footer`, `#[prop(lazy)] children` | `╭ Tip ───╮` 圆角气泡 |
| **`Menu`** + **`MenuItem`** | `ore-dropdown` | Tier 1 | `Closed`, `Open`, **`Hovered`**, **`Focused`**, `Active`（2px 亮灰描边 + 右侧像素 `✓`）, `Disabled` | `#[prop(lazy)] children` + `overlay()` 顶层门户：Desktop 锚点弹出 / Mobile Bottom Sheet；与 `Select` 触发器等宽等高对齐 | `╭─╮` 圆角浮层列表 |
| **`Tooltip`** | `ore-tooltip` | Tier 1 | `Closed`, `Open` | 默认基于 `overlay().hint(...)` **悬停/聚焦自动触发**，同时兼容受控 `open`；`placement`: `Top` / `Bottom` | 底部状态栏提示 `Hint: ...` |
| **`Tabs`** + **`Tab`** | MC 基岩版顶部标签栏 | Tier 1 | **`Normal`**（凸起深灰 3D）, **`Hovered`**, **`Focused`**, **`Pressed`**, **`Selected`**（下沉 4px + 底部 2px 白条）, `Disabled` | 父子 `Context` 自动联动；`icon` 插槽、`count` 计数徽标；`nsh_base::tabs` 左右方向键切换 + 共用 `2px` 接缝描边 | `[_Worlds_]│ Friends` |
| **`Navigation`** | `ore-navbar` | Tier 1 | `Normal` | `title`（`24pt` 行高）, `placement`: `Top` / `Bottom` / `Side`；`52pt` 最小高度 + `16pt` 水平留白；插槽 `leading`, `trailing` | `[1:Play*] \| 2:Settings` |
| **`Accordion`** | `ore-accordion` | Tier 1 | `Collapsed`, `Expanded`, **`Hovered`**, **`Focused`**（`z_index(1)` 贴边 2px 白框）, **`Pressed`**, `Disabled` | 官方 `neutral80`（`#313233`）深色标题栏（`44pt` 高 + `16pt` 左右边距）+ 程序化 `7u×4u` 像素折线箭头 + 与展开区 `-2px` 无缝共边；`title`, `count`, `expanded`/`default_expanded`；`225ms` 弹性展开 / `100ms` 线性收起 | `▸` / `▾` 折叠指示 |
| **`Carousel`** + **`CarouselSlide`** | `bedrock-carousel` | Tier 1 | **`Active`**, **`Hovered`**, **`Focused`**, **`Pressed`**, `Disabled` | 商店/精选横幅轮播：左右 3D 斜面像素箭头按钮 + 底部可点像素分页指示块 + `height` 定高零抖动；`slide_count`, `active_index`/`default_index`, `loop_slides`, `show_arrows`, `show_indicators`；支持 `←`/`→`/`Home`/`End` 与 `Rtl` 镜像 | `┌ Carousel ┐ < Slide > (1/3)` |
| **`Table`** + **`TableHeader`** + **`TableRow`** + **`TableCell`** | `ore-table` | Tier 1 | `Normal`, `Hovered`, `Selected`, `ActiveRow`（键盘上下行焦点） | 结构化表头（`TableHeader` 深色底）、斑马纹/悬停/选中行（`TableRow` `striped`/`selected` + `on_select`）、对齐与弹性列宽单元格（`TableCell` `align`/`width`/`header`） | Unicode `┌┬┐├┼┤└┴┘` 表格 |
| **`Keycap`** + **`InputLegend`** | `buttonIconKeyboard` + `inputLegend` | Tier 1 | `Normal` | `Keycap`: `#E6E8EB` 键帽面 + `4px` `#B1B2B5` 底部立边 + `hint` 右侧提示；`InputLegend`: 底部 `#1E1E1F` 快捷键图例栏 + 顶 `2px` 半透明白分割线 + `24pt` 项间距 | `[Enter] Select   [Esc] Back` |

### 2.5 反馈与指示（Feedback — 8 类）

| 组件（Rust / TSX） | 原型映射 | 分级 | 支持状态 | 变体 / 插槽 / 核心 Props（全量响应式） | Terminal (Cells) 降级 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Badge`** | `ore-badge` | Tier 1 | `Visible`, `Hidden`（`count == 0` 且 `!show_zero`） | 支持**独立行内数字/红点**或**包裹子组件右上角浮动角标**（`Rtl` 自动镜像左上角，`PointerEvents::None` 不拦点击）；`count`, `max_count`（默认 `99`→`99+`）, `dot`, `label`, `show_zero`, `tone`（`Danger`/`Primary`/`Info`/`Warning`/`Realms`/`Neutral`）, `bordered` | `(5)` / `(99+)` / `(●)` |
| **`Skeleton`** | `ore-skeleton` | Tier 1 | `Pulsing`（`1200ms` UI 线程 4 步像素呼吸）, `Static`（`ReducedMotion` 或 `animated=false`） | 像素风锐角加载占位块；`variant`: `Rect` / `Text`（支持 `lines` 多行且末行自动缩窄至 `65%`）/ `Avatar`（`44×44pt`）；`width`, `height`, `lines`, `animated`, `bordered` | `▒▒▒▒▒▒` 字符像素块 |
| **`CalloutBanner`** | `bedrock-calloutBanner` | Tier 1 | `Open`, `Dismissed` | `tone`: `Neutral` / `Info` / `Success` / `Warning` / `Danger`；`#313233` 暗底 + `2px` 像素阴影 + 左侧语义色条 + `action` 插槽 + 分离式右侧 `dismissible` 关闭键 | `┌ INFO ┐` 提示横幅 |
| **`Rating`** | `AverageRating` / `iconStarGolden` | Tier 1 | `ReadOnly`（支持 `.5` 半星）, `Interactive`（**`Hovered` 预览**, **`Focused`**, `Disabled`） | 程序化 `7×7` 像素五角星（`#F7DB53` 金色填充 + `#1E1E1F` 像素描边）；`value`/`default_value`, `max`, `size`, `is_read_only`, `show_value`, `count`, `label` | `★★★★⯨ 4.5 (128)` |
| **`ProgressBar`** | `ore-progress-bar` | Tier 1 | `Normal` | `value`, `max`, `show_label`；`2px` 边框 + `2px` 留白内边距 + 下方居中百分比；支持 `Rtl` 镜像 | `████░░░░ 59%` |
| **`ProgressRing`** | `ore-progress-ring` | Tier 2 | `Normal` | **12 段像素方环**逐段点亮 + 中心百分比读数；`value`, `max`, `size`, `show_label`；支持 `terminal_fallback` 插槽 | 内置 Braille 环 `⡟ 68%` |
| **`Spinner`** | `ore-spinner` | Tier 2 | `Spinning`, `ReducedMotion`（静止） | **MC 经典 8 像素方块方形环**顺时针追光动画；`size`, `label`；支持 `terminal_fallback` 插槽 | 内置 Braille 旋转 `⠋ Loading` / 静止 `● Loading` |
| **`Toast`** | `ore-toast` | Tier 1 | `Open`, `Dismissed` | 响应式 `tone`: `Info` / `Success` / `Warning` / `Danger`；`title`, `description`, **`action` 操作插槽**, `dismissible` | `╭ OK ───╮` 顶部/底部状态条 |

---

## 3. 5 大交互状态视觉规范（对齐官方 Bedrock 1.27 `ore-ui`）

依据官方 Minecraft Bedrock 1.27 `menus-theme` / `menus-atlas` 9-Slice 像素模板，所有 3D 斜面交互控件统一遵循以下 5 态闭环：

1. **`Normal`**：完整 3D 斜面（`2px` `#1E1E1F` 外框 + 顶/左 20% 白、右/底 10% 白半透明高光带，亮色面为 60%/40% + `4px` 彩色底部立体暗边）。
2. **`Hovered`**：主色切换整整 1 档（如 Primary `#3C8527 → #2A641C`、Secondary `#D0D1D4 → #B1B2B5`、Neutral `#48494A → #58585A`），**同时四向半透明高光翻倍跃升**（40%/30% 白，亮色面 80%/60% 白），呈现游戏内标志性的深底亮框通透质感。
3. **`Focused`**：保持立体斜面外观，并在 `#1E1E1F` 外框外侧**零间隙（`0px`）紧贴**绘制 `2px` 纯白焦点框（高对比度模式下自动切换为高对比焦点色）。
4. **`Pressed`**：底色落至与暗边同色、面片下沉 `4px`、底部 3D 立体暗边折叠消失（开启 `ReducedMotion` 时保留色变并取消位移）。
5. **`Disabled`**：立体按钮保留 `4px` `#8C8D90` 底部暗边 + `#B1B2B5` 面色 + `#58585A` 边框与文字（`flat={true}` 扁平按钮则无暗边），拦截所有指针与键盘事件。

---

## 4. 键盘导航、无障碍（A11y）与工程门禁

- `Tab` / `Shift+Tab`：全控件按逻辑顺序流转焦点并触发 `Focused` 白色焦点框；`Dialog` 打开时通过 `nsh_base::dialog()` 强制 **Focus Trap**。
- `Arrow Keys`：`Tabs`、`SegmentedControl`、`ToggleGroup`、`RadioGroup`、`Menu`、`Select`、`Slider`、`Stepper`、`Carousel`、`Table` 均支持键盘方向键循环/步进，并在 `Direction::Rtl` 下自动反转左右方向键。
- `Enter` / `Space`：激活按钮、勾选/切换开关、提交单行输入框（`TextFieldEvent::Submit`）、展开折叠面板或确认菜单选中。
- `Esc`：关闭最顶层 `Dialog`/`Menu`/`Select` 并将焦点归还至触发元素。
- **质量门禁**：全量组件通过 `cargo test`（状态机单测 + `nsh-testing` 无头渲染 + Terminal 快照 + TSX `types/index.d.ts` 自动生成与双语契约校验 + Gallery 端到端交互/溢出/重展开测试 + `no_color_literals` 零硬编码门禁）与 `cargo clippy --all-targets -- -D warnings`。

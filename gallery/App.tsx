import { View, mount, signal } from "nsh";
import { Window } from "nsh/desktop";
import {
  InputLegend,
  Keycap,
  Navigation,
  ScrollArea,
  Tab,
  Tabs,
  Tag,
} from "nsh-oreui";
import { COMPONENT_CATALOG } from "./catalog";
import { ActionsPage } from "./pages/ActionsPage";
import { FeedbackPage } from "./pages/FeedbackPage";
import { FormsPage } from "./pages/FormsPage";
import { OverlaysNavPage } from "./pages/OverlaysNavPage";
import { OverviewPage } from "./pages/OverviewPage";

type PageKey = "play" | "settings" | "actions" | "overlays" | "feedback";

/**
 * OreUI-NSH Interactive Demo Gallery (TSX).
 * Organizes all 45 component families of `nsh-oreui` into 5 realistic, interactive
 * Minecraft Bedrock OreUI scenarios instead of disconnected component lists.
 */
export default function App() {
  const activePage = signal<PageKey>("play");
  const editingWorld = signal("新世界");

  const openWorldSettings = (name: string) => {
    editingWorld.set(name);
    activePage.set("settings");
  };

  return (
    <View class="flex-1 flex-col w-full h-full bg-[#1e1e1f]">
      <Navigation
        title="OreUI-NSH Demo Gallery"
        accessibilityLabel="OreUI-NSH Gallery Navigation"
        trailing={<Tag tone="realms" label={`${COMPONENT_CATALOG.length} Components`} />}
      >
        <Tag tone="primary" label="nsh 0.11" />
      </Navigation>

      <Tabs
        value={activePage()}
        accessibilityLabel="Demo Scenarios"
        onChange={({ value }) => activePage.set(value as PageKey)}
      >
        <Tab value="play">开始游戏</Tab>
        <Tab value="settings">世界设置</Tab>
        <Tab value="actions">动作与状态</Tab>
        <Tab value="overlays">弹窗与导航</Tab>
        <Tab value="feedback">反馈与数据</Tab>
      </Tabs>

      <ScrollArea accessibilityLabel="Gallery Content">
        {activePage() === "play" ? <OverviewPage onOpenSettings={openWorldSettings} /> : null}
        {activePage() === "settings" ? <FormsPage worldName={editingWorld()} /> : null}
        {activePage() === "actions" ? <ActionsPage /> : null}
        {activePage() === "overlays" ? <OverlaysNavPage /> : null}
        {activePage() === "feedback" ? <FeedbackPage /> : null}
      </ScrollArea>

      <InputLegend>
        <Keycap label="Enter" hint="选择 / 确认" />
        <Keycap label="Tab" hint="切换焦点" />
        <Keycap label="← →" hint="切换标签" />
        <Keycap label="Esc" hint="关闭浮层" />
      </InputLegend>
    </View>
  );
}

mount(() => (
  <Window id="main" title="OreUI-NSH Demo Gallery">
    {App}
  </Window>
));

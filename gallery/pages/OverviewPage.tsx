import { Text, View, signal } from "nsh";
import {
  Avatar,
  Button,
  CalloutBanner,
  Card,
  Carousel,
  CarouselSlide,
  Container,
  DetailedCard,
  Dialog,
  Divider,
  EmptyState,
  FilterBar,
  IconButton,
  ListItem,
  MenuItem,
  ProgressBar,
  Rating,
  Select,
  Spinner,
  Tab,
  Table,
  Tabs,
  Tag,
  TextField,
  Toast,
} from "nsh-oreui";

interface WorldEntry {
  id: string;
  name: string;
  mode: string;
  size: string;
  date: string;
  seed: string;
}

const INITIAL_WORLDS: WorldEntry[] = [
  { id: "w1", name: "新世界", mode: "生存", size: "12.4MB", date: "2026/12/19", seed: "8675309" },
  { id: "w2", name: "红石实验室", mode: "创造", size: "4.8MB", date: "2026/12/12", seed: "4041337" },
  { id: "w3", name: "空岛挑战", mode: "生存", size: "0.9MB", date: "2026/11/28", seed: "992104" },
];

export interface OverviewPageProps {
  onOpenSettings?: (worldName: string) => void;
}

/**
 * Play Hub Demo — recreates Minecraft Bedrock's interactive Play screen:
 * Tabs (世界 / Realms / 服务器) + View toggle & Create/Import actions +
 * selectable world list + Create World dialog + live launch feedback.
 */
export function OverviewPage(props: OverviewPageProps) {
  const bedrockTab = signal<"worlds" | "realms" | "servers">("worlds");
  const compactView = signal(false);
  const worlds = signal<WorldEntry[]>(INITIAL_WORLDS);
  const selectedId = signal("w1");
  const searchQuery = signal("");
  const bannerOpen = signal(true);
  const featuredSlide = signal(0);

  const filteredWorlds = () => {
    const q = searchQuery().trim().toLowerCase();
    if (!q) return worlds();
    return worlds().filter(
      (w) => w.name.toLowerCase().includes(q) || w.mode.toLowerCase().includes(q),
    );
  };

  // Create World Dialog state
  const createOpen = signal(false);
  const newName = signal("");
  const newMode = signal("生存");
  const newModeOpen = signal(false);
  const nameError = signal("");

  // Launch Toast state
  const toastOpen = signal(false);
  const toastTitle = signal("");
  const toastDesc = signal("");
  const connecting = signal(false);

  const notify = (title: string, desc: string) => {
    toastTitle.set(title);
    toastDesc.set(desc);
    toastOpen.set(true);
  };

  const handleCreate = () => {
    const trimmed = newName().trim();
    if (!trimmed) {
      nameError.set("请输入世界名称。");
      return;
    }
    const id = `w-${Date.now()}`;
    const entry: WorldEntry = {
      id,
      name: trimmed,
      mode: newMode(),
      size: "0.1MB",
      date: "刚刚",
      seed: String(Math.floor(Math.random() * 9999999)),
    };
    worlds.set([entry, ...worlds()]);
    selectedId.set(id);
    newName.set("");
    nameError.set("");
    createOpen.set(false);
    notify("世界已创建", `已添加「${trimmed}」（${newMode()}）到世界列表。`);
  };

  return (
    <Container variant="surface" padding={20} bordered={false}>
      <View class="flex-col gap-5 w-full max-w-[1120px] self-center">
        {/* Live Toast Banner */}
        <Toast
          tone="success"
          title={toastTitle()}
          description={toastDesc()}
          open={toastOpen()}
          onDismiss={() => toastOpen.set(false)}
        />

        {/* Official Bedrock 1.27 CalloutBanner */}
        <CalloutBanner
          tone="info"
          title="Bedrock 1.27 OreUI 规范已对齐"
          description="新增 ListItem、DetailedCard、FilterBar、Drawer、CodeInput、Avatar 与 InputLegend，全量校准 4px 网格与字号行距。"
          open={bannerOpen()}
          dismissible={true}
          onDismiss={() => bannerOpen.set(false)}
          action={
            <Button
              variant="secondary"
              size="sm"
              onPress={() => notify("规范同步", "当前已应用 Bedrock 1.27 四向高光、0px 焦点环与 4px 网格。")}
            >
              查看详情
            </Button>
          }
        />

        {/* Main Bedrock Play Stage */}
        <Container variant="deep" padding={16}>
          <View class="flex-col gap-4 w-full">
            <Tabs value={bedrockTab()} accessibilityLabel="游戏模式">
              <Tab
                value="worlds"
                count={worlds().length}
                isSelected={bedrockTab() === "worlds"}
                onSelect={() => bedrockTab.set("worlds")}
              >
                世界
              </Tab>
              <Tab
                value="realms"
                isSelected={bedrockTab() === "realms"}
                onSelect={() => bedrockTab.set("realms")}
              >
                Realms
              </Tab>
              <Tab
                value="servers"
                isSelected={bedrockTab() === "servers"}
                onSelect={() => bedrockTab.set("servers")}
              >
                服务器
              </Tab>
            </Tabs>

            {/* Bedrock Action Bar: fixed left IconButton + flexible spacer + right action buttons */}
            <View class="flex-row items-center gap-3 w-full">
              <IconButton
                accessibilityLabel={compactView() ? "切换为详细卡片视图" : "切换为紧凑列表视图"}
                variant={compactView() ? "primary" : "neutral"}
                size="lg"
                onPress={() => compactView.set(!compactView())}
              >
                ≡
              </IconButton>
              <View class="flex-1" />
              <View class="w-[200px]">
                <Button variant="primary" size="lg" onPress={() => createOpen.set(true)}>
                  创建新世界
                </Button>
              </View>
              <View class="w-[200px]">
                <Button
                  variant="secondary"
                  size="lg"
                  onPress={() => notify("导入世界", "已模拟导入示例模板 .mcworld 文件。")}
                >
                  导入世界
                </Button>
              </View>
            </View>

            <Divider />

            {/* Tab 1: Interactive World List with FilterBar + ListItem */}
            {bedrockTab() === "worlds" ? (
              <View class="flex-col gap-3 w-full">
                <FilterBar
                  value={searchQuery()}
                  placeholder="搜索世界名称或模式（如 生存 / 创造）..."
                  activeFilterCount={searchQuery().trim() ? 1 : 0}
                  resultCount={`${filteredWorlds().length} / ${worlds().length} 个世界`}
                  accessibilityLabel="搜索世界"
                  onChange={({ value }) => searchQuery.set(value)}
                  onClear={() => searchQuery.set("")}
                />

                {filteredWorlds().length === 0 ? (
                  <EmptyState
                    compact={true}
                    title="未找到匹配的世界"
                    description="当前搜索关键词没有命中任何存档，可清空筛选条件重新查看。"
                    action={
                      <Button variant="primary" size="sm" onPress={() => searchQuery.set("")}>
                        清空筛选
                      </Button>
                    }
                  />
                ) : (
                  filteredWorlds().map((w) => {
                  const isSel = selectedId() === w.id;
                  return (
                    <ListItem
                      key={w.id}
                      title={w.name}
                      description={
                        compactView()
                          ? w.mode
                          : `${w.mode} · ${w.size} · ${w.date} · 种子 ${w.seed}`
                      }
                      isSelected={isSel}
                      leading={
                        <Avatar
                          name={w.name}
                          size={compactView() ? "sm" : "md"}
                          status={isSel ? "online" : w.mode === "创造" ? "party" : "none"}
                        />
                      }
                      trailing={
                        <View class="flex-row items-center gap-2 shrink-0">
                          {isSel ? <Tag tone="primary" label="已选中" /> : null}
                          <Tag tone={w.mode === "生存" ? "neutral" : "info"} label={w.mode} />
                        </View>
                      }
                      additionalAction={
                        <View class="flex-row items-center gap-2 shrink-0">
                          <Button
                            variant="primary"
                            size="sm"
                            onPress={() => {
                              selectedId.set(w.id);
                              notify("正在加载世界", `正在进入「${w.name}」（${w.mode}）...`);
                            }}
                          >
                            进入
                          </Button>
                          <Button
                            variant="neutral"
                            size="sm"
                            onPress={() => {
                              selectedId.set(w.id);
                              if (props.onOpenSettings) {
                                props.onOpenSettings(w.name);
                              } else {
                                notify("编辑世界", `已打开「${w.name}」设置。`);
                              }
                            }}
                          >
                            编辑
                          </Button>
                        </View>
                      }
                      onPress={() => selectedId.set(w.id)}
                    />
                  );
                })
                )}
              </View>
            ) : null}

            {/* Tab 2: Realms Subscription & DetailedCard Templates Demo */}
            {bedrockTab() === "realms" ? (
              <View class="flex-col gap-4 w-full">
                <Card title="Realms Plus — 私人服务器">
                  <View class="flex-row items-center gap-2 flex-wrap">
                    <Tag tone="realms" label="已订阅 · 剩余 18 天" />
                    <Tag tone="primary" label="在线 3 / 10" />
                  </View>
                  <ProgressBar value={30} max={100} accessibilityLabel="Realms 玩家容量" />
                  <View class="flex-row items-center gap-3 flex-wrap">
                    <Button
                      variant="realms"
                      size="md"
                      minWidth={160}
                      onPress={() => {
                        connecting.set(!connecting());
                        notify("Realms 连接", connecting() ? "正在连接专属 Realm..." : "已取消连接。");
                      }}
                    >
                      {connecting() ? "正在连接..." : "加入 Realm"}
                    </Button>
                    <Button
                      variant="secondary"
                      size="md"
                      onPress={() => notify("邀请好友", "已复制 Realms 邀请链接。")}
                    >
                      邀请好友
                    </Button>
                    <View class="w-[32px] h-[32px] items-center justify-center shrink-0">
                      {connecting() ? <Spinner size={28} accessibilityLabel="连接中" /> : null}
                    </View>
                  </View>
                </Card>

                <View class="flex-row items-stretch gap-4 flex-wrap">
                  <View class="flex-1 min-w-[280px]">
                    <DetailedCard
                      title="樱花山谷 · 精选模板"
                      subtitle="官方制作 · 生存冒险"
                      description="开局自带樱花村落与地下矿洞铁路，适合 2–10 人 Realms 联机。"
                      media={<View class="w-full h-[88px] bg-[#3c8527]" />}
                      badge={<Tag tone="realms" label="Realms Plus" />}
                      footer={<Rating value={4.5} isReadOnly={true} showValue={true} count={128} size="sm" />}
                      onPress={() => notify("模板详情", "已选中「樱花山谷 · 精选模板」。")}
                    />
                  </View>
                  <View class="flex-1 min-w-[280px]">
                    <DetailedCard
                      title="红石机械工坊"
                      subtitle="社区推荐 · 创造模式"
                      description="内置 24 组自动农场与活塞电梯原型，直接一键部署至世界。"
                      media={<View class="w-full h-[88px] bg-[#7345e5]" />}
                      badge={<Tag tone="info" label="免费模板" />}
                      footer={<Rating value={5.0} isReadOnly={true} showValue={true} count={64} size="sm" />}
                      onPress={() => notify("模板详情", "已选中「红石机械工坊」。")}
                    />
                  </View>
                </View>
              </View>
            ) : null}

            {/* Tab 3: Multiplayer Servers Demo */}
            {bedrockTab() === "servers" ? (
              <View class="flex-col gap-4 w-full">
                <Table accessibilityLabel="精选服务器列表">
                  <View class="flex-row items-center justify-between w-full gap-3">
                    <Tag tone="primary" label="CubeCraft · 420/1000 · 38ms" />
                    <Button variant="primary" size="sm" onPress={() => notify("加入服务器", "正在连接 CubeCraft...")}>
                      连接
                    </Button>
                  </View>
                  <View class="flex-row items-center justify-between w-full gap-3">
                    <Tag tone="info" label="The Hive · 890/2000 · 44ms" />
                    <Button variant="primary" size="sm" onPress={() => notify("加入服务器", "正在连接 The Hive...")}>
                      连接
                    </Button>
                  </View>
                  <View class="flex-row items-center justify-between w-full gap-3">
                    <Tag tone="warning" label="本地局域网 · 1/8 · 4ms" />
                    <Button variant="secondary" size="sm" onPress={() => notify("加入局域网", "正在进入本地主机...")}>
                      连接
                    </Button>
                  </View>
                </Table>
              </View>
            ) : null}
          </View>
        </Container>

        {/* Featured Marketplace Carousel */}
        <Card title="商店精选轮播（Carousel / CarouselSlide）">
          <Carousel
            slideCount={3}
            activeIndex={featuredSlide()}
            height={188}
            accessibilityLabel="Minecraft 商店精选轮播"
            onChange={({ index }) => featuredSlide.set(index)}
          >
            <CarouselSlide
              index={0}
              badge="MARKETPLACE PASS"
              title="150+ 精选世界与皮肤包随心畅玩"
              subtitle="每月持续更新官方与创作者内容，一键导入你的本地或 Realms 世界。"
              tone="primary"
              action={
                <Button variant="primary" size="sm" onPress={() => notify("Marketplace Pass", "已打开订阅详情。")}>
                  了解更多
                </Button>
              }
            />
            <CarouselSlide
              index={1}
              badge="新品 · 15 周年"
              title="15 Year Party Supplies 材质包"
              subtitle="为你的世界换上节日粒子、像素蛋糕方块与限定装扮，支持多人联机同步。"
              tone="gold"
              action={
                <Button variant="gold" size="sm" onPress={() => notify("15 周年材质包", "已加入待下载队列。")}>
                  立即领取
                </Button>
              }
            />
            <CarouselSlide
              index={2}
              badge="REALMS PLUS"
              title="24/7 云端专属多人服务器"
              subtitle="最多支持 10 位好友随时在线联机，自动云端备份防止存档丢失。"
              tone="realms"
              action={
                <Button variant="realms" size="sm" onPress={() => notify("Realms Plus", "已进入 Realms 配置页。")}>
                  免费试用
                </Button>
              }
            />
          </Carousel>
        </Card>

        {/* Cross-brand OreUI Banner Showcase */}
        <View class="flex-row items-center gap-3 flex-wrap">
          <View class="flex-1 min-w-[200px]">
            <Button variant="hero" onPress={() => createOpen.set(true)}>
              PLAY NOW
            </Button>
          </View>
          <View class="flex-1 min-w-[160px]">
            <Button variant="dungeons" onPress={() => notify("Dungeons", "已触发 Dungeons 主题动作。")}>
              DUNGEONS
            </Button>
          </View>
          <View class="flex-1 min-w-[160px]">
            <Button variant="legends" onPress={() => notify("Legends", "已触发 Legends 主题动作。")}>
              LEGENDS
            </Button>
          </View>
          <View class="flex-1 min-w-[160px]">
            <Button variant="gold" onPress={() => notify("Gold", "已打开商店精选。")}>
              MARKETPLACE
            </Button>
          </View>
        </View>

        {/* Create New World Dialog — MC Bedrock 3-zone chrome + gamepad-friendly stacked buttons */}
        <Dialog
          open={createOpen()}
          title="创建新世界"
          size="md"
          description="设置世界名称与默认游戏模式，创建后将立即加入你的本地世界列表。"
          onOpenChange={({ open }) => {
            createOpen.set(open);
            if (!open) nameError.set("");
          }}
          footer={
            <View class="flex-col w-full gap-3">
              <Button variant="primary" size="md" onPress={handleCreate}>
                立即创建
              </Button>
              <Button variant="secondary" size="md" onPress={() => createOpen.set(false)}>
                取消
              </Button>
            </View>
          }
        >
          <View class="flex-col gap-3 w-full">
            <TextField
              label="世界名称"
              placeholder="例如：我的生存世界"
              value={newName()}
              isInvalid={nameError() !== ""}
              errorMessage={nameError() !== "" ? nameError() : undefined}
              onChange={({ value }) => {
                newName.set(value);
                if (value.trim()) nameError.set("");
              }}
            />
            <Select
              value={newMode()}
              open={newModeOpen()}
              accessibilityLabel="默认游戏模式"
              onOpenChange={({ open }) => newModeOpen.set(open)}
              onChange={({ value }) => newMode.set(value)}
            >
              <MenuItem value="生存">生存</MenuItem>
              <MenuItem value="创造">创造</MenuItem>
              <MenuItem value="冒险">冒险</MenuItem>
            </Select>
          </View>
        </Dialog>
      </View>
    </Container>
  );
}

import { Text, View, signal } from "nsh";
import {
  Accordion,
  Avatar,
  Bubble,
  Button,
  Card,
  Container,
  Dialog,
  Divider,
  Drawer,
  EmptyState,
  ListItem,
  Menu,
  MenuItem,
  Navigation,
  Table,
  TableCell,
  TableHeader,
  TableRow,
  Tag,
  Toast,
  Tooltip,
} from "nsh-oreui";

/**
 * Overlays & Navigation Demo — real world-management actions combining
 * Navigation bar, Context Menu, Confirm Dialog (focus trap + Esc), Tooltip,
 * Accordion FAQ, and Server Table.
 */
export function OverlaysNavPage() {
  const dialogOpen = signal(false);
  const achieveOpen = signal(false);
  const promoOpen = signal(false);
  const drawerOpen = signal(false);
  const drawerSide = signal<"right" | "left" | "bottom">("right");
  const bubbleOpen = signal(false);
  const menuOpen = signal(false);
  const tipOpen = signal(false);
  const lastAction = signal("无");
  const acc1 = signal(true);
  const acc2 = signal(false);
  const accEmpty = signal(true);
  const toastOpen = signal(false);
  const toastDesc = signal("");

  const runAction = (name: string) => {
    lastAction.set(name);
    menuOpen.set(false);
    toastDesc.set(`已执行世界操作：${name}`);
    toastOpen.set(true);
  };

  return (
    <Container variant="surface" padding={20} bordered={false}>
      <View class="flex-col gap-5 w-full max-w-[1120px] self-center">
        <Toast
          tone="info"
          title="操作记录"
          description={toastDesc()}
          open={toastOpen()}
          onDismiss={() => toastOpen.set(false)}
        />

        {/* Embedded Sub-Navigation Demo */}
        <Card title="子页面导航栏（Navigation）">
          <Navigation
            title="世界管理中心"
            leading={<Button variant="secondary" size="sm" onPress={() => runAction("返回上级")}>← 返回</Button>}
            trailing={<Tag tone="primary" label="在线" />}
          >
            <Tag tone="neutral" label="v1.21" />
          </Navigation>
        </Card>

        {/* Dialog + Menu + Tooltip Action Flow */}
        <Card title="弹窗（Focus Trap + Esc）、上下文菜单与提示">
          <View class="flex-row items-center gap-3 flex-wrap">
            <Tag tone="info" label={`最近操作: ${lastAction()}`} />
          </View>
          <View class="flex-row items-center gap-3 flex-wrap">
            <Button variant="danger" size="md" onPress={() => dialogOpen.set(true)}>
              删除世界...
            </Button>

            <Button variant="secondary" size="md" onPress={() => achieveOpen.set(true)}>
              成就详情弹窗
            </Button>

            <Button variant="primary" size="md" onPress={() => promoOpen.set(true)}>
              宣传弹窗 (无顶栏)
            </Button>

            <Button
              variant="realms"
              size="md"
              onPress={() => {
                drawerSide.set("right");
                drawerOpen.set(true);
              }}
            >
              好友抽屉 (3 在线)
            </Button>

            <Button
              variant="neutral"
              size="md"
              onPress={() => {
                drawerSide.set("left");
                drawerOpen.set(true);
              }}
            >
              左侧抽屉
            </Button>

            <Menu
              open={menuOpen()}
              accessibilityLabel="世界操作菜单"
              trigger={
                <Button variant="secondary" size="md" onPress={() => menuOpen.set(!menuOpen())}>
                  更多操作 ▾
                </Button>
              }
            >
              <MenuItem value="复制世界" isActive={lastAction() === "复制世界"} onSelect={({ value }) => runAction(value)}>
                复制世界
              </MenuItem>
              <MenuItem value="导出 .mcworld" isActive={lastAction() === "导出 .mcworld"} onSelect={({ value }) => runAction(value)}>
                导出 (.mcworld)
              </MenuItem>
              <MenuItem value="归档" isDisabled={true}>
                归档（禁用）
              </MenuItem>
            </Menu>

            <Tooltip content="桌面端悬停/聚焦自动悬浮显示；也可受控开关">
              <Button variant="neutral" size="md" onPress={() => tipOpen.set(!tipOpen())}>
                悬停查看提示
              </Button>
            </Tooltip>

            <Bubble
              open={bubbleOpen()}
              title="引导气泡（Bubble / Popover）"
              onOpenChange={({ open }) => bubbleOpen.set(open)}
              trigger={
                <Button variant="secondary" size="md" onPress={() => bubbleOpen.set(!bubbleOpen())}>
                  打开引导气泡
                </Button>
              }
              footer={
                <Button
                  variant="primary"
                  size="sm"
                  onPress={() => {
                    bubbleOpen.set(false);
                    runAction("已确认引导气泡");
                  }}
                >
                  知道了
                </Button>
              }
            >
              <Text class="text-white text-[13px]">
                官方 Bedrock 1.27 富内容交互气泡：4px 像素内框 + 独立标题与底部动作区，按 Esc 或点击外部可关闭。
              </Text>
              <View class="flex-row items-center gap-2">
                <Tag tone="primary" label="nsh_base::popover" />
                <Tag tone="info" label="4px 像素内框" />
              </View>
            </Bubble>
          </View>
        </Card>

        {/* Accordion & Server Table */}
        <Card title="手风琴面板（MC 基岩版样式）与服务器列表">
          <Accordion
            title="已拥有"
            count="1"
            expanded={acc1()}
            onExpandedChange={({ expanded }) => acc1.set(expanded)}
          >
            <ListItem
              title="15 Year Party Supplies"
              description="资源包 · 已就绪"
              leading={<Avatar name="15 Year Party" initials="15" size="md" status="party" />}
              additionalAction={
                <Button variant="ghost" size="sm" onPress={() => runAction("已激活 15 Year Party Supplies")}>
                  激活
                </Button>
              }
              onPress={() => runAction("查看 15 Year Party Supplies 详情")}
            />
          </Accordion>

          <Accordion
            title="Marketplace Pass"
            count="100+"
            expanded={acc2()}
            onExpandedChange={({ expanded }) => acc2.set(expanded)}
          >
            包含 100+ 精选世界、皮肤与材质包，订阅后可一键激活使用。
          </Accordion>

          <Accordion
            title="好友邀请（EmptyState 示例）"
            count="0"
            expanded={accEmpty()}
            onExpandedChange={({ expanded }) => accEmpty.set(expanded)}
          >
            <EmptyState
              compact={true}
              title="暂无待处理邀请"
              description="收到好友联机或 Realms 邀请后会显示在这里（对齐官方 PlayerAccordionEmptyPanel）。"
              action={
                <Button variant="secondary" size="sm" onPress={() => drawerOpen.set(true)}>
                  打开好友列表
                </Button>
              }
            />
          </Accordion>

          <Divider />

          <Table accessibilityLabel="联机服务器状态">
            <TableHeader>
              <TableCell header={true}>服务器名称</TableCell>
              <TableCell header={true} width={140} align="center">在线人数</TableCell>
              <TableCell header={true} width={100} align="end">延迟</TableCell>
            </TableHeader>
            <TableRow interactive={true} onPress={() => runAction("已选中 本地基岩版主机")}>
              <TableCell>本地基岩版主机</TableCell>
              <TableCell width={140} align="center"><Tag tone="primary" label="1 / 8" /></TableCell>
              <TableCell width={100} align="end">4 ms</TableCell>
            </TableRow>
            <TableRow interactive={true} onPress={() => runAction("已选中 Realms Plus 专属服")}>
              <TableCell>Realms Plus 专属服</TableCell>
              <TableCell width={140} align="center"><Tag tone="realms" label="5 / 10" /></TableCell>
              <TableCell width={100} align="end">32 ms</TableCell>
            </TableRow>
            <TableRow interactive={true} onPress={() => runAction("已选中 官方精选服务器")}>
              <TableCell>官方精选服务器</TableCell>
              <TableCell width={140} align="center"><Tag tone="info" label="420 / 1000" /></TableCell>
              <TableCell width={100} align="end">48 ms</TableCell>
            </TableRow>
          </Table>
        </Card>

        {/* Friends / Social Slide-Over Drawer */}
        <Drawer
          open={drawerOpen()}
          side={drawerSide()}
          title={drawerSide() === "left" ? "左侧导航抽屉" : "好友与联机状态"}
          onOpenChange={({ open }) => drawerOpen.set(open)}
          footer={
            <Button variant="secondary" size="sm" onPress={() => drawerOpen.set(false)}>
              关闭抽屉
            </Button>
          }
        >
          <ListItem
            title="Alex_Builder"
            description="正在游玩：樱花山谷 (Realms)"
            leading={<Avatar name="Alex" initials="AL" size="md" status="online" />}
            additionalAction={
              <Button variant="primary" size="sm" onPress={() => { drawerOpen.set(false); runAction("加入 Alex_Builder"); }}>
                加入
              </Button>
            }
            onPress={() => runAction("查看 Alex_Builder 档案")}
          />
          <ListItem
            title="Steve_Redstone"
            description="小队中 · 正在准备红石实验室"
            leading={<Avatar name="Steve" initials="ST" size="md" status="party" />}
            onPress={() => runAction("查看 Steve_Redstone 档案")}
          />
          <ListItem
            title="Noor_Explorer"
            description="离开 · 12 分钟前活跃"
            leading={<Avatar name="Noor" initials="NO" size="md" status="away" />}
            onPress={() => runAction("查看 Noor_Explorer 档案")}
          />
        </Drawer>

        {/* 1. Confirm Delete Dialog — official Bedrock 3-zone chrome + alertDialog role + stacked gamepad buttons */}
        <Dialog
          open={dialogOpen()}
          title="确认删除世界？"
          role="alertDialog"
          description="此操作将永久移除本地存档与备份文件，无法撤销。按 Esc 键可取消并自动恢复按钮焦点。"
          onOpenChange={({ open }) => dialogOpen.set(open)}
          footer={
            <View class="flex-col w-full gap-3">
              <Button
                variant="danger"
                size="md"
                onPress={() => {
                  dialogOpen.set(false);
                  runAction("已确认删除");
                }}
              >
                确认删除
              </Button>
              <Button variant="secondary" size="md" onPress={() => dialogOpen.set(false)}>
                取消
              </Button>
            </View>
          }
        />

        {/* 2. Achievement Detail Dialog — start-aligned header with leading badge + sunken split metadata footer */}
        <Dialog
          open={achieveOpen()}
          title="已锁定"
          headerAlign="start"
          size="lg"
          leading={<Tag tone="neutral" label="LOCK" />}
          footerLayout="split"
          onOpenChange={({ open }) => achieveOpen.set(open)}
          footer={
            <View class="flex-row items-center justify-between w-full">
              <Text class="text-[#d0d1d4] text-[14px]">玩家分数</Text>
              <Tag tone="gold" label="G 10" />
            </View>
          }
        >
          <View class="flex-col items-center gap-3 w-full">
            <Avatar name="出击时间到" initials="⚔" size="lg" />
            <Text class="text-white text-[20px] font-bold">出击时间到！</Text>
            <Text class="text-[#d0d1d4] text-[15px]">使用木板和木棍制作剑。</Text>
            <View class="w-full pt-2">
              <Button
                variant="primary"
                size="md"
                onPress={() => {
                  achieveOpen.set(false);
                  runAction("已设为进行中成就");
                }}
              >
                设为进行中
              </Button>
            </View>
          </View>
        </Dialog>

        {/* 3. Headerless Promo Dialog — recessed OreUI bevel frame + centered CTA */}
        <Dialog
          open={promoOpen()}
          size="lg"
          accessibilityLabel="Marketplace Pass 订阅现已推出"
          onOpenChange={({ open }) => promoOpen.set(open)}
        >
          <View class="flex-col items-center gap-4 w-full py-2">
            <Text class="text-white text-[20px] font-bold">Marketplace Pass 订阅现已推出！</Text>
            <Text class="text-[#d0d1d4] text-[15px]">
              Marketplace Pass 提供了每月更新的优质内容的访问权限，涵盖 150+ 精选世界与皮肤包。
            </Text>
            <View class="w-full max-w-[320px] pt-1">
              <Button
                variant="primary"
                size="md"
                onPress={() => {
                  promoOpen.set(false);
                  runAction("已查看 Marketplace Pass 详情");
                }}
              >
                了解更多
              </Button>
            </View>
          </View>
        </Dialog>
      </View>
    </Container>
  );
}

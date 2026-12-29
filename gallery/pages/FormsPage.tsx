import { Text, View, signal } from "nsh";
import {
  Button,
  Card,
  Checkbox,
  CodeInput,
  Container,
  Divider,
  MenuItem,
  ProgressBar,
  Radio,
  RadioGroup,
  SegmentedControl,
  SegmentedControlItem,
  Select,
  Slider,
  Stepper,
  Switch,
  Tag,
  TextArea,
  TextField,
  TextFieldWithButton,
  Toast,
} from "nsh-oreui";

export interface FormsPageProps {
  worldName?: string;
}

/**
 * World Settings Demo — composes all form controls into a cohesive, live-validated
 * Minecraft Bedrock Settings screen with derived memory load & Save/Reset feedback.
 */
export function FormsPage(props: FormsPageProps) {
  const worldName = signal(props.worldName || "新世界");
  const seed = signal("8675309");
  const notes = signal("出生点在平原村庄旁，西北方向有废弃传送门。");

  const accessScope = signal("friends");
  const multiplayer = signal(true);
  const autosave = signal(true);
  const updates = signal(true);
  const cheats = signal(false);

  const modeOpen = signal(false);
  const mode = signal("survival");
  const diffOpen = signal(false);
  const diff = signal("normal");
  const channel = signal("realms");

  const volume = signal(70);
  const renderDist = signal(16);
  const maxPlayers = signal(8);
  const simDist = signal(6);
  const inviteCode = signal("MC2026");

  const toastOpen = signal(false);
  const toastMsg = signal("");
  const isNameInvalid = () => worldName().trim().length === 0;

  // Derived estimated chunk memory load from Render Distance (4..32 chunks)
  const memLoadPct = () => Math.min(100, Math.round(((renderDist() - 4) / 28) * 85 + 15));

  const saveSettings = () => {
    if (isNameInvalid()) {
      toastMsg.set("世界名称不能为空，请补充后再保存。");
      toastOpen.set(true);
      return;
    }
    toastMsg.set(`已保存「${worldName()}」设置（渲染 ${renderDist()} 区块 · 访问：${accessScope()}）。`);
    toastOpen.set(true);
  };

  const resetDefaults = () => {
    worldName.set("新世界");
    seed.set("8675309");
    accessScope.set("friends");
    multiplayer.set(true);
    autosave.set(true);
    updates.set(true);
    cheats.set(false);
    mode.set("survival");
    diff.set("normal");
    channel.set("realms");
    volume.set(70);
    renderDist.set(16);
    maxPlayers.set(8);
    simDist.set(6);
    toastMsg.set("已恢复全部默认设置。");
    toastOpen.set(true);
  };

  return (
    <Container variant="surface" padding={20} bordered={false}>
      <View class="flex-col gap-5 w-full max-w-[1120px] self-center">
        <Toast
          tone={isNameInvalid() ? "danger" : "success"}
          title={isNameInvalid() ? "校验失败" : "设置已更新"}
          description={toastMsg()}
          open={toastOpen()}
          onDismiss={() => toastOpen.set(false)}
        />

        {/* Header bar */}
        <View class="flex-row items-center justify-between flex-wrap gap-3">
          <View class="flex-row items-center gap-3">
            <Text class="text-white text-[20px] font-bold">世界设置</Text>
            <Tag tone="primary" label={worldName() || "未命名"} />
            {cheats() ? <Tag tone="warning" label="已启用作弊" /> : <Tag tone="neutral" label="可获得成就" />}
          </View>
          <View class="flex-row items-center gap-3">
            <Button variant="secondary" size="md" onPress={resetDefaults}>
              恢复默认
            </Button>
            <Button variant="primary" size="md" onPress={saveSettings}>
              保存设置
            </Button>
          </View>
        </View>

        {/* 2-Column Responsive Bedrock Settings Layout */}
        <View class="flex-row items-start gap-5 flex-wrap">
          {/* Left Column: Access, Rules, Metadata */}
          <View class="flex-1 min-w-[340px] flex-col gap-5">
            <Card title="多人游戏与访问权限">
              <SegmentedControl
                title="玩家访问"
                description="控制哪些玩家可以加入此世界"
                activeDescription={
                  accessScope() === "invited"
                    ? "仅受邀玩家可加入此世界"
                    : accessScope() === "friends"
                      ? "仅你的好友可加入此世界"
                      : "你的好友及其好友均可加入此世界"
                }
                value={accessScope()}
                maxWidth={680}
                accessibilityLabel="玩家访问"
                onChange={({ value }) => accessScope.set(value)}
              >
                <SegmentedControlItem value="invited">受邀玩家</SegmentedControlItem>
                <SegmentedControlItem value="friends">好友</SegmentedControlItem>
                <SegmentedControlItem value="fof">好友的好友</SegmentedControlItem>
              </SegmentedControl>

              <Divider />

              <View class="flex-row items-start justify-between gap-4 flex-wrap">
                <Switch
                  checked={multiplayer()}
                  isInvalid={!multiplayer() && channel() === "realms"}
                  errorMessage="Realms 同步需要开启「多人游戏」"
                  onChange={({ checked }) => multiplayer.set(checked)}
                >
                  多人游戏
                </Switch>
                <Switch checked={autosave()} onChange={({ checked }) => autosave.set(checked)}>
                  自动保存
                </Switch>
              </View>

              <View class="flex-row items-center justify-between gap-4 flex-wrap">
                <Checkbox checked={updates()} onChange={({ checked }) => updates.set(checked)}>
                  接收更新通知
                </Checkbox>
                <Checkbox checked={cheats()} onChange={({ checked }) => cheats.set(checked)}>
                  允许作弊
                </Checkbox>
              </View>
            </Card>

            <Card title="世界基础信息">
              <TextField
                label="世界名称"
                placeholder="输入世界名称"
                isRequired={true}
                clearable={true}
                value={worldName()}
                isInvalid={isNameInvalid()}
                errorMessage={isNameInvalid() ? "世界名称不能为空。" : undefined}
                onChange={({ value }) => worldName.set(value)}
              />
              <TextFieldWithButton
                label="世界种子（TextFieldWithButton）"
                description="与右侧按钮共享 2px 接缝拼接；点击「随机种子」立即生成新种子"
                clearable={true}
                value={seed()}
                buttonLabel="随机种子"
                buttonVariant="secondary"
                onChange={({ value }) => seed.set(value)}
                onAction={() => {
                  const next = String(Math.floor(1000000 + Math.random() * 8999999));
                  seed.set(next);
                  toastMsg.set(`已生成新世界种子：${next}`);
                  toastOpen.set(true);
                }}
              />
              <TextArea
                label="世界备注"
                description="支持原生多行 IME、光标与选区"
                value={notes()}
                rows={3}
                placeholder="记录坐标或建筑计划..."
                accessibilityLabel="世界备注"
                onChange={({ value }) => notes.set(value)}
              />
            </Card>
          </View>

          {/* Right Column: Rules, Channel, Audio & Video */}
          <View class="flex-1 min-w-[340px] flex-col gap-5">
            <Card title="游戏规则与频道">
              <View class="flex-col gap-3">
                <Select
                  value={mode()}
                  open={modeOpen()}
                  accessibilityLabel="游戏模式"
                  onOpenChange={({ open }) => modeOpen.set(open)}
                  onChange={({ value }) => mode.set(value)}
                >
                  <MenuItem value="survival">survival</MenuItem>
                  <MenuItem value="creative">creative</MenuItem>
                  <MenuItem value="adventure">adventure</MenuItem>
                </Select>

                <Select
                  value={diff()}
                  open={diffOpen()}
                  accessibilityLabel="难度"
                  onOpenChange={({ open }) => diffOpen.set(open)}
                  onChange={({ value }) => diff.set(value)}
                >
                  <MenuItem value="peaceful">peaceful</MenuItem>
                  <MenuItem value="normal">normal</MenuItem>
                  <MenuItem value="hard">hard</MenuItem>
                </Select>
              </View>

              <Divider />

              <RadioGroup
                value={channel()}
                isInvalid={!multiplayer() && channel() === "realms"}
                errorMessage="当前已关闭多人游戏，无法使用 Realms 同步频道。"
                accessibilityLabel="特性频道"
                onChange={({ value }) => channel.set(value)}
              >
                <Radio value="experimental" variant="primary" description="提前体验测试版红石与生物群系特性">
                  实验性玩法
                </Radio>
                <Radio value="education" variant="primary" description="开启化学合成桌与课堂工具">
                  教育版特性
                </Radio>
                <Radio value="realms" variant="primary" description="自动与 Realms 云端存档保持同步">
                  Realms 同步
                </Radio>
                <Radio value="shop" variant="primary" isDisabled={true}>
                  市场扩展（禁用）
                </Radio>
              </RadioGroup>
            </Card>

            <Card title="音频与画面性能">
              <Slider
                min={0}
                max={100}
                step={1}
                value={volume()}
                label="主音量 (%)"
                showValue={true}
                accessibilityLabel="主音量"
                onChange={({ value }) => volume.set(value)}
              />

              <Slider
                min={4}
                max={32}
                step={4}
                segmented={true}
                value={renderDist()}
                label="渲染距离 (区块)"
                showValue={true}
                accessibilityLabel="渲染距离"
                onChange={({ value }) => renderDist.set(value)}
              />

              <Divider />

              <View class="flex-row items-start gap-5 flex-wrap">
                <Stepper
                  label="最大在线人数"
                  description="支持方向键与 Home/End 步进"
                  value={maxPlayers()}
                  min={2}
                  max={30}
                  step={2}
                  unitLabel="人"
                  minValueWidth={96}
                  onChange={({ value }) => maxPlayers.set(value)}
                />
                <Stepper
                  label="模拟距离"
                  description="实体与红石加载半径"
                  value={simDist()}
                  min={4}
                  max={12}
                  step={1}
                  unitLabel="区块"
                  minValueWidth={96}
                  onChange={({ value }) => simDist.set(value)}
                />
              </View>

              <Divider />

              <View class="flex-col gap-2">
                <View class="flex-row items-center justify-between">
                  <Text class="text-[#d0d1d4] text-[13px]">预估显存与区块负载</Text>
                  <Tag
                    tone={memLoadPct() >= 80 ? "danger" : memLoadPct() >= 55 ? "warning" : "primary"}
                    label={`${memLoadPct()}%`}
                  />
                </View>
                <ProgressBar value={memLoadPct()} max={100} accessibilityLabel="预估内存负载" />
              </View>
            </Card>

            <Card title="Realms 邀请码（CodeInput）">
              <CodeInput
                label="输入 6 位邀请码"
                description="基于 nsh_base::otp_input，支持键盘自动跳格、退格回退与剪贴板粘贴"
                length={6}
                groups={2}
                mode="alphanumeric"
                value={inviteCode()}
                onChange={({ value }) => inviteCode.set(value)}
                onComplete={({ value }) => {
                  toastMsg.set(`Realms 邀请码已填满：${value}`);
                  toastOpen.set(true);
                }}
              />
              <View class="flex-row items-center gap-2 flex-wrap">
                <Button variant="secondary" size="sm" onPress={() => inviteCode.set("BED999")}>
                  填入示例码
                </Button>
                <Button variant="neutral" size="sm" onPress={() => inviteCode.set("")}>
                  清空
                </Button>
              </View>
            </Card>
          </View>
        </View>
      </View>
    </Container>
  );
}

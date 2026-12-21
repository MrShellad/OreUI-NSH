import { Text, View, signal } from "nsh";
import {
  Button,
  Card,
  Container,
  Divider,
  IconButton,
  Switch,
  Tag,
  ToggleGroup,
  ToggleItem,
} from "nsh-oreui";

/**
 * Action & State Lab — interactive workbench to inspect all 10 OreUI Button variants,
 * sizes (sm/md/lg), IconButtons, and ToggleGroups across live Disabled / Loading toggles.
 */
export function ActionsPage() {
  const pressCount = signal(0);
  const disableAll = signal(false);
  const loadingAll = signal(false);
  const singleMode = signal("survival");
  const multiFlags = signal<string[]>(["bold"]);

  return (
    <Container variant="surface" padding={20} bordered={false}>
      <View class="flex-col gap-5 w-full max-w-[1120px] self-center">
        {/* Interactive State Controller Bar */}
        <Container variant="deep" padding={14}>
          <View class="flex-row items-center justify-between flex-wrap gap-4 w-full">
            <View class="flex-row items-center gap-3">
              <Text class="text-white text-[16px] font-bold">交互状态实验室</Text>
              <Tag tone="primary" label={`累计点击: ${pressCount()}`} />
            </View>
            <View class="flex-row items-center gap-4 flex-wrap">
              <Switch checked={disableAll()} onChange={({ checked }) => disableAll.set(checked)}>
                禁用全部
              </Switch>
              <Switch checked={loadingAll()} onChange={({ checked }) => loadingAll.set(checked)}>
                加载中模拟
              </Switch>
              <Button variant="neutral" size="sm" onPress={() => pressCount.set(0)}>
                归零
              </Button>
            </View>
          </View>
        </Container>

        {/* Brand & Semantic Variants Grid */}
        <Card title="全部 10 种 OreUI 强调色变体（Hero + 9）">
          <View class="flex-row items-start gap-5 flex-wrap">
            <View class="flex-1 min-w-[260px] flex-col gap-3">
              <Button
                variant="hero"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                HERO BUTTON
              </Button>
              <Button
                variant="primary"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                Primary
              </Button>
              <Button
                variant="secondary"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                Secondary
              </Button>
              <Button
                variant="neutral"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                Neutral
              </Button>
              <Button
                variant="danger"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                Danger
              </Button>
            </View>

            <View class="flex-1 min-w-[260px] flex-col gap-3">
              <Button
                variant="legends"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                Legends
              </Button>
              <Button
                variant="dungeons"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                Dungeons
              </Button>
              <Button
                variant="gold"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                Gold
              </Button>
              <Button
                variant="realms"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                Realms
              </Button>
              <Button
                variant="ghost"
                isDisabled={disableAll()}
                isLoading={loadingAll()}
                onPress={() => pressCount.set(pressCount() + 1)}
              >
                Ghost
              </Button>
            </View>
          </View>
        </Card>

        {/* Sizes, Slots & IconButtons */}
        <Card title="尺寸梯度（sm / md / lg）、前后置插槽与图标按钮">
          <View class="flex-row items-center gap-3 flex-wrap">
            <Button variant="primary" size="sm" isDisabled={disableAll()} isLoading={loadingAll()} onPress={() => pressCount.set(pressCount() + 1)}>
              Small (sm)
            </Button>
            <Button variant="primary" size="md" isDisabled={disableAll()} isLoading={loadingAll()} onPress={() => pressCount.set(pressCount() + 1)}>
              Medium (md)
            </Button>
            <Button variant="primary" size="lg" isDisabled={disableAll()} isLoading={loadingAll()} onPress={() => pressCount.set(pressCount() + 1)}>
              Large (lg)
            </Button>
            <Button
              variant="secondary"
              size="md"
              isDisabled={disableAll()}
              prefix={<Tag tone="primary" label="▶" />}
              suffix={<Tag tone="warning" label="F5" />}
              onPress={() => pressCount.set(pressCount() + 1)}
            >
              启动游戏
            </Button>
          </View>

          <Divider />

          <View class="flex-row items-center gap-3 flex-wrap">
            <IconButton accessibilityLabel="设置" variant="secondary" size="sm" isDisabled={disableAll()} onPress={() => pressCount.set(pressCount() + 1)}>
              ⚙
            </IconButton>
            <IconButton accessibilityLabel="播放" variant="primary" size="md" isDisabled={disableAll()} onPress={() => pressCount.set(pressCount() + 1)}>
              ▶
            </IconButton>
            <IconButton accessibilityLabel="删除" variant="danger" size="lg" isDisabled={disableAll()} onPress={() => pressCount.set(pressCount() + 1)}>
              ✕
            </IconButton>
            <IconButton accessibilityLabel="已锁定" variant="neutral" size="md" isDisabled={true}>
              🔒
            </IconButton>
          </View>
        </Card>

        {/* Toggle Groups */}
        <Card title="切换组（单选 & 多选 Context 联动 + 键盘方向键游走）">
          <View class="flex-col gap-3">
            <View class="flex-row items-center gap-3 flex-wrap">
              <Text class="text-[#d0d1d4] text-[13px]">游戏模式：</Text>
              <ToggleGroup
                mode="single"
                value={[singleMode()]}
                isDisabled={disableAll()}
                accessibilityLabel="游戏模式"
                onChange={({ value }) => {
                  if (value.length > 0) singleMode.set(value[0]);
                }}
              >
                <ToggleItem value="survival">Survival</ToggleItem>
                <ToggleItem value="creative">Creative</ToggleItem>
                <ToggleItem value="adventure">Adventure</ToggleItem>
              </ToggleGroup>
            </View>

            <Divider />

            <View class="flex-row items-center gap-3 flex-wrap">
              <Text class="text-[#d0d1d4] text-[13px]">文本样式：</Text>
              <ToggleGroup
                mode="multiple"
                value={multiFlags()}
                isDisabled={disableAll()}
                accessibilityLabel="文本格式"
                onChange={({ value }) => multiFlags.set(value)}
              >
                <ToggleItem value="bold">Bold</ToggleItem>
                <ToggleItem value="italic">Italic</ToggleItem>
                <ToggleItem value="underline">Underline</ToggleItem>
              </ToggleGroup>
            </View>
          </View>
        </Card>
      </View>
    </Container>
  );
}

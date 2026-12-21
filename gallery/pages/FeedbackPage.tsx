import { Text, View, signal } from "nsh";
import {
  Avatar,
  Badge,
  Button,
  Card,
  Container,
  DescriptionList,
  Divider,
  IconButton,
  ProgressBar,
  ProgressRing,
  Rating,
  Skeleton,
  Spinner,
  StatItem,
  Tag,
  Toast,
} from "nsh-oreui";

/**
 * Feedback & Sync Demo — simulates resource pack downloads, progress indicators,
 * loading spinners, semantic Toast notifications, and Tag tones.
 */
export function FeedbackPage() {
  const progress = signal(59);
  const syncing = signal(true);
  const userRating = signal(4);
  const unreadCount = signal(5);
  const skeletonLoading = signal(true);
  const showInfo = signal(true);
  const showSuccess = signal(true);
  const showWarn = signal(true);
  const showDanger = signal(true);

  const stepProgress = (delta: number) => {
    const next = Math.max(0, Math.min(100, progress() + delta));
    progress.set(next);
    if (next >= 100) {
      syncing.set(false);
      showSuccess.set(true);
    }
  };

  return (
    <Container variant="surface" padding={20} bordered={false}>
      <View class="flex-col gap-5 w-full max-w-[1120px] self-center">
        {/* Interactive Download & Progress Simulator */}
        <Card title="资源包同步模拟（ProgressBar / ProgressRing / Spinner）">
          <View class="flex-row items-center justify-between flex-wrap gap-3">
            <View class="flex-row items-center gap-3">
              {syncing() ? (
                <Spinner size={24} accessibilityLabel="同步中" />
              ) : (
                <Tag tone="success" label="已就绪" />
              )}
              <Text class="text-white text-[15px] font-bold">
                {progress() >= 100 ? "资源包下载完成" : `正在下载材质包… ${progress()}%`}
              </Text>
            </View>
            <View class="flex-row items-center gap-2 shrink-0">
              <Button variant="secondary" size="sm" onPress={() => stepProgress(-15)}>
                -15%
              </Button>
              <Button variant="primary" size="sm" onPress={() => stepProgress(15)}>
                +15%
              </Button>
              <Button
                variant="neutral"
                size="sm"
                onPress={() => {
                  progress.set(0);
                  syncing.set(true);
                }}
              >
                重置
              </Button>
            </View>
          </View>

          <ProgressBar value={progress()} max={100} accessibilityLabel="下载进度" />

          <Divider />

          <View class="flex-row items-center gap-6 flex-wrap">
            <ProgressRing
              value={progress()}
              max={100}
              size={52}
              accessibilityLabel="同步圆环"
              terminalFallback={<Tag tone="info" label={`Sync ${progress()}%`} />}
            />
            <View class="flex-col gap-1">
              <Text class="text-white text-[14px] font-bold">Vanilla RTX Texture Pack</Text>
              <Text class="text-[#b1b2b5] text-[13px]">12.4 MB · 校验 CRC32 中</Text>
            </View>
          </View>
        </Card>

        {/* Interactive Rating & Structured DescriptionList / StatItem */}
        <Card title="像素星级评分与元数据统计（Rating / DescriptionList / StatItem）">
          <View class="flex-row items-center justify-between flex-wrap gap-4">
            <Rating
              label="为当前材质包体验打分（点击星级交互）"
              value={userRating()}
              showValue={true}
              count={128 + (userRating() > 0 ? 1 : 0)}
              size="md"
              onChange={({ value }) => userRating.set(value)}
            />
            <Tag tone="primary" label={`当前评分: ${userRating()}.0 ★`} />
          </View>

          <Divider />

          <DescriptionList title="世界与玩家统计摘要">
            <StatItem label="世界大小" value="12.4 MB" />
            <StatItem label="玩家分数" value="G 10" striped={true} highlight={true} />
            <StatItem label="上次游玩" description="自动云端同步" value="2026/12/21" />
            <StatItem
              label="社区综合评分"
              striped={true}
              divider={false}
              trailing={<Rating value={4.5} isReadOnly={true} showValue={true} count={128} size="sm" />}
            />
          </DescriptionList>
        </Card>

        {/* Notification Badges & Pixel Skeleton Showcase */}
        <Card title="角标与像素骨架屏（Badge / Skeleton）">
          <View class="flex-row items-center justify-between flex-wrap gap-4">
            <View class="flex-row items-center gap-5 flex-wrap">
              <Badge count={unreadCount()} maxCount={99} tone="danger" accessibilityLabel="未读邀请数">
                <Avatar name="Alex" initials="AL" size="md" status="online" />
              </Badge>
              <Badge dot={unreadCount() > 0} tone="danger" accessibilityLabel="系统提醒">
                <IconButton variant="secondary" size="md" accessibilityLabel="通知中心" onPress={() => unreadCount.set(0)}>
                  🔔
                </IconButton>
              </Badge>
              <Badge count={unreadCount()} maxCount={99} showZero={true} tone="primary" />
              <Badge count={128} maxCount={99} tone="danger" />
              <Badge label="NEW" tone="realms" />
              <Badge dot={true} tone="warning" />
            </View>
            <View class="flex-row items-center gap-2 shrink-0">
              <Button variant="secondary" size="sm" onPress={() => unreadCount.set(Math.max(0, unreadCount() - 1))}>
                -1
              </Button>
              <Button variant="primary" size="sm" onPress={() => unreadCount.set(unreadCount() + 1)}>
                +1
              </Button>
              <Button variant="neutral" size="sm" onPress={() => unreadCount.set(unreadCount() + 100)}>
                +100
              </Button>
              <Button variant="neutral" size="sm" onPress={() => unreadCount.set(0)}>
                清零
              </Button>
            </View>
          </View>

          <Divider />

          <View class="flex-col gap-3 w-full">
            <View class="flex-row items-center justify-between gap-3">
              <Text class="text-[#d0d1d4] text-[14px]">
                像素步进骨架屏（自动遵循 ReducedMotion 降至静态显示）
              </Text>
              <Button
                variant="secondary"
                size="sm"
                minWidth={132}
                onPress={() => skeletonLoading.set(!skeletonLoading())}
              >
                {skeletonLoading() ? "模拟加载完成" : "重放骨架加载"}
              </Button>
            </View>

            {skeletonLoading() ? (
              <View class="flex-row items-start gap-4 w-full">
                <Skeleton variant="avatar" />
                <View class="flex-1 flex-col gap-2">
                  <Skeleton variant="text" lines={2} />
                  <Skeleton variant="rect" height={56} />
                </View>
              </View>
            ) : (
              <View class="flex-row items-start gap-4 w-full p-3 bg-[#313233] border-2 border-[#1e1e1f]">
                <Avatar name="Steve" initials="ST" size="md" status="online" />
                <View class="flex-1 flex-col gap-1">
                  <Text class="text-white text-[15px] font-bold">Cherry Blossom Survival</Text>
                  <Text class="text-[#b1b2b5] text-[13px]">
                    12.4 MB · 樱花林出生点种子已就绪，点击即可进入世界。
                  </Text>
                </View>
              </View>
            )}
          </View>
        </Card>

        {/* Semantic Tags Showcase */}
        <Card title="状态标签矩阵（Tag Tones & Outlined）">
          <View class="flex-row flex-wrap items-center gap-2">
            <Tag tone="neutral" label="Neutral" />
            <Tag tone="primary" label="Primary" />
            <Tag tone="success" label="Success" />
            <Tag tone="info" label="Informative" />
            <Tag tone="warning" label="Notice" />
            <Tag tone="danger" label="Danger" />
            <Tag tone="realms" label="Realms" />
            <Tag tone="primary" outlined={true} label="Outlined" />
          </View>
        </Card>

        {/* Toast Notifications */}
        <Card title="系统通知（Toast — 全部 4 种语义色调）">
          <Toast
            tone="info"
            title="发现新资源包"
            description="加入此服务器前需要下载 12.4 MB 材质包。"
            open={showInfo()}
            onDismiss={() => showInfo.set(false)}
          />
          <Toast
            tone="success"
            title="世界已保存"
            description="所有区块数据已安全写入磁盘。"
            open={showSuccess()}
            onDismiss={() => showSuccess.set(false)}
          />
          <Toast
            tone="warning"
            title="磁盘空间不足"
            description="剩余可用空间不足 500 MB，建议清理旧备份。"
            open={showWarn()}
            onDismiss={() => showWarn.set(false)}
          />
          <Toast
            tone="danger"
            title="连接已断开"
            description="无法连接到 Realms 远程主机，请稍后重试。"
            open={showDanger()}
            onDismiss={() => showDanger.set(false)}
          />
          <Button
            variant="secondary"
            size="md"
            onPress={() => {
              showInfo.set(true);
              showSuccess.set(true);
              showWarn.set(true);
              showDanger.set(true);
            }}
          >
            恢复全部通知
          </Button>
        </Card>
      </View>
    </Container>
  );
}

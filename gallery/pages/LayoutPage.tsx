import { View } from "nsh";
import {
  Button,
  Card,
  Container,
  Divider,
  ScrollArea,
  Tag,
} from "nsh-oreui";

export function LayoutPage() {
  return (
    <Container variant="surface" padding={16}>
      <Card title="Container Elevations (Surface / Raised / Sunken / Deep)">
        <Container variant="surface" padding={12}>
          <Tag tone="neutral" label="Container: surface" />
        </Container>
        <Container variant="raised" padding={12}>
          <Tag tone="primary" label="Container: raised" />
        </Container>
        <Container variant="sunken" padding={12}>
          <Tag tone="info" label="Container: sunken" />
        </Container>
        <Container variant="deep" padding={12}>
          <Tag tone="realms" label="Container: deep" />
        </Container>
      </Card>

      <Card
        title="Card with Footer Slot"
        footer={<Button variant="primary" size="sm">Confirm</Button>}
      >
        <Tag tone="info" label="Body Slot" />
        <Divider orientation="horizontal" />
        <Tag tone="warning" label="Below Horizontal Divider" />
      </Card>

      <Card title="Tag Tones & Outlined Mode">
        <View class="flex-row flex-wrap items-center gap-2">
          <Tag tone="neutral" label="Neutral" />
          <Tag tone="primary" label="Primary" />
          <Tag tone="success" label="Success" />
          <Tag tone="info" label="Informative" />
          <Tag tone="warning" label="Notice" />
          <Tag tone="danger" label="Danger" />
          <Tag tone="realms" label="Realms" />
          <Tag tone="primary" outlined={true} label="Outlined Primary" />
        </View>
      </Card>

      <Card title="ScrollArea (Native Scroll Physics Preserved)">
        <ScrollArea maxHeight={140} bordered={true} accessibilityLabel="Chunk Log">
          <Tag tone="neutral" label="Chunk (0, 0) loaded" />
          <Tag tone="neutral" label="Chunk (0, 1) loaded" />
          <Tag tone="neutral" label="Chunk (1, 0) loaded" />
          <Tag tone="neutral" label="Chunk (1, 1) loaded" />
          <Tag tone="neutral" label="Chunk (2, 0) loaded" />
          <Tag tone="neutral" label="Chunk (2, 1) loaded" />
          <Tag tone="primary" label="Native scroll inertia & bounce untouched" />
        </ScrollArea>
      </Card>
    </Container>
  );
}

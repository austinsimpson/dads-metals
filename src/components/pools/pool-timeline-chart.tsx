import {
  CartesianGrid,
  Line,
  LineChart,
  XAxis,
  YAxis,
} from "recharts";

import type { ChartConfig } from "@/components/ui/chart";
import {
  ChartContainer,
  ChartTooltip,
  ChartTooltipContent,
} from "@/components/ui/chart";
import { useAssets } from "@/hooks/use-assets";
import { useMetals } from "@/hooks/use-metals";
import { usePoolSnapshot } from "@/hooks/use-pools";

type MetalPoolSnapshot = {
  date: string;
  assets: { asset_id: string; quantity: number }[];
};

type PoolTimelineChartProps = {
  poolId: string;
};

const chartColors = [
  "var(--chart-1)",
  "var(--chart-2)",
  "var(--chart-3)",
  "var(--chart-4)",
  "var(--chart-5)",
];

function PoolTimelineChart({ poolId }: PoolTimelineChartProps) {
  const { data: snapshots = [] } = usePoolSnapshot(poolId);
  const { data: assets = [] } = useAssets();
  const { data: metals = [] } = useMetals();

  const assetMap = new Map(assets.map((asset) => [asset.id, asset]));
  const metalMap = new Map(metals.map((metal) => [metal.id, metal]));

  const assetIds = Array.from(
    new Set(
      (snapshots as MetalPoolSnapshot[]).flatMap((snapshot) =>
        snapshot.assets.map((asset) => asset.asset_id),
      ),
    ),
  );

  const chartConfig = assetIds.reduce<ChartConfig>((accumulator, assetId, index) => {
    const asset = assetMap.get(assetId);
    const metalName = asset ? metalMap.get(asset.metal_id)?.name : undefined;
    const label = asset
      ? metalName
        ? `${metalName} ${asset.name}`
        : asset.name
      : "Unknown asset";

    accumulator[assetId] = {
      label,
      color: chartColors[index % chartColors.length],
    };

    return accumulator;
  }, {});

  const timelineData = (snapshots as MetalPoolSnapshot[]).map((snapshot) => {
    const row: Record<string, number | string> = {
      date: new Date(snapshot.date).toLocaleDateString(undefined, {
        month: "short",
        day: "numeric",
        year: "numeric",
      }),
    };

    snapshot.assets.forEach((asset) => {
      row[asset.asset_id] = asset.quantity;
    });

    return row;
  });

  return (
    <div className="rounded-2xl border border-border bg-card p-6">
      <div className="space-y-1">
        <p className="text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
          Pool timeline
        </p>
        <h2 className="text-lg font-semibold text-foreground">
          Asset quantities over time
        </h2>
      </div>
      {timelineData.length ? (
        <ChartContainer
          className="mt-6 aspect-auto h-[320px] w-full"
          config={chartConfig}
        >
          <LineChart data={timelineData} margin={{ left: 12, right: 12 }}>
            <CartesianGrid strokeDasharray="3 3" vertical={false} />
            <XAxis dataKey="date" tickLine={false} axisLine={false} />
            <YAxis
              tickLine={false}
              axisLine={false}
              tickFormatter={(value) => value.toLocaleString()}
            />
            <ChartTooltip content={<ChartTooltipContent indicator="line" />} />
            {assetIds.map((assetId) => (
              <Line
                key={assetId}
                dataKey={assetId}
                type="monotone"
                stroke={`var(--color-${assetId})`}
                fill={`var(--color-${assetId})`}
                strokeWidth={2}
                dot={false}
                isAnimationActive={false}
              />
            ))}
          </LineChart>
        </ChartContainer>
      ) : (
        <div className="mt-6 flex h-[320px] items-center justify-center rounded-lg border border-dashed border-border text-sm text-muted-foreground">
          Add transactions to see the timeline.
        </div>
      )}
    </div>
  );
}

export default PoolTimelineChart;

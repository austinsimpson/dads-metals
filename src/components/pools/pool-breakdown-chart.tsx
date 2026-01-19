import { Cell, Pie, PieChart } from "recharts";

import type { ChartConfig } from "@/components/ui/chart";
import {
  ChartContainer,
  ChartLegend,
  ChartLegendContent,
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

type PoolBreakdownChartProps = {
  poolId: string;
};

const chartColors = [
  "var(--chart-1)",
  "var(--chart-2)",
  "var(--chart-3)",
  "var(--chart-4)",
  "var(--chart-5)",
];

function PoolBreakdownChart({ poolId }: PoolBreakdownChartProps) {
  const { data: snapshots = [] } = usePoolSnapshot(poolId);
  const { data: assets = [] } = useAssets();
  const { data: metals = [] } = useMetals();

  const assetMap = new Map(assets.map((asset) => [asset.id, asset]));
  const metalMap = new Map(metals.map((metal) => [metal.id, metal]));

  const latestSnapshot = (snapshots as MetalPoolSnapshot[]).length
    ? (snapshots as MetalPoolSnapshot[])[
        (snapshots as MetalPoolSnapshot[]).length - 1
      ]
    : undefined;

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

  const latestBreakdown = latestSnapshot
    ? latestSnapshot.assets
        .filter((asset) => asset.quantity > 0)
        .map((asset) => ({
          assetId: asset.asset_id,
          name: chartConfig[asset.asset_id]?.label ?? "Unknown asset",
          quantity: asset.quantity,
        }))
    : [];

  return (
    <div className="rounded-2xl border border-border bg-card p-6">
      <div className="space-y-1">
        <p className="text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
          Portfolio mix
        </p>
        <h2 className="text-lg font-semibold text-foreground">
          Latest asset breakdown
        </h2>
      </div>
      {latestBreakdown.length ? (
        <ChartContainer
          className="mt-6 aspect-auto h-[320px] w-full"
          config={chartConfig}
        >
          <PieChart>
            <Pie data={latestBreakdown} dataKey="quantity" nameKey="name">
              {latestBreakdown.map((entry) => (
                <Cell
                  key={entry.assetId}
                  fill={`var(--color-${entry.assetId})`}
                />
              ))}
            </Pie>
            <ChartTooltip content={<ChartTooltipContent nameKey="name" />} />
            <ChartLegend content={<ChartLegendContent nameKey="name" />} />
          </PieChart>
        </ChartContainer>
      ) : (
        <div className="mt-6 flex h-[320px] items-center justify-center rounded-lg border border-dashed border-border text-sm text-muted-foreground">
          Add transactions to see the portfolio mix.
        </div>
      )}
    </div>
  );
}

export default PoolBreakdownChart;

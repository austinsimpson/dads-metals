import {
  Bar,
  BarChart,
  CartesianGrid,
  XAxis,
  YAxis,
} from "recharts";

import type { ChartConfig } from "@/components/ui/chart";
import {
  ChartContainer,
  ChartLegend,
  ChartLegendContent,
  ChartTooltip,
  ChartTooltipContent,
} from "@/components/ui/chart";
import { usePoolPriceHistory } from "@/hooks/use-pools";

const chartColors = [
  "var(--chart-1)",
  "var(--chart-2)",
  "var(--chart-3)",
  "var(--chart-4)",
  "var(--chart-5)",
];

const amountFormatter = new Intl.NumberFormat(undefined, {
  style: "currency",
  currency: "USD",
  maximumFractionDigits: 0,
});

const formatValue = (value: number | null) =>
  value === null ? null : value / 100;

const formatAxisValue = (value: number) => amountFormatter.format(value);

const formatTooltipValue = (value: number) => amountFormatter.format(value);

const defaultQuoteServiceId = "kitco";

type PoolPriceHistoryChartProps = {
  poolId: string;
  serviceId?: string;
};

function PoolPriceHistoryChart({
  poolId,
  serviceId = defaultQuoteServiceId,
}: PoolPriceHistoryChartProps) {
  const { data: priceHistory } = usePoolPriceHistory(poolId, serviceId);

  const assets = priceHistory?.assets ?? [];
  const chartConfig = assets.reduce<ChartConfig>((accumulator, assetHistory, index) => {
    accumulator[assetHistory.asset.id] = {
      label: assetHistory.asset.name,
      color: chartColors[index % chartColors.length],
    };

    return accumulator;
  }, {});

  const chartData = assets.length
    ? assets[0].prices.map((pricePoint) => {
      const row: Record<string, number | null | string> = {
        date: new Date(pricePoint.date).toLocaleDateString(undefined, {
          month: "short",
          day: "numeric",
          year: "numeric",
        }),
      };

      assets.forEach((assetHistory) => {
        const match = assetHistory.prices.find(
          (assetPrice) => assetPrice.date === pricePoint.date,
        );
        const rawPrice = match?.price ?? null;
        row[assetHistory.asset.id] = formatValue(rawPrice);
      });

      return row;
    })
    : [];

  return (
    <section className="rounded-2xl border border-border bg-card p-6">
      <div className="space-y-1">
        <p className="text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
          Pool value
        </p>
        <h2 className="text-lg font-semibold text-foreground">
          Asset contributions over time
        </h2>
      </div>
      {chartData.length ? (
        <ChartContainer className="mt-6 aspect-auto h-80 w-full" config={chartConfig}>
          <BarChart data={chartData} margin={{ left: 12, right: 12 }}>
            <CartesianGrid strokeDasharray="3 3" vertical={false} />
            <XAxis dataKey="date" tickLine={false} axisLine={false} />
            <YAxis
              tickLine={false}
              axisLine={false}
              tickFormatter={formatAxisValue}
            />
            <ChartTooltip
              content={
                <ChartTooltipContent
                  className="w-48"
                  indicator="dashed"

                />
              }
            />
            <ChartLegend content={<ChartLegendContent />} />
            {assets.map((assetHistory) => (
              <Bar
                key={assetHistory.asset.id}
                dataKey={assetHistory.asset.id}
                stackId="pool-value"
                fill={`var(--color-${assetHistory.asset.id})`}
                radius={[4, 4, 0, 0]}
                isAnimationActive={false}
              />
            ))}
          </BarChart>
        </ChartContainer>
      ) : (
        <div className="mt-6 flex h-80 items-center justify-center rounded-lg border border-dashed border-border text-sm text-muted-foreground">
          Add quotes and transactions to see the price history.
        </div>
      )}
    </section>
  );
}

export default PoolPriceHistoryChart;

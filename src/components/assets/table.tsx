import type { AssetForm, MetalAsset, WeightUnit } from "@/bindings";
import AssetRow from "@/components/assets/row";
import { useAssets } from "@/hooks/use-assets";
import { useMetals } from "@/hooks/use-metals";

const assetFormLabels: Record<AssetForm, string> = {
  coin: "Coin",
  bar: "Bar",
  round: "Round",
  ingot: "Ingot",
  jewelry: "Jewelry",
  raw: "Raw",
  other: "Other",
};

const weightUnitLabels: Record<WeightUnit, string> = {
  ounce: "Ounce",
  troy_ounce: "Troy ounce",
  gram: "Gram",
  pennyweight: "Pennyweight",
};

function formatWeight(asset: MetalAsset) {
  const unitLabel = weightUnitLabels[asset.weight_unit];
  return `${asset.weight} ${unitLabel}`;
}

function AssetsTable() {
  const { data: assets = [], isLoading } = useAssets();
  const { data: metals = [] } = useMetals();

  const metalMap = new Map(metals.map((metal) => [metal.id, metal]));

  return (
    <section className="rounded-2xl border border-border bg-card p-6">
      <div className="flex items-center justify-between gap-4 border-b border-border pb-4">
        <div>
          <h2 className="text-lg font-semibold text-foreground">All assets</h2>
          <p className="text-sm text-muted-foreground">
            {isLoading
              ? "Loading assets..."
              : `${assets.length} asset${assets.length === 1 ? "" : "s"}`}
          </p>
        </div>
      </div>
      <div className="overflow-x-auto pt-4">
        <table className="w-full border-collapse text-left text-sm">
          <thead className="text-xs uppercase tracking-[0.2em] text-muted-foreground">
            <tr className="border-b border-border">
              <th className="px-2 pb-3 font-semibold">Name</th>
              <th className="px-2 pb-3 font-semibold">Metal</th>
              <th className="px-2 pb-3 font-semibold">Form</th>
              <th className="px-2 pb-3 font-semibold">Weight</th>
              <th className="px-2 pb-3 text-right font-semibold">Purity</th>
              <th className="px-2 pb-3 text-right font-semibold">Edit</th>
            </tr>
          </thead>
          <tbody>
            {assets.map((asset) => (
              <AssetRow
                key={asset.id}
                asset={asset}
                metalName={metalMap.get(asset.metal_id)?.name ?? "—"}
                formLabel={assetFormLabels[asset.form]}
                weightLabel={formatWeight(asset)}
              />
            ))}
            {!isLoading && assets.length === 0 ? (
              <tr>
                <td
                  colSpan={6}
                  className="px-2 py-8 text-center text-sm text-muted-foreground"
                >
                  Add your first asset to start tracking your collection.
                </td>
              </tr>
            ) : null}
          </tbody>
        </table>
      </div>
    </section>
  );
}

export default AssetsTable;

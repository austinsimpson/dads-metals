import { useState } from "react";

import type { AssetForm as AssetFormType, MetalAsset, WeightUnit } from "@/bindings";
import AssetForm from "@/components/assets/form";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useAssets } from "@/hooks/use-assets";
import { useMetals } from "@/hooks/use-metals";

const assetFormLabels: Record<AssetFormType, string> = {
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

type AssetRowProps = {
  asset: MetalAsset;
  metalName: string;
  formLabel: string;
  weightLabel: string;
};

function AssetRow({ asset, metalName, formLabel, weightLabel }: AssetRowProps) {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <TableRow className="border-border/60">
      <TableCell className="py-3 font-medium text-foreground">
        {asset.name}
      </TableCell>
      <TableCell className="py-3 text-muted-foreground">{metalName}</TableCell>
      <TableCell className="py-3 text-muted-foreground">{formLabel}</TableCell>
      <TableCell className="py-3 text-muted-foreground">{weightLabel}</TableCell>
      <TableCell className="py-3 text-right text-muted-foreground">
        {asset.purity.toFixed(3)}
      </TableCell>
      <TableCell className="py-3 text-right">
        <Dialog open={isOpen} onOpenChange={setIsOpen}>
          <DialogTrigger asChild>
            <Button variant="ghost" size="sm">
              Edit
            </Button>
          </DialogTrigger>
          <DialogContent className="sm:max-w-xl">
            <DialogHeader>
              <DialogTitle>Edit asset</DialogTitle>
              <DialogDescription>
                Update the metal, form, and weight details for this asset.
              </DialogDescription>
            </DialogHeader>
            <AssetForm defaultValue={asset} onSuccess={() => setIsOpen(false)} />
          </DialogContent>
        </Dialog>
      </TableCell>
    </TableRow>
  );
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
      <div className="pt-4">
        <Table className="text-left text-sm">
          <TableHeader className="text-xs uppercase tracking-[0.2em] text-muted-foreground">
            <TableRow className="border-border">
              <TableHead className="pb-3 font-semibold">Name</TableHead>
              <TableHead className="pb-3 font-semibold">Metal</TableHead>
              <TableHead className="pb-3 font-semibold">Form</TableHead>
              <TableHead className="pb-3 font-semibold">Weight</TableHead>
              <TableHead className="pb-3 text-right font-semibold">Purity</TableHead>
              <TableHead className="pb-3 text-right font-semibold">Edit</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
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
              <TableRow>
                <TableCell
                  colSpan={6}
                  className="py-8 text-center text-sm text-muted-foreground"
                >
                  Add your first asset to start tracking your collection.
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </div>
    </section>
  );
}

export default AssetsTable;

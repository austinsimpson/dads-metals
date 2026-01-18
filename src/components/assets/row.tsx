import { useState } from "react";

import type { MetalAsset } from "@/bindings";
import AssetForm from "@/components/asset/form";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";

type AssetRowProps = {
  asset: MetalAsset;
  metalName: string;
  formLabel: string;
  weightLabel: string;
};

function AssetRow({ asset, metalName, formLabel, weightLabel }: AssetRowProps) {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <tr className="border-b border-border/60">
      <td className="px-2 py-3 font-medium text-foreground">{asset.name}</td>
      <td className="px-2 py-3 text-muted-foreground">{metalName}</td>
      <td className="px-2 py-3 text-muted-foreground">{formLabel}</td>
      <td className="px-2 py-3 text-muted-foreground">{weightLabel}</td>
      <td className="px-2 py-3 text-right text-muted-foreground">
        {asset.purity.toFixed(3)}
      </td>
      <td className="px-2 py-3 text-right">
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
      </td>
    </tr>
  );
}

export default AssetRow;

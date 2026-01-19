import { PlusIcon } from "lucide-react";
import { useState } from "react";

import AssetForm from "@/components/assets/form";
import AssetsTable from "@/components/assets/table";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";

function AssetsIndex() {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <div className="flex h-full flex-col gap-6">
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div className="space-y-1">
          <p className="text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
            Metals
          </p>
          <h1 className="text-3xl font-semibold text-foreground">Assets</h1>
          <p className="max-w-xl text-sm text-muted-foreground">
            Track every bar, coin, or round tied to a pool and metal type.
          </p>
        </div>
        <Dialog open={isOpen} onOpenChange={setIsOpen}>
          <DialogTrigger asChild>
            <Button className="gap-2">
              <PlusIcon className="size-4" />
              New asset
            </Button>
          </DialogTrigger>
          <DialogContent className="sm:max-w-xl">
            <DialogHeader>
              <DialogTitle>New asset</DialogTitle>
              <DialogDescription>
                Capture the metal, form, and weight details for your collection.
              </DialogDescription>
            </DialogHeader>
            <AssetForm onSuccess={() => setIsOpen(false)} />
          </DialogContent>
        </Dialog>
      </header>
      <AssetsTable />
    </div>
  );
}

export default AssetsIndex;

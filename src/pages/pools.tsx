import { useNavigate } from "react-router-dom";
import { PlusIcon } from "lucide-react";

import type { MetalPool } from "@/bindings";
import { Button } from "@/components/ui/button";
import PoolsTable from "@/components/pools/table";
import { useCreatePool } from "@/hooks/use-pools";

function PoolsIndex() {
  const navigate = useNavigate();
  const { mutateAsync, isPending } = useCreatePool();

  const handleCreatePool = async () => {
    const formatter = new Intl.DateTimeFormat("en-US", {
      dateStyle: "medium",
      timeStyle: "short",
    });

    const payload: MetalPool = {
      id: crypto.randomUUID(),
      name: `Pool ${formatter.format(new Date())}`,
      notes: null,
    };

    const created = await mutateAsync(payload);
    navigate(`/pools/${created.id}`);
  };

  return (
    <div className="flex h-full flex-col gap-6">
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div className="space-y-1">
          <p className="text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
            Metals
          </p>
          <h1 className="text-3xl font-semibold text-foreground">Pools</h1>
          <p className="max-w-xl text-sm text-muted-foreground">
            Organize where each metal position is stored, insured, and inventoried.
          </p>
        </div>
        <Button className="gap-2" onClick={handleCreatePool} disabled={isPending}>
          <PlusIcon className="size-4" />
          {isPending ? "Creating..." : "New pool"}
        </Button>
      </header>
      <PoolsTable />
    </div>
  );
}

export default PoolsIndex;

import { useNavigate } from "react-router-dom";

import { Button } from "@/components/ui/button";
import { usePools } from "@/hooks/use-pools";

function PoolsTable() {
  const navigate = useNavigate();
  const { data: pools = [], isLoading } = usePools();

  return (
    <section className="rounded-2xl border border-border bg-card p-6">
      <div className="flex items-center justify-between gap-4 border-b border-border pb-4">
        <div>
          <h2 className="text-lg font-semibold text-foreground">All pools</h2>
          <p className="text-sm text-muted-foreground">
            {isLoading
              ? "Loading pools..."
              : `${pools.length} pool${pools.length === 1 ? "" : "s"}`}
          </p>
        </div>
      </div>
      <div className="overflow-x-auto pt-4">
        <table className="w-full border-collapse text-left text-sm">
          <thead className="text-xs uppercase tracking-[0.2em] text-muted-foreground">
            <tr className="border-b border-border">
              <th className="px-2 pb-3 font-semibold">Name</th>
              <th className="px-2 pb-3 font-semibold">Notes</th>
              <th className="px-2 pb-3 text-right font-semibold">Open</th>
            </tr>
          </thead>
          <tbody>
            {pools.map((pool) => (
              <tr key={pool.id} className="border-b border-border/60">
                <td className="px-2 py-3 font-medium text-foreground">
                  {pool.name}
                </td>
                <td className="px-2 py-3 text-muted-foreground">
                  {pool.notes ?? "—"}
                </td>
                <td className="px-2 py-3 text-right">
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => navigate(`/pools/${pool.id}`)}
                  >
                    View
                  </Button>
                </td>
              </tr>
            ))}
            {!isLoading && pools.length === 0 ? (
              <tr>
                <td
                  colSpan={3}
                  className="px-2 py-8 text-center text-sm text-muted-foreground"
                >
                  Create your first pool to group assets by vault, broker, or location.
                </td>
              </tr>
            ) : null}
          </tbody>
        </table>
      </div>
    </section>
  );
}

export default PoolsTable;

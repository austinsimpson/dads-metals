import { useNavigate } from "react-router-dom";

import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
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
      <div className="pt-4">
        <Table className="text-left text-sm">
          <TableHeader className="text-xs uppercase tracking-[0.2em] text-muted-foreground">
            <TableRow className="border-border">
              <TableHead className="pb-3 font-semibold">Name</TableHead>
              <TableHead className="pb-3 font-semibold">Notes</TableHead>
              <TableHead className="pb-3 text-right font-semibold">Open</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {pools.map((pool) => (
              <TableRow key={pool.id} className="border-border/60">
                <TableCell className="py-3 font-medium text-foreground">
                  {pool.name}
                </TableCell>
                <TableCell className="py-3 text-muted-foreground">
                  {pool.notes ?? "—"}
                </TableCell>
                <TableCell className="py-3 text-right">
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => navigate(`/pools/${pool.id}`)}
                  >
                    View
                  </Button>
                </TableCell>
              </TableRow>
            ))}
            {!isLoading && pools.length === 0 ? (
              <TableRow>
                <TableCell
                  colSpan={3}
                  className="py-8 text-center text-sm text-muted-foreground"
                >
                  Create your first pool to group assets by vault, broker, or location.
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </div>
    </section>
  );
}

export default PoolsTable;

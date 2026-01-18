import { useParams } from "react-router-dom";

import { usePoolDetail } from "@/hooks/use-pool-detail";

function PoolDetail() {
  const { id } = useParams();
  const { data: pool, isLoading } = usePoolDetail(id ?? "");

  if (isLoading) {
    return (
      <div className="flex h-full items-center justify-center text-sm text-muted-foreground">
        Loading pool...
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col gap-6">
      <header className="space-y-1">
        <p className="text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
          Pool
        </p>
        <h1 className="text-3xl font-semibold text-foreground">
          {pool?.name ?? "Pool"}
        </h1>
        {pool?.notes ? (
          <p className="max-w-xl text-sm text-muted-foreground">{pool.notes}</p>
        ) : null}
      </header>
      <section className="rounded-2xl border border-border bg-card p-6">
        <dl className="grid gap-4 text-sm text-muted-foreground md:grid-cols-2">
          <div className="space-y-1">
            <dt className="text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
              Pool ID
            </dt>
            <dd className="font-mono text-foreground">
              {pool?.id ?? ""}
            </dd>
          </div>
          {pool?.notes ? (
            <div className="space-y-1">
              <dt className="text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
                Notes
              </dt>
              <dd className="text-foreground">{pool.notes}</dd>
            </div>
          ) : null}
        </dl>
      </section>
    </div>
  );
}

export default PoolDetail;

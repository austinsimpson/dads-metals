import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import { CheckIcon, PencilIcon, XIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { useForm } from "react-hook-form";
import { useParams } from "react-router-dom";
import { z } from "zod";

import PoolBreakdownChart from "@/components/pools/pool-breakdown-chart";
import PoolPriceHistoryChart from "@/components/pools/pool-price-history-chart";
import PoolTimelineChart from "@/components/pools/pool-timeline-chart";
import TransactionsTable from "@/components/transactions/table";
import { Button } from "@/components/ui/button";
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormMessage,
} from "@/components/ui/form";
import { Input } from "@/components/ui/input";
import { usePoolDetail } from "@/hooks/use-pool-detail";
import { useUpdatePool } from "@/hooks/use-pools";

const poolNameSchema = z.object({
  name: z.string().min(1, "Enter a pool name"),
});

type PoolNameFormValues = z.infer<typeof poolNameSchema>;

function PoolDetail() {
  const { id } = useParams();
  const { data: pool, isLoading } = usePoolDetail(id ?? "");
  const { mutateAsync: updatePool, isPending: isSaving } = useUpdatePool();
  const [isEditing, setIsEditing] = useState(false);

  const form = useForm<PoolNameFormValues>({
    resolver: standardSchemaResolver(poolNameSchema),
    defaultValues: {
      name: pool?.name ?? "",
    },
  });

  useEffect(() => {
    form.reset({
      name: pool?.name ?? "",
    });
  }, [form, pool?.name]);

  if (isLoading) {
    return (
      <div className="flex h-full items-center justify-center text-sm text-muted-foreground">
        Loading pool...
      </div>
    );
  }

  const handleCancel = () => {
    form.reset({
      name: pool?.name ?? "",
    });
    setIsEditing(false);
  };

  const handleSave = async (values: PoolNameFormValues) => {
    if (!pool) {
      return;
    }

    const trimmedName = values.name.trim();
    if (!trimmedName) {
      form.reset({
        name: pool.name,
      });
      setIsEditing(false);
      return;
    }

    await updatePool({
      ...pool,
      name: trimmedName,
    });
    setIsEditing(false);
  };


  return (
    <div className="flex h-full flex-col gap-6">
      <header className="space-y-1">
        <p className="text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
          Pool
        </p>
        <div className="flex flex-wrap items-center gap-3">
          {isEditing ? (
            <Form {...form}>
              <form
                className="flex flex-wrap items-center gap-3"
                onSubmit={form.handleSubmit(handleSave)}
              >
                <FormField
                  control={form.control}
                  name="name"
                  render={({ field }) => (
                    <FormItem>
                      <FormControl>
                        <Input
                          {...field}
                          className="h-12 w-full text-2xl font-semibold text-foreground md:w-[26rem]"
                          aria-label="Pool name"
                        />
                      </FormControl>
                      <FormMessage />
                    </FormItem>
                  )}
                />
                <div className="flex items-center gap-2">
                  <Button
                    variant="ghost"
                    size="icon"
                    type="submit"
                    disabled={isSaving}
                    aria-label="Save pool name"
                  >
                    <CheckIcon className="size-4" />
                  </Button>
                  <Button
                    variant="ghost"
                    size="icon"
                    type="button"
                    onClick={handleCancel}
                    disabled={isSaving}
                    aria-label="Cancel editing pool name"
                  >
                    <XIcon className="size-4" />
                  </Button>
                </div>
              </form>
            </Form>
          ) : (
            <h1 className="text-3xl font-semibold text-foreground">
              {pool?.name ?? "Pool"}
            </h1>
          )}
          {pool ? (
            <div className="flex items-center gap-2">
              {isEditing ? null : (
                <Button
                  variant="ghost"
                  size="icon"
                  onClick={() => setIsEditing(true)}
                  aria-label="Edit pool name"
                >
                  <PencilIcon className="size-4" />
                </Button>
              )}
            </div>
          ) : null}
        </div>
        {pool?.notes ? (
          <p className="max-w-xl text-sm text-muted-foreground">{pool.notes}</p>
        ) : null}
      </header>
      {pool ? <PoolPriceHistoryChart poolId={pool.id} /> : null}
      <section className="grid gap-6 lg:grid-cols-[2fr_1fr]">
        {pool ? <PoolTimelineChart poolId={pool.id} /> : null}
        {pool ? <PoolBreakdownChart poolId={pool.id} /> : null}
      </section>
      {pool ? <TransactionsTable pool={pool} /> : null}
    </div>
  );
}

export default PoolDetail;

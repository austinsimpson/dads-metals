import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import { useForm } from "react-hook-form";
import { z } from "zod";

import type {
  MetalAsset,
  MetalAssetTransaction,
  MetalAssetTransactionType,
  MetalPool,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from "@/components/ui/form";
import { InputDatepicker } from "@/components/ui/input-datepicker";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useAssets } from "@/hooks/use-assets";
import {
  useCreateTransaction,
  useUpdateTransaction,
} from "@/hooks/use-transactions";

const transactionSchema = z.object({
  asset_id: z.string().min(1, "Select an asset"),
  transaction_type: z.enum(["buy", "sell"]),
  date: z.date({ message: "Select a date" }),
  unit_price: z
    .number({ message: "Enter a unit price" })
    .positive("Unit price must be greater than zero"),
  quantity: z
    .number({ message: "Enter a quantity" })
    .positive("Quantity must be greater than zero"),
});

type TransactionFormValues = z.infer<typeof transactionSchema>;

type TransactionFormProps = {
  pool: MetalPool;
  defaultValue?: MetalAssetTransaction;
  onSuccess?: (transaction: MetalAssetTransaction) => void;
};

const transactionTypeOptions: {
  value: MetalAssetTransactionType;
  label: string;
}[] = [
    { value: "buy", label: "Buy" },
    { value: "sell", label: "Sell" },
  ];

function getAssetLabel(asset: MetalAsset) {
  if (!asset.name) {
    return asset.id;
  }

  return asset.name;
}

function TransactionForm({
  pool,
  defaultValue,
  onSuccess,
}: TransactionFormProps) {
  const { data: assets = [], isLoading: assetsLoading } = useAssets();
  const { mutateAsync: createTransaction, isPending: isCreating } =
    useCreateTransaction(pool.id);
  const { mutateAsync: updateTransaction, isPending: isUpdating } =
    useUpdateTransaction(pool.id);
  const isPending = isCreating || isUpdating;

  const form = useForm<TransactionFormValues>({
    resolver: standardSchemaResolver(transactionSchema),
    defaultValues: {
      asset_id: defaultValue?.asset_id ?? "",
      transaction_type: defaultValue?.transaction_type ?? "buy",
      date: defaultValue ? new Date(defaultValue.date) : new Date(),
      unit_price: defaultValue?.unit_price ?? 1,
      quantity: defaultValue?.quantity ?? 1,
    },
  });

  const handleSubmit = async (values: TransactionFormValues) => {
    const isoDateTime = values.date.toISOString().replace("Z", "");

    const payload: MetalAssetTransaction = {
      id: defaultValue?.id ?? crypto.randomUUID(),
      asset_id: values.asset_id,
      pool_id: pool.id,
      transaction_type: values.transaction_type,
      date: isoDateTime,
      unit_price: values.unit_price,
      quantity: values.quantity,
    };

    const saved = defaultValue
      ? await updateTransaction(payload)
      : await createTransaction(payload);

    onSuccess?.(saved);
    form.reset({
      ...values,
      unit_price: defaultValue?.unit_price ?? 1,
      quantity: defaultValue?.quantity ?? 1,
    });
  };

  return (
    <Form {...form}>
      <form className="space-y-4" onSubmit={form.handleSubmit(handleSubmit)}>
        <FormField
          control={form.control}
          name="asset_id"
          render={({ field }) => (
            <FormItem>
              <FormLabel>Asset</FormLabel>
              <Select onValueChange={field.onChange} value={field.value}>
                <FormControl>
                  <SelectTrigger>
                    <SelectValue
                      placeholder={assetsLoading ? "Loading assets" : "Select an asset"}
                    />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  {assets.map((asset) => (
                    <SelectItem key={asset.id} value={asset.id}>
                      {getAssetLabel(asset)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <FormMessage />
            </FormItem>
          )}
        />

        <div className="grid gap-4 md:grid-cols-2">
          <FormField
            control={form.control}
            name="transaction_type"
            render={({ field }) => (
              <FormItem>
                <FormLabel>Type</FormLabel>
                <Select onValueChange={field.onChange} value={field.value}>
                  <FormControl>
                    <SelectTrigger>
                      <SelectValue placeholder="Select type" />
                    </SelectTrigger>
                  </FormControl>
                  <SelectContent>
                    {transactionTypeOptions.map((option) => (
                      <SelectItem key={option.value} value={option.value}>
                        {option.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <FormMessage />
              </FormItem>
            )}
          />

          <FormField
            control={form.control}
            name="date"
            render={({ field }) => (
              <FormItem>
                <FormLabel>Date</FormLabel>
                <FormControl>
                  <InputDatepicker
                    value={field.value}
                    onChange={(nextDate) => field.onChange(nextDate ?? new Date())}
                    onBlur={field.onBlur}
                    name={field.name}
                  />
                </FormControl>
                <FormMessage />
              </FormItem>
            )}
          />
        </div>

        <div className="grid gap-4 md:grid-cols-2">
          <FormField
            control={form.control}
            name="unit_price"
            render={({ field }) => (
              <FormItem>
                <FormLabel>Unit price</FormLabel>
                <FormControl>
                  <Input
                    type="number"
                    step="0.01"
                    min="0"
                    placeholder="0"
                    value={field.value}
                    onChange={(event) => field.onChange(event.target.valueAsNumber)}
                  />
                </FormControl>
                <FormMessage />
              </FormItem>
            )}
          />

          <FormField
            control={form.control}
            name="quantity"
            render={({ field }) => (
              <FormItem>
                <FormLabel>Quantity</FormLabel>
                <FormControl>
                  <Input
                    type="number"
                    step="1"
                    min="1"
                    placeholder="1"
                    value={field.value}
                    onChange={(event) => field.onChange(event.target.valueAsNumber)}
                  />
                </FormControl>
                <FormMessage />
              </FormItem>
            )}
          />
        </div>

        <div className="flex items-center justify-end gap-3">
          <Button type="submit" disabled={isPending}>
            {defaultValue ? "Update transaction" : "Add transaction"}
          </Button>
        </div>
      </form>
    </Form>
  );
}

export default TransactionForm;

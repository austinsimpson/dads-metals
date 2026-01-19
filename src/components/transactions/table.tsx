import type {
  MetalAsset,
  MetalAssetTransaction,
  MetalAssetTransactionType,
  MetalPool,
  WeightUnit,
} from "@/bindings";
import { PencilIcon, PlusIcon } from "lucide-react";
import { useState } from "react";

import TransactionForm from "@/components/transactions/form";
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
import { usePoolTransactions } from "@/hooks/use-transactions";

const transactionTypeLabels: Record<MetalAssetTransactionType, string> = {
  buy: "Buy",
  sell: "Sell",
};

const weightUnitLabels: Record<WeightUnit, string> = {
  ounce: "Ounce",
  troy_ounce: "Troy ounce",
  gram: "Gram",
  pennyweight: "Pennyweight",
};

const amountFormatter = new Intl.NumberFormat(undefined, {
  style: "currency",
  currency: "USD",
  maximumFractionDigits: 2,
});

function getAssetSummary(
  asset: MetalAsset | undefined,
  metalName: string | undefined,
) {
  if (!asset) {
    return "—";
  }

  const baseLabel = metalName ? `${metalName} ${asset.name}` : asset.name;
  return baseLabel?.trim() || "—";
}

function formatTransactionDate(transactionDate: string) {
  if (!transactionDate) {
    return "—";
  }

  const parsedDate = new Date(transactionDate);
  if (Number.isNaN(parsedDate.getTime())) {
    return transactionDate;
  }

  return parsedDate.toLocaleString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

function formatAssetWeight(asset: MetalAsset | undefined) {
  if (!asset) {
    return "—";
  }

  const unitLabel = weightUnitLabels[asset.weight_unit];
  return `${asset.weight} ${unitLabel}`;
}

function formatPurity(asset: MetalAsset | undefined) {
  if (!asset) {
    return "—";
  }

  return asset.purity.toFixed(3);
}

function formatAmount(amount: number) {
  return amountFormatter.format(amount);
}

type TransactionsTableProps = {
  pool: MetalPool;
};

type TransactionRowProps = {
  transaction: MetalAssetTransaction;
  asset: MetalAsset;
  metalName: string | undefined;
  pool: MetalPool;
};

function TransactionRow({
  transaction,
  asset,
  metalName,
  pool,
}: TransactionRowProps) {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <TableRow key={transaction.id} className="border-border/60">
      <TableCell className="py-3 text-muted-foreground">
        {formatTransactionDate(transaction.date)}
      </TableCell>
      <TableCell className="py-3 font-medium text-foreground">
        {getAssetSummary(asset, metalName)}
      </TableCell>
      <TableCell className="py-3 text-muted-foreground">
        {transactionTypeLabels[transaction.transaction_type]}
      </TableCell>
      <TableCell className="py-3 text-muted-foreground">
        {formatAssetWeight(asset)}
      </TableCell>
      <TableCell className="py-3 text-right text-muted-foreground">
        {formatPurity(asset)}
      </TableCell>
      <TableCell className="py-3 text-right text-muted-foreground">
        {formatAmount(transaction.unit_price)}
      </TableCell>
      <TableCell className="py-3 text-right text-muted-foreground">
        {transaction.quantity}
      </TableCell>
      <TableCell className="py-3 text-right">
        <Dialog open={isOpen} onOpenChange={setIsOpen}>
          <DialogTrigger asChild>
            <Button variant="ghost" size="icon" aria-label="Edit transaction">
              <PencilIcon className="size-4" />
            </Button>
          </DialogTrigger>
          <DialogContent className="sm:max-w-xl">
            <DialogHeader>
              <DialogTitle>Edit transaction</DialogTitle>
              <DialogDescription>
                Update the buy or sell details for this transaction.
              </DialogDescription>
            </DialogHeader>
            <TransactionForm
              pool={pool}
              defaultValue={transaction}
              onSuccess={() => setIsOpen(false)}
            />
          </DialogContent>
        </Dialog>
      </TableCell>
    </TableRow>
  );
}

function TransactionsTable({ pool }: TransactionsTableProps) {
  const { data: transactions = [], isLoading } = usePoolTransactions(pool.id);
  const { data: assets = [] } = useAssets();
  const { data: metals = [] } = useMetals();
  const [isOpen, setIsOpen] = useState(false);

  const assetMap = new Map(assets.map((asset) => [asset.id, asset]));
  const metalMap = new Map(metals.map((metal) => [metal.id, metal]));

  return (
    <section className="rounded-2xl border border-border bg-card p-6">
      <div className="flex flex-wrap items-start justify-between gap-4 border-b border-border pb-4">
        <div>
          <h2 className="text-lg font-semibold text-foreground">
            Metal transactions
          </h2>
          <p className="text-sm text-muted-foreground">
            {isLoading
              ? "Loading transactions..."
              : `${transactions.length} transaction${transactions.length === 1 ? "" : "s"
              }`}
          </p>
        </div>
        <Dialog open={isOpen} onOpenChange={setIsOpen}>
          <DialogTrigger asChild>
            <Button className="gap-2">
              <PlusIcon className="size-4" />
              New transaction
            </Button>
          </DialogTrigger>
          <DialogContent className="sm:max-w-xl">
            <DialogHeader>
              <DialogTitle>New transaction</DialogTitle>
              <DialogDescription>
                Track a buy or sell event for the selected asset in this pool.
              </DialogDescription>
            </DialogHeader>
            <TransactionForm pool={pool} onSuccess={() => setIsOpen(false)} />
          </DialogContent>
        </Dialog>
      </div>
      <div className="pt-4">
        <Table className="text-left text-sm">
          <TableHeader className="text-xs uppercase tracking-[0.2em] text-muted-foreground">
            <TableRow className="border-border">
              <TableHead className="pb-3 font-semibold">Date</TableHead>
              <TableHead className="pb-3 font-semibold">Asset</TableHead>
              <TableHead className="pb-3 font-semibold">Type</TableHead>
              <TableHead className="pb-3 font-semibold">Weight</TableHead>
              <TableHead className="pb-3 text-right font-semibold">
                Purity
              </TableHead>
              <TableHead className="pb-3 text-right font-semibold">
                Unit price
              </TableHead>
              <TableHead className="pb-3 text-right font-semibold">
                Quantity
              </TableHead>
              <TableHead className="pb-3 text-right font-semibold">Edit</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {transactions.map((transaction: MetalAssetTransaction) => {
              const asset = assetMap.get(transaction.asset_id);
              if (!asset) {
                return null;
              }

              const metalName = metalMap.get(asset.metal_id)?.name;

              return (
                <TransactionRow
                  key={transaction.id}
                  transaction={transaction}
                  asset={asset}
                  metalName={metalName}
                  pool={pool}
                />
              );
            })}
            {!isLoading && transactions.length === 0 ? (
              <TableRow>
                <TableCell
                  colSpan={8}
                  className="py-8 text-center text-sm text-muted-foreground"
                >
                  Add a transaction to start tracking buys and sales in this pool.
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </div>
    </section>
  );
}

export default TransactionsTable;

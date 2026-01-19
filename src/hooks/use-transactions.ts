import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import type { MetalAssetTransaction } from "@/bindings";
import {
  createTransaction,
  listTransactionsByPool,
  updateTransaction,
} from "@/lib/api/transactions";

const transactionKeys = {
  pool: (poolId: string) => ["transactions", "pool", poolId] as const,
};

export function usePoolTransactions(poolId: string) {
  return useQuery<MetalAssetTransaction[]>({
    queryKey: transactionKeys.pool(poolId),
    queryFn: () => listTransactionsByPool(poolId),
    enabled: Boolean(poolId),
  });
}

export function useCreateTransaction(poolId: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (transaction: MetalAssetTransaction) =>
      createTransaction(transaction),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: transactionKeys.pool(poolId),
      });
      void queryClient.invalidateQueries({
        queryKey: ["pools", poolId, "snapshot"],
      });
      void queryClient.invalidateQueries({
        queryKey: ["pools", poolId, "price-history"],
      });
    },
  });
}

export function useUpdateTransaction(poolId: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (transaction: MetalAssetTransaction) =>
      updateTransaction(transaction),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: transactionKeys.pool(poolId),
      });
    },
  });
}

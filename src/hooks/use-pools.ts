import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import type {
  MetalPool,
  MetalPoolPriceHistory,
  MetalPoolSnapshot,
} from "@/bindings";
import {
  createPool,
  getPoolPriceHistory,
  getPoolSnapshot,
  listPools,
  updatePool,
} from "@/lib/api/pools";

const poolKeys = {
  all: ["pools"] as const,
};

export function usePools() {
  return useQuery({
    queryKey: poolKeys.all,
    queryFn: listPools,
  });
}

export function useCreatePool() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: MetalPool) => createPool(payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: poolKeys.all });
    },
  });
}

export function useUpdatePool() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: MetalPool) => updatePool(payload),
    onSuccess: (pool) => {
      void queryClient.invalidateQueries({ queryKey: poolKeys.all });
      void queryClient.invalidateQueries({
        queryKey: ["pools", pool.id],
      });
    },
  });
}

export function usePoolSnapshot(poolId: string) {
  return useQuery<MetalPoolSnapshot[]>({
    queryKey: ["pools", poolId, "snapshot"],
    queryFn: () => getPoolSnapshot(poolId),
    enabled: Boolean(poolId),
  });
}

export function usePoolPriceHistory(poolId: string, serviceId: string) {
  return useQuery<MetalPoolPriceHistory>({
    queryKey: ["pools", poolId, "price-history", serviceId],
    queryFn: () => getPoolPriceHistory(poolId, serviceId),
    enabled: Boolean(poolId) && Boolean(serviceId),
  });
}

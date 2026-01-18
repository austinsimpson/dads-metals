import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import type { MetalPool } from "@/bindings";
import { createPool, listPools } from "@/lib/api/pools";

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

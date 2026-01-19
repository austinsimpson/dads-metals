import { useQuery } from "@tanstack/react-query";

import { getPool } from "@/lib/api/pools";

export const poolDetailKeys = {
  detail: (poolId: string) => ["pools", poolId] as const,
};

export function usePoolDetail(poolId: string) {
  return useQuery({
    queryKey: poolDetailKeys.detail(poolId),
    queryFn: () => getPool(poolId),
    enabled: Boolean(poolId),
  });
}

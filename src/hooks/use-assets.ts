import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import type { MetalAsset } from "@/bindings";
import { createAsset, getAsset, listAssets, updateAsset } from "@/lib/api/assets";

const assetKeys = {
  all: ["assets"] as const,
  detail: (assetId: string) => ["assets", assetId] as const,
};

export function useAssets() {
  return useQuery({
    queryKey: assetKeys.all,
    queryFn: listAssets,
  });
}

export function useAssetDetail(assetId: string) {
  return useQuery({
    queryKey: assetKeys.detail(assetId),
    queryFn: () => getAsset(assetId),
    enabled: Boolean(assetId),
  });
}

export function useCreateAsset() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (asset: MetalAsset) => createAsset(asset),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: assetKeys.all });
    },
  });
}

export function useUpdateAsset() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (asset: MetalAsset) => updateAsset(asset),
    onSuccess: (asset) => {
      void queryClient.invalidateQueries({ queryKey: assetKeys.all });
      void queryClient.invalidateQueries({ queryKey: assetKeys.detail(asset.id) });
    },
  });
}

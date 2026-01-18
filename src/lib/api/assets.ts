import { invoke } from "@tauri-apps/api/core";

import type { MetalAsset } from "@/bindings";

export async function createAsset(asset: MetalAsset): Promise<MetalAsset> {
  return invoke("create_asset", { asset });
}

export async function listAssets(): Promise<MetalAsset[]> {
  return invoke("list_assets");
}

export async function getAsset(assetId: string): Promise<MetalAsset | null> {
  return invoke("get_asset", { assetId });
}

export async function updateAsset(asset: MetalAsset): Promise<MetalAsset> {
  return invoke("update_asset", { asset });
}

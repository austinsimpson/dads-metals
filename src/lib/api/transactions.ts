import { invoke } from "@tauri-apps/api/core";

import type { MetalAssetTransaction } from "@/bindings";

export async function listTransactionsByPool(
  poolId: string,
): Promise<MetalAssetTransaction[]> {
  return invoke("list_metal_asset_transactions_by_pool", { poolId });
}

export async function createTransaction(
  transaction: MetalAssetTransaction,
): Promise<MetalAssetTransaction> {
  return invoke("create_metal_asset_transaction", { transaction });
}

export async function updateTransaction(
  transaction: MetalAssetTransaction,
): Promise<MetalAssetTransaction> {
  return invoke("update_metal_asset_transaction", { transaction });
}

import { invoke } from "@tauri-apps/api/core";

import type { MetalPool, MetalPoolPriceHistory, MetalPoolSnapshot } from "@/bindings";

export async function createPool(payload: MetalPool): Promise<MetalPool> {
  return invoke("create_pool", { payload });
}

export async function listPools(): Promise<MetalPool[]> {
  return invoke("list_pools");
}

export async function getPool(poolId: string): Promise<MetalPool | null> {
  return invoke("get_pool", { poolId });
}

export async function updatePool(payload: MetalPool): Promise<MetalPool> {
  return invoke("update_pool", { payload });
}

export async function getPoolSnapshot(
  poolId: string,
): Promise<MetalPoolSnapshot[]> {
  return invoke("get_pool_snapshot", { poolId });
}

export async function getPoolPriceHistory(
  poolId: string,
  serviceId: string,
): Promise<MetalPoolPriceHistory> {
  return invoke("get_pool_price_history", { poolId, serviceId });
}

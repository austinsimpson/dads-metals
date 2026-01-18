import { invoke } from "@tauri-apps/api/core";

import type { MetalPool } from "@/bindings";

export async function createPool(payload: MetalPool): Promise<MetalPool> {
  return invoke("create_pool", { payload });
}

export async function listPools(): Promise<MetalPool[]> {
  return invoke("list_pools");
}

export async function getPool(poolId: string): Promise<MetalPool | null> {
  return invoke("get_pool", { poolId });
}

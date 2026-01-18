import { invoke } from "@tauri-apps/api/core";

import type { Metal } from "@/bindings";

export async function listMetals(): Promise<Metal[]> {
  return invoke("list_metals");
}

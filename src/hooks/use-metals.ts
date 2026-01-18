import { useQuery } from "@tanstack/react-query";

import { listMetals } from "@/lib/api/metals";

const metalKeys = {
  all: ["metals"] as const,
};

export function useMetals() {
  return useQuery({
    queryKey: metalKeys.all,
    queryFn: listMetals,
  });
}

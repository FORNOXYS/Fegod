import { api } from "../api";
import type { HealthResponse } from "@/types/api";

export const healthEndpoints = api.injectEndpoints({
  endpoints: (build) => ({
    getHealth: build.query<HealthResponse, void>({
      query: () => "/health",
      providesTags: ["Health"],
    }),
  }),
});

export const { useGetHealthQuery } = healthEndpoints;

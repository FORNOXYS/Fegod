import { createApi, fetchBaseQuery } from "@reduxjs/toolkit/query/react";
import { backendUrl } from "@/lib/backend";

export const api = createApi({
  reducerPath: "api",
  baseQuery: fetchBaseQuery({
    baseUrl: `${backendUrl}/api`,
    credentials: "include",
  }),
  tagTypes: [
    "Health",
    "NowPlaying",
    "Me",
    "Users",
    "Roles",
    "Permissions",
    "Flags",
    "Settings",
    "Audit",
  ],
  endpoints: () => ({}),
});

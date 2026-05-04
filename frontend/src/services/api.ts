import { createApi, fetchBaseQuery } from "@reduxjs/toolkit/query/react";
import { backend_url } from "@/lib/backend";

export const api = createApi({
  reducerPath: "api",
  baseQuery: fetchBaseQuery({
    baseUrl: `${backend_url}/api`,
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

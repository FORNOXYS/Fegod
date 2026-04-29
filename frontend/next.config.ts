import type { NextConfig } from "next";

const isDev = process.env.NODE_ENV === "development";
const backendUrl = process.env.BACKEND_URL ?? "http://localhost:8080";

const nextConfig: NextConfig = {
  // Static export for production (served by nginx). Disabled in dev so
  // `next dev` can use rewrites() to proxy /api and /webhook to the Rust binary.
  ...(isDev ? {} : { output: "export" }),
  images: {
    unoptimized: true,
  },
  ...(isDev && {
    allowedDevOrigins: ["127.0.0.1", "localhost"],
  }),
  ...(isDev && {
    async rewrites() {
      return [
        { source: "/api/:path*", destination: `${backendUrl}/api/:path*` },
        {
          source: "/webhook/:path*",
          destination: `${backendUrl}/webhook/:path*`,
        },
      ];
    },
  }),
};

export default nextConfig;

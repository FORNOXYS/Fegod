import type { Metadata } from "next";
import HomeClient from "./home-client";

export const metadata: Metadata = {
  title: "Fegod Discord Bot",
  description:
    "A Discord bot and webhook gateway for FORNOXYS — slash commands, status alerts, music, and a REST API.",
};

export default function HomePage() {
  return <HomeClient />;
}

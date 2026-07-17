import type { Metadata } from "next";
import MusicClient from "./music-client";

export const metadata: Metadata = {
  title: "Music Control — Fegod",
  description: "Web controller for the Fegod music player.",
};

export default function MusicPage() {
  return <MusicClient />;
}

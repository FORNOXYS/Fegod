"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import Image from "next/image";
import {
  BookOpen,
  MessageSquare,
  Music,
  Package,
  Terminal,
  Webhook,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardBody, CardCap } from "@/components/ui/card";
import { SiteFooter } from "@/components/site-footer";
import { version as frontendVersion } from "../../package.json";

const FEATURES = [
  {
    icon: <Terminal size={14} />,
    title: "Slash Commands",
    desc: "8 commands for help, reporting, status testing, and full music playback control.",
    tags: ["/music", "/report", "/ping", "/help"],
    more: "+4 more",
  },
  {
    icon: <Webhook size={14} />,
    title: "Webhook Gateway",
    desc: "Receives and forwards status events from external providers to Discord channels.",
    tags: ["Claude AI status", "GitHub PRs", "Issues"],
  },
  {
    icon: <Music size={14} />,
    title: "Music Player",
    desc: "Lavalink v4 powered player with queue, loop modes, shuffle, and seek.",
    tags: ["Queue mgmt", "Loop / Shuffle", "Web UI"],
  },
  {
    icon: <Package size={14} />,
    title: "REST API",
    desc: "HTTP endpoints for health monitoring and remote music control, with OpenAPI docs.",
    tags: ["Health check", "Music control", "OpenAPI"],
  },
];

export default function HomePage() {
  const [backendVersion, setBackendVersion] = useState<string>("...");

  useEffect(() => {
    fetch("/api/health")
      .then((r) => r.json())
      .then((d) => setBackendVersion(d.version as string))
      .catch(() => setBackendVersion("?"));
  }, []);

  return (
    <main className="min-h-screen flex items-center justify-center px-4 py-8">
      <div className="w-full max-w-[580px] animate-rise">
        <Card>
          <CardCap />
          <CardBody className="px-10 pt-10 pb-8">
            {/* Header */}
            <header className="text-center mb-8">
              <Image
                className="w-[140px] mx-auto mb-5 drop-shadow-[0_0_28px_rgba(240,136,62,0.12)]"
                src="/assets/logo.png"
                alt="FORNOXYS"
                width={140}
                height={140}
              />
              <h1 className="font-syne text-[1.8rem] font-extrabold text-text1 tracking-tight leading-tight">
                Fegod Discord Bot
              </h1>
              <div className="flex items-center justify-center gap-1.5 mt-2 mb-4">
                <Badge variant="version">
                  <span className="w-1.5 h-1.5 rounded-full bg-accent shadow-[0_0_6px_var(--tw-shadow-color)] [--tw-shadow-color:#f0883e] shrink-0" />
                  frontend v{frontendVersion}
                </Badge>
                <Badge variant="version">
                  <span className="w-1.5 h-1.5 rounded-full bg-accent shadow-[0_0_6px_var(--tw-shadow-color)] [--tw-shadow-color:#f0883e] shrink-0" />
                  backend v{backendVersion}
                </Badge>
              </div>
              <p className="text-[0.88rem] leading-relaxed text-text2">
                A Discord bot and webhook gateway for FORNOXYS —<br />
                slash commands, status alerts, music, and a REST API.
              </p>
            </header>

            {/* Feature grid */}
            <div className="grid grid-cols-2 gap-2.5 mb-7 max-[480px]:grid-cols-1">
              {FEATURES.map((f) => (
                <div
                  key={f.title}
                  className="bg-elevated border border-border-hi rounded-[10px] p-4 text-left"
                >
                  <div className="flex items-center gap-2 mb-2">
                    <span className="flex items-center justify-center w-7 h-7 bg-accent/10 border border-accent/20 rounded-[7px] text-accent shrink-0">
                      {f.icon}
                    </span>
                    <span className="font-syne text-[0.82rem] font-bold text-text1 tracking-tight">
                      {f.title}
                    </span>
                  </div>
                  <p className="text-[0.78rem] leading-relaxed text-text1 mb-2.5">
                    {f.desc}
                  </p>
                  <div className="flex flex-wrap gap-1">
                    {f.tags.map((t) => (
                      <span
                        key={t}
                        className="font-mono text-[0.63rem] text-text2 bg-border-std border border-border-hi rounded px-1.5 py-0.5 tracking-wide"
                      >
                        {t}
                      </span>
                    ))}
                    {f.more && (
                      <span className="font-mono text-[0.63rem] text-accent bg-accent/10 border border-accent/20 rounded px-1.5 py-0.5 tracking-wide">
                        {f.more}
                      </span>
                    )}
                  </div>
                </div>
              ))}
            </div>

            {/* CTAs */}
            <div className="flex gap-2.5 mb-7 max-[480px]:flex-col">
              <Button asChild variant="primary" className="flex-1">
                <Link href="/api/redoc">
                  <BookOpen size={13} />
                  API Documentation
                </Link>
              </Button>
              <Button asChild variant="secondary" className="flex-1">
                <Link href="/music">
                  <MessageSquare size={13} />
                  Music Control
                </Link>
              </Button>
            </div>

            <hr className="border-0 border-t border-border-std mb-5" />

            <SiteFooter
              links={[
                {
                  href: "https://github.com/FORNOXYS/Fegod-Discord-bot",
                  label: "GitHub",
                  external: true,
                },
                { href: "/api/health", label: "Health" },
                { href: "/tos", label: "Terms" },
                { href: "/privacy", label: "Privacy" },
              ]}
            />
          </CardBody>
        </Card>
      </div>
    </main>
  );
}

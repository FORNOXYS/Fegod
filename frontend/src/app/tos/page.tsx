import type { Metadata } from "next";
import type { ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import { SiteFooter } from "@/components/site-footer";

export const metadata: Metadata = {
  title: "Terms of Service — Fegod Discord Bot",
};

export default function TosPage() {
  return (
    <main className="min-h-screen px-4 py-12 pb-16">
      <div className="max-w-[680px] mx-auto animate-rise-fast">
        <header className="flex items-center gap-4 mb-12 pb-5 border-b border-border-hi">
          <Link href="/">
            <Image
              src="/assets/logo.png"
              alt="FORNOXYS"
              width={48}
              height={48}
              className="h-12 w-auto opacity-90"
            />
          </Link>
          <Link
            href="/"
            className="ml-auto text-[0.8rem] text-text3 no-underline hover:text-c-blue transition-colors"
          >
            ← Home
          </Link>
        </header>

        <div className="mb-10">
          <h1 className="font-syne text-4xl font-extrabold text-text1 tracking-tight leading-tight mb-2">
            Terms of Service
          </h1>
          <p className="font-mono text-[0.72rem] text-text3 tracking-widest">
            Last updated: 2026-04-20
          </p>
        </div>

        <div className="space-y-7 text-[0.9rem] leading-relaxed text-text2">
          <Section title="1. Acceptance">
            By adding Fegod Discord Bot to your server or using any of its
            features, you agree to these Terms of Service. If you do not agree,
            remove the bot from your server.
          </Section>

          <Section title="2. Description of Service">
            Fegod Discord Bot is a webhook gateway and Discord bot operated by
            FORNOXYS. It receives status page events from external providers and
            forwards them as formatted embeds to configured Discord channels.
          </Section>

          <Section title="3. Acceptable Use">
            <p>You agree not to:</p>
            <ul className="list-disc pl-5 mt-2 space-y-1">
              <li>
                Use the bot to distribute spam, malware, or illegal content.
              </li>
              <li>
                Attempt to disrupt, reverse-engineer, or exploit the service.
              </li>
              <li>
                Use the service in violation of Discord&apos;s{" "}
                <a
                  href="https://discord.com/terms"
                  target="_blank"
                  rel="noopener"
                  className="text-c-blue hover:underline"
                >
                  Terms of Service
                </a>
                .
              </li>
            </ul>
          </Section>

          <Section title="4. Availability">
            We strive for high availability but provide no uptime guarantees.
            The service may be interrupted for maintenance, updates, or
            circumstances beyond our control.
          </Section>

          <Section title="5. Modifications">
            We reserve the right to modify or discontinue any part of the
            service at any time. Continued use after changes constitutes
            acceptance of the updated terms.
          </Section>

          <Section title="6. Disclaimer of Warranties">
            The service is provided &quot;as is&quot; without warranties of any
            kind, express or implied. FORNOXYS is not liable for any damages
            arising from your use of the service.
          </Section>

          <Section title="7. Contact">
            Questions? Open an issue on{" "}
            <a
              href="https://github.com/FORNOXYS/Fegod"
              target="_blank"
              rel="noopener"
              className="text-c-blue hover:underline"
            >
              GitHub
            </a>
            .
          </Section>
        </div>

        <div className="mt-12 pt-6 border-t border-border-std">
          <SiteFooter
            links={[
              { href: "/", label: "Home" },
              { href: "/privacy", label: "Privacy Policy" },
              {
                href: "https://github.com/FORNOXYS/Fegod",
                label: "GitHub",
                external: true,
              },
            ]}
          />
        </div>
      </div>
    </main>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section>
      <h2 className="font-syne text-[0.8rem] font-bold text-accent uppercase tracking-widest mb-2">
        {title}
      </h2>
      {typeof children === "string" ? <p>{children}</p> : children}
    </section>
  );
}

import type { Metadata } from "next";
import type { ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import { SiteFooter } from "@/components/site-footer";

export const metadata: Metadata = {
  title: "Privacy Policy — Fegod Discord Bot",
};

export default function PrivacyPage() {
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
            Privacy Policy
          </h1>
          <p className="font-mono text-[0.72rem] text-text3 tracking-widest">
            Last updated: 2026-04-20
          </p>
        </div>

        <div className="space-y-7 text-[0.9rem] leading-relaxed text-text2">
          <Section title="1. Overview">
            FORNOXYS operates Fegod Discord Bot. This policy explains what data
            we collect, how it is used, and your rights regarding that data.
          </Section>

          <Section title="2. Data We Collect">
            <p>
              The bot collects and processes only the minimum data required to
              function:
            </p>
            <ul className="list-disc pl-5 mt-2 space-y-1">
              <li>
                <strong className="text-text1 font-semibold">
                  Discord user ID and username
                </strong>{" "}
                — recorded when a slash command is used, solely to include
                attribution in forwarded messages (e.g. feature requests).
              </li>
              <li>
                <strong className="text-text1 font-semibold">
                  Command input text
                </strong>{" "}
                — the content of{" "}
                <code className="font-mono text-[0.8em] bg-surface text-text1 px-1.5 py-0.5 rounded border border-border-hi">
                  /report
                </code>{" "}
                submissions, forwarded to the configured channel.
              </li>
              <li>
                <strong className="text-text1 font-semibold">
                  Webhook payloads
                </strong>{" "}
                — JSON bodies sent to{" "}
                <code className="font-mono text-[0.8em] bg-surface text-text1 px-1.5 py-0.5 rounded border border-border-hi">
                  POST /webhook/*
                </code>{" "}
                endpoints from external status providers. These are processed in
                memory and not stored.
              </li>
              <li>
                <strong className="text-text1 font-semibold">
                  HTTP access logs
                </strong>{" "}
                — standard request logs (method, path, status code) written to
                the system journal for debugging. No personal data beyond IP
                addresses is retained in logs.
              </li>
            </ul>
          </Section>

          <Section title="3. Data We Do Not Collect">
            <ul className="list-disc pl-5 space-y-1">
              <li>
                Message content from Discord channels (the bot does not read
                messages).
              </li>
              <li>Any data beyond what is listed above.</li>
            </ul>
          </Section>

          <Section title="4. How Data Is Used">
            Data is used exclusively to operate the service — forwarding status
            alerts and feature requests to the configured Discord channels. We
            do not sell, share, or use data for advertising or analytics.
          </Section>

          <Section title="5. Data Retention">
            No user data is stored in a database. Command inputs are forwarded
            to Discord and not retained by the bot. System logs are subject to
            the host&apos;s standard log rotation policy.
          </Section>

          <Section title="6. Third-Party Services">
            <p>The bot interacts with:</p>
            <ul className="list-disc pl-5 mt-2 space-y-1">
              <li>
                <strong className="text-text1 font-semibold">Discord</strong> —
                messages and commands are subject to{" "}
                <a
                  href="https://discord.com/privacy"
                  target="_blank"
                  rel="noopener"
                  className="text-c-blue hover:underline"
                >
                  Discord&apos;s Privacy Policy
                </a>
                .
              </li>
              <li>
                <strong className="text-text1 font-semibold">
                  Atlassian Statuspage
                </strong>{" "}
                — webhook payloads originate from status providers you
                configure.
              </li>
            </ul>
          </Section>

          <Section title="7. Your Rights">
            You may request deletion of any data associated with your Discord
            user ID by opening an issue on{" "}
            <a
              href="https://github.com/FORNOXYS/Fegod"
              target="_blank"
              rel="noopener"
              className="text-c-blue hover:underline"
            >
              GitHub
            </a>{" "}
            or contacting us directly.
          </Section>

          <Section title="8. Changes">
            We may update this policy periodically. Continued use of the bot
            after changes constitutes acceptance of the updated policy.
          </Section>

          <Section title="9. Contact">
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
              { href: "/tos", label: "Terms of Service" },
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

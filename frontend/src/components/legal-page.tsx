import type { ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import { SiteFooter } from "@/components/site-footer";
import { LEGAL_LAST_UPDATED } from "@/lib/constants";

interface FooterLink {
  href: string;
  label: string;
  external?: boolean;
}

interface LegalPageProps {
  title: string;
  /** Defaults to the shared LEGAL_LAST_UPDATED date. */
  lastUpdated?: string;
  children: ReactNode;
  footerLinks: FooterLink[];
}

/** Shared shell for the Terms and Privacy pages (logo header, title block, footer). */
export function LegalPage({
  title,
  lastUpdated = LEGAL_LAST_UPDATED,
  children,
  footerLinks,
}: LegalPageProps) {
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
            {title}
          </h1>
          <p className="font-mono text-[0.72rem] text-text3 tracking-widest">
            Last updated: {lastUpdated}
          </p>
        </div>

        <div className="space-y-7 text-[0.9rem] leading-relaxed text-text2">
          {children}
        </div>

        <div className="mt-12 pt-6 border-t border-border-std">
          <SiteFooter links={footerLinks} />
        </div>
      </div>
    </main>
  );
}

/** A titled section within a legal page. */
export function Section({
  title,
  children,
}: {
  title: string;
  children: ReactNode;
}) {
  return (
    <section>
      <h2 className="font-syne text-[0.8rem] font-bold text-accent uppercase tracking-widest mb-2">
        {title}
      </h2>
      {typeof children === "string" ? <p>{children}</p> : children}
    </section>
  );
}

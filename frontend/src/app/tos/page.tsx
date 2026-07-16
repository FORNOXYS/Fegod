import type { Metadata } from "next";
import { LegalPage, Section } from "@/components/legal-page";
import { GITHUB_URL } from "@/lib/constants";

export const metadata: Metadata = {
  title: "Terms of Service — Fegod Discord Bot",
};

export default function TosPage() {
  return (
    <LegalPage
      title="Terms of Service"
      footerLinks={[
        { href: "/", label: "Home" },
        { href: "/privacy", label: "Privacy Policy" },
        { href: GITHUB_URL, label: "GitHub", external: true },
      ]}
    >
      <Section title="1. Acceptance">
        By adding Fegod Discord Bot to your server or using any of its features,
        you agree to these Terms of Service. If you do not agree, remove the bot
        from your server.
      </Section>

      <Section title="2. Description of Service">
        Fegod Discord Bot is a webhook gateway and Discord bot operated by
        FORNOXYS. It receives status page events from external providers and
        forwards them as formatted embeds to configured Discord channels.
      </Section>

      <Section title="3. Acceptable Use">
        <p>You agree not to:</p>
        <ul className="list-disc pl-5 mt-2 space-y-1">
          <li>Use the bot to distribute spam, malware, or illegal content.</li>
          <li>
            Attempt to disrupt, reverse-engineer, or exploit the service.
          </li>
          <li>
            Use the service in violation of Discord&apos;s{" "}
            <a
              href="https://discord.com/terms"
              target="_blank"
              rel="noopener noreferrer"
              className="text-c-blue hover:underline"
            >
              Terms of Service
            </a>
            .
          </li>
        </ul>
      </Section>

      <Section title="4. Availability">
        We strive for high availability but provide no uptime guarantees. The
        service may be interrupted for maintenance, updates, or circumstances
        beyond our control.
      </Section>

      <Section title="5. Modifications">
        We reserve the right to modify or discontinue any part of the service at
        any time. Continued use after changes constitutes acceptance of the
        updated terms.
      </Section>

      <Section title="6. Disclaimer of Warranties">
        The service is provided &quot;as is&quot; without warranties of any
        kind, express or implied. FORNOXYS is not liable for any damages arising
        from your use of the service.
      </Section>

      <Section title="7. Contact">
        Questions? Open an issue on{" "}
        <a
          href={GITHUB_URL}
          target="_blank"
          rel="noopener noreferrer"
          className="text-c-blue hover:underline"
        >
          GitHub
        </a>
        .
      </Section>
    </LegalPage>
  );
}

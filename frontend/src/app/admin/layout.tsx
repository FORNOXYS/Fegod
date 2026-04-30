"use client";

import { useEffect, useState, type ReactNode } from "react";
import { useRouter, usePathname } from "next/navigation";
import Link from "next/link";
import Image from "next/image";
import {
  Flag,
  Key,
  LogOut,
  ScrollText,
  Settings as SettingsIcon,
  Shield,
  ShieldCheck,
  Users,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { getMe, logout } from "@/lib/auth-fetch";
import { cn } from "@/lib/utils";

const NAV = [
  { href: "/admin/users", label: "Users", icon: Users },
  { href: "/admin/roles", label: "Roles", icon: Shield },
  { href: "/admin/permissions", label: "Permissions", icon: Key },
  { href: "/admin/flags", label: "Feature flags", icon: Flag },
  { href: "/admin/settings", label: "Settings", icon: SettingsIcon },
  { href: "/admin/audit", label: "Audit log", icon: ScrollText },
];

export default function AdminLayout({ children }: { children: ReactNode }) {
  const router = useRouter();
  const pathname = usePathname();
  const [user, setUser] = useState<AuthUser | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    getMe()
      .then((u) => {
        if (cancelled) return;
        if (!u) {
          router.replace("/login");
          return;
        }
        setUser(u);
        setLoading(false);
      })
      .catch(() => {
        if (!cancelled) router.replace("/login");
      });
    return () => {
      cancelled = true;
    };
  }, [router]);

  async function handleLogout() {
    await logout();
    router.replace("/login");
  }

  if (loading || !user) {
    return (
      <main className="min-h-screen flex items-center justify-center">
        <div className="text-text2 font-mono text-[0.85rem]">Loading...</div>
      </main>
    );
  }

  return (
    <div className="min-h-screen flex">
      <aside className="w-60 border-r border-border-std bg-surface flex flex-col shrink-0">
        <div className="px-5 py-5 border-b border-border-std">
          <Link href="/" className="flex items-center gap-2">
            <Image
              src="/assets/logo-icon.png"
              alt="Fegod"
              width={28}
              height={28}
            />
            <span className="font-syne font-extrabold text-text1 text-[0.95rem] tracking-tight">
              Fegod admin
            </span>
          </Link>
        </div>

        <nav className="flex-1 px-3 py-4 flex flex-col gap-0.5">
          {NAV.map(({ href, label, icon: Icon }) => {
            const active =
              pathname === href || pathname?.startsWith(`${href}/`);
            return (
              <Link
                key={href}
                href={href}
                className={cn(
                  "flex items-center gap-2.5 px-3 py-2 rounded-[8px] text-[0.82rem]",
                  "transition-colors duration-150 font-syne font-bold",
                  active
                    ? "bg-accent/10 text-accent border border-accent/25"
                    : "text-text2 hover:text-text1 hover:bg-elevated border border-transparent",
                )}
              >
                <Icon size={14} />
                {label}
              </Link>
            );
          })}
        </nav>

        <div className="px-3 py-3 border-t border-border-std">
          <div className="flex items-center gap-2.5 px-2 py-2 mb-1">
            {user.avatar_url ? (
              <Image
                src={user.avatar_url}
                alt={user.display_name ?? user.username ?? "user"}
                width={28}
                height={28}
                className="rounded-full border border-border-hi"
              />
            ) : (
              <div className="w-7 h-7 rounded-full bg-elevated border border-border-hi flex items-center justify-center text-text1 font-syne font-bold text-[0.7rem]">
                {(user.display_name ?? user.username ?? "?")
                  .slice(0, 1)
                  .toUpperCase()}
              </div>
            )}
            <div className="flex-1 min-w-0">
              <div className="text-[0.78rem] text-text1 font-syne font-bold truncate">
                {user.display_name ?? user.username ?? `#${user.id}`}
              </div>
              <div className="flex items-center gap-1 text-[0.65rem] font-mono text-text3">
                {user.is_superuser ? (
                  <>
                    <ShieldCheck size={9} className="text-accent" />
                    superuser
                  </>
                ) : (
                  "member"
                )}
              </div>
            </div>
          </div>
          <Button
            variant="elevated"
            size="sm"
            onClick={handleLogout}
            className="w-full"
          >
            <LogOut size={11} />
            Sign out
          </Button>
        </div>
      </aside>

      <main className="flex-1 px-10 py-9 overflow-auto">{children}</main>
    </div>
  );
}

"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import Image from "next/image";
import { LogOut, Shield, ShieldCheck } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardBody, CardCap } from "@/components/ui/card";
import { getMe, logout } from "@/lib/auth-fetch";

export default function AdminPage() {
  const router = useRouter();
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
      <main className="min-h-screen flex items-center justify-center px-4 py-8">
        <div className="text-text2 font-mono text-[0.85rem]">Loading...</div>
      </main>
    );
  }

  return (
    <main className="min-h-screen flex items-center justify-center px-4 py-8">
      <div className="w-full max-w-[580px] animate-rise">
        <Card>
          <CardCap />
          <CardBody className="px-10 pt-9 pb-8">
            <header className="flex items-start justify-between gap-4 mb-6">
              <div className="flex items-center gap-3">
                {user.avatar_url ? (
                  <Image
                    src={user.avatar_url}
                    alt={user.display_name ?? user.username ?? "user"}
                    width={48}
                    height={48}
                    className="rounded-full border border-border-hi"
                  />
                ) : (
                  <div className="w-12 h-12 rounded-full bg-elevated border border-border-hi flex items-center justify-center text-text1 font-syne font-bold">
                    {(user.display_name ?? user.username ?? "?")
                      .slice(0, 1)
                      .toUpperCase()}
                  </div>
                )}
                <div>
                  <h1 className="font-syne text-[1.2rem] font-extrabold text-text1 tracking-tight">
                    {user.display_name ?? user.username ?? `user #${user.id}`}
                  </h1>
                  <div className="flex items-center gap-1.5 mt-1">
                    {user.is_superuser ? (
                      <Badge variant="version">
                        <ShieldCheck size={11} />
                        superuser
                      </Badge>
                    ) : (
                      <Badge variant="loop">
                        <Shield size={11} />
                        member
                      </Badge>
                    )}
                  </div>
                </div>
              </div>
              <Button
                variant="elevated"
                size="sm"
                onClick={handleLogout}
                className="shrink-0"
              >
                <LogOut size={12} />
                Sign out
              </Button>
            </header>

            <div className="border-t border-border-std pt-6">
              <h2 className="font-syne text-[0.95rem] font-bold text-text1 mb-2">
                Admin panel
              </h2>
              <p className="text-[0.85rem] leading-relaxed text-text2 mb-4">
                You&apos;re signed in. The full admin panel — users, roles,
                permissions, feature flags, and settings — is coming in the
                next milestone.
              </p>
              <div className="bg-elevated border border-border-hi rounded-[10px] p-4 font-mono text-[0.75rem] text-text2 leading-relaxed">
                <div>id: {user.id}</div>
                <div>username: {user.username ?? "—"}</div>
                <div>email: {user.email ?? "—"}</div>
              </div>
            </div>
          </CardBody>
        </Card>
      </div>
    </main>
  );
}

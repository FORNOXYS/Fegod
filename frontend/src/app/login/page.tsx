"use client";

import { Suspense, useState } from "react";
import Image from "next/image";
import { useRouter, useSearchParams } from "next/navigation";
import { LogIn, ShieldAlert, UserPlus } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Card, CardBody, CardCap } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { backend_url } from "@/lib/backend";
import {
  useLoginMutation,
  useRegisterMutation,
} from "@/services/endpoints/auth-endpoints";

const ERROR_MESSAGES: Record<string, string> = {
  provider_error: "The OAuth provider returned an error.",
  missing_params: "OAuth callback was missing required parameters.",
  state_missing: "Your sign-in session expired. Please try again.",
  state_mismatch: "The OAuth state did not match. Please try again.",
  not_allowed: "Your account is not authorized to sign in here.",
  oauth_failed: "OAuth sign-in failed. Please try again.",
};

function LoginInner() {
  const router = useRouter();
  const params = useSearchParams();
  const initialErr = params.get("error");

  const [mode, setMode] = useState<"login" | "register">("login");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [err, setErr] = useState<string | null>(
    initialErr ? (ERROR_MESSAGES[initialErr] ?? initialErr) : null,
  );

  const [login, loginState] = useLoginMutation();
  const [register, registerState] = useRegisterMutation();
  const submitting = loginState.isLoading || registerState.isLoading;

  async function submit() {
    setErr(null);
    try {
      const trigger = mode === "login" ? login : register;
      await trigger({ username, password }).unwrap();
      router.push("/admin");
    } catch (e) {
      const fetchErr = e as { status?: number; data?: AuthErrorBody };
      setErr(
        fetchErr?.data?.message ??
          (fetchErr?.status
            ? `request failed (${fetchErr.status})`
            : "unexpected error"),
      );
    }
  }

  return (
    <main className="min-h-screen flex items-center justify-center px-4 py-8">
      <div className="w-full max-w-[440px] animate-rise">
        <Card>
          <CardCap />
          <CardBody className="px-10 pt-9 pb-8">
            <header className="text-center mb-7">
              <Image
                className="w-[88px] mx-auto mb-3 drop-shadow-[0_0_28px_rgba(240,136,62,0.12)]"
                src="/assets/logo.png"
                alt="FORNOXYS"
                width={88}
                height={88}
              />
              <h1 className="font-syne text-[1.4rem] font-extrabold text-text1 tracking-tight">
                Sign in to Fegod
              </h1>
              <p className="text-[0.82rem] leading-relaxed text-text2 mt-2">
                {mode === "login"
                  ? "Authenticate to access the admin panel and APIs."
                  : "Bootstrap admins or invited users can register here."}
              </p>
            </header>

            {err && (
              <div className="flex items-start gap-2 mb-5 px-3.5 py-2.5 bg-c-red/10 border border-c-red/30 rounded-[10px]">
                <ShieldAlert size={14} className="text-c-red mt-0.5 shrink-0" />
                <span className="text-[0.78rem] text-c-red font-mono leading-relaxed">
                  {err}
                </span>
              </div>
            )}

            <div className="flex flex-col gap-2.5 mb-5">
              <Button asChild variant="elevated" className="w-full">
                <a href={`${backend_url}/api/auth/login/discord`}>
                  Continue with Discord
                </a>
              </Button>
              <Button asChild variant="elevated" className="w-full">
                <a href={`${backend_url}/api/auth/login/github`}>
                  Continue with GitHub
                </a>
              </Button>
            </div>

            <div className="flex items-center gap-3 mb-5">
              <hr className="flex-1 border-0 border-t border-border-std" />
              <span className="text-[0.7rem] font-mono uppercase tracking-widest text-text3">
                or
              </span>
              <hr className="flex-1 border-0 border-t border-border-std" />
            </div>

            <form
              onSubmit={(e) => {
                e.preventDefault();
                void submit();
              }}
              className="flex flex-col gap-3 mb-4"
            >
              <Input
                placeholder="username"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                autoComplete="username"
                required
              />
              <Input
                type="password"
                placeholder="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                autoComplete={
                  mode === "login" ? "current-password" : "new-password"
                }
                required
                minLength={mode === "register" ? 8 : undefined}
              />
              <Button type="submit" disabled={submitting} className="w-full">
                {mode === "login" ? (
                  <LogIn size={13} />
                ) : (
                  <UserPlus size={13} />
                )}
                {submitting ? "..." : mode === "login" ? "Sign in" : "Register"}
              </Button>
            </form>

            <button
              type="button"
              onClick={() => {
                setErr(null);
                setMode(mode === "login" ? "register" : "login");
              }}
              className="block w-full text-center text-[0.78rem] text-text2 hover:text-accent transition-colors"
            >
              {mode === "login"
                ? "Need to bootstrap an admin? Register →"
                : "← Back to sign in"}
            </button>
          </CardBody>
        </Card>
      </div>
    </main>
  );
}

export default function LoginPage() {
  return (
    <Suspense fallback={null}>
      <LoginInner />
    </Suspense>
  );
}

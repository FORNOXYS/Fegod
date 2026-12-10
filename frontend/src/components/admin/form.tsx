"use client";

import type { ReactNode } from "react";
import { Toggle } from "./toggle";

export function Field({
  label,
  hint,
  children,
}: {
  label: string;
  hint?: string;
  children: ReactNode;
}) {
  return (
    <label className="block">
      <span className="block text-[0.78rem] font-syne font-bold text-text1 mb-1.5">
        {label}
      </span>
      {children}
      {hint && (
        <span className="block text-[0.7rem] text-text3 font-mono mt-1.5">
          {hint}
        </span>
      )}
    </label>
  );
}

export function ToggleRow({
  label,
  description,
  checked,
  onChange,
}: {
  label: string;
  description?: string;
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <div className="flex items-start gap-3 py-1">
      <Toggle checked={checked} onChange={onChange} />
      <div>
        <div className="text-[0.82rem] text-text1 font-syne font-bold">
          {label}
        </div>
        {description && (
          <div className="text-[0.72rem] text-text3">{description}</div>
        )}
      </div>
    </div>
  );
}

export function ErrorBanner({ message }: { message: string | null }) {
  if (!message) return null;
  return (
    <div className="text-c-red text-[0.78rem] font-mono px-3 py-2 bg-c-red/10 border border-c-red/30 rounded-[8px]">
      {message}
    </div>
  );
}

export function extractError(e: unknown): string {
  if (typeof e === "object" && e !== null) {
    const maybe = e as { data?: { message?: string }; status?: number };
    if (maybe.data?.message) return maybe.data.message;
    if (maybe.status) return `request failed (${maybe.status})`;
  }
  return e instanceof Error ? e.message : "unexpected error";
}

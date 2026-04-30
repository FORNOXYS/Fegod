import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

export function DataTable({ children }: { children: ReactNode }) {
  return (
    <div className="border border-border-std rounded-[12px] overflow-hidden bg-surface">
      <table className="w-full text-left text-[0.82rem]">{children}</table>
    </div>
  );
}

export function TableHead({ children }: { children: ReactNode }) {
  return (
    <thead className="bg-elevated border-b border-border-std">
      <tr>{children}</tr>
    </thead>
  );
}

export function Th({
  children,
  className,
}: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <th
      className={cn(
        "px-4 py-3 text-[0.7rem] uppercase tracking-widest text-text3 font-mono font-bold",
        className,
      )}
    >
      {children}
    </th>
  );
}

export function TBody({ children }: { children: ReactNode }) {
  return <tbody>{children}</tbody>;
}

export function Tr({
  children,
  onClick,
  className,
}: {
  children: ReactNode;
  onClick?: () => void;
  className?: string;
}) {
  return (
    <tr
      onClick={onClick}
      className={cn(
        "border-b border-border-std last:border-b-0",
        onClick && "cursor-pointer hover:bg-elevated transition-colors",
        className,
      )}
    >
      {children}
    </tr>
  );
}

export function Td({
  children,
  className,
}: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <td className={cn("px-4 py-3 text-text1 align-middle", className)}>
      {children}
    </td>
  );
}

export function EmptyState({ message }: { message: string }) {
  return (
    <div className="border border-dashed border-border-hi rounded-[12px] py-12 text-center text-text2 text-[0.85rem] font-mono">
      {message}
    </div>
  );
}

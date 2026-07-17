"use client";

import { useCallback, useEffect, useState } from "react";
import { Pause, Play, Repeat, SkipForward, Square } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { CardBody, CardCap } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { SiteFooter } from "@/components/site-footer";
import { cn } from "@/lib/utils";
import {
  useGetNowPlayingQuery,
  useMusicActionMutation,
} from "@/services/endpoints/music-endpoints";
import { backendUrl } from "@/lib/backend";
import { GUILD_ID_KEY } from "@/lib/constants";
import type { MusicAction } from "@/types/api";

export default function MusicClient() {
  const [inputValue, setInputValue] = useState("");
  const [guildId, setGuildId] = useState<string | null>(null);
  const [validationError, setValidationError] = useState<string | null>(null);

  const { data, error: queryError } = useGetNowPlayingQuery(guildId ?? "", {
    skip: guildId === null,
    pollingInterval: 3000,
  });

  const [musicAction, { error: actionError }] = useMusicActionMutation();

  const connect = useCallback(
    (id?: string) => {
      const raw = (id ?? inputValue).trim();
      if (!raw) return;
      if (!/^\d+$/.test(raw)) {
        setValidationError("Guild ID must be a number.");
        return;
      }
      localStorage.setItem(GUILD_ID_KEY, raw);
      setGuildId(raw);
      setValidationError(null);
    },
    [inputValue],
  );

  useEffect(() => {
    const fromUrl = new URLSearchParams(window.location.search).get("guild");
    const saved = fromUrl ?? localStorage.getItem(GUILD_ID_KEY);
    if (saved) {
      setInputValue(saved);
      connect(saved);
    }
    // run once on mount
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const action = (type: MusicAction) => {
    if (!guildId) return;
    musicAction({ guildId, action: type });
  };

  let error: string | null = null;
  if (validationError) {
    error = validationError;
  } else if (queryError) {
    error =
      "status" in queryError && typeof queryError.status === "number"
        ? `Server error ${queryError.status}`
        : "Could not reach the bot server.";
  } else if (actionError) {
    if ("data" in actionError) {
      const body = actionError.data as { error?: string } | undefined;
      if (body?.error) error = body.error;
    }
    if (!error) {
      error =
        "status" in actionError && typeof actionError.status === "number"
          ? `Action failed (${actionError.status})`
          : "Request failed.";
    }
  }

  const playing = !!data?.playing && !data?.paused;
  const paused = !!data?.playing && !!data?.paused;
  const hasTrack = !!data?.track;
  const loopMode = data?.loop_mode ?? "off";

  const statusVariant = playing ? "playing" : paused ? "paused" : "idle";
  const statusText = playing ? "Playing" : paused ? "Paused" : "Idle";

  return (
    <main className="min-h-screen flex flex-col items-center justify-center px-4 py-6 gap-4">
      <h1 className="font-syne text-2xl font-extrabold text-text1 tracking-tight text-center animate-rise-fast">
        Music Control
      </h1>

      {/* Guild ID bar */}
      <div className="flex flex-col gap-1.5 w-full max-w-[500px] animate-rise-fast">
        <div className="flex gap-2 items-center">
          <Input
            value={inputValue}
            onChange={(e) => setInputValue(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && connect()}
            placeholder="Guild ID (server snowflake)"
            aria-label="Guild ID (server snowflake)"
            inputMode="numeric"
          />
          <Button
            variant="primary"
            onClick={() => connect()}
            className="shrink-0 px-[18px] py-2.5"
          >
            Connect
          </Button>
        </div>
        <p className="text-[12px] text-text2 px-1">
          Use <code className="text-text1">/music web</code> in Discord to get a
          pre-filled link, or enable <strong>Developer Mode</strong> (User
          Settings → Advanced), then right-click your server icon and choose{" "}
          <strong>Copy Server ID</strong>.
        </p>
      </div>

      {/* Error bar */}
      {error && (
        <div className="w-full max-w-[500px] bg-[rgba(127,29,29,0.3)] border border-[rgba(185,28,28,0.3)] rounded-[10px] text-[#fca5a5] text-[13px] px-3.5 py-2.5 text-center animate-rise-fast">
          {error}
        </div>
      )}

      {/* Player card */}
      <div className="w-full max-w-[500px] animate-rise">
        <CardCap />
        <CardBody className="px-[26px] py-7 flex flex-col gap-5">
          {/* Status row */}
          <div className="flex items-center justify-between gap-2">
            <Badge variant={statusVariant}>
              <span
                className={cn(
                  "w-1.5 h-1.5 rounded-full bg-current",
                  playing && "animate-pulse-dot",
                )}
              />
              {statusText}
            </Badge>
            <Badge variant={loopMode !== "off" ? "loopActive" : "loop"}>
              {loopMode === "track"
                ? "Loop: Track"
                : loopMode === "queue"
                  ? "Loop: Queue"
                  : "Loop: Off"}
            </Badge>
          </div>

          {/* Track info */}
          <div className="flex flex-col gap-1">
            {!data?.track ? (
              <p className="text-center text-text2 text-sm py-3">
                {guildId
                  ? "Nothing is playing right now."
                  : "Enter your server ID above to connect."}
              </p>
            ) : (
              <>
                <div className="font-syne text-[19px] font-bold text-text1 leading-tight overflow-hidden text-ellipsis whitespace-nowrap">
                  {data.track.uri ? (
                    <a
                      href={data.track.uri}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="text-text1 no-underline hover:text-accent-hover transition-colors"
                    >
                      {data.track.title}
                    </a>
                  ) : (
                    data.track.title
                  )}
                </div>
                <div className="text-sm text-text2">{data.track.author}</div>
              </>
            )}
          </div>

          {/* Progress bar */}
          {data?.track && !data.track.is_stream && (
            <div className="flex flex-col gap-1.5">
              <div className="bg-elevated rounded-full h-[5px] overflow-hidden">
                <div
                  className="bg-accent rounded-full h-full transition-[width] duration-500 linear"
                  style={{
                    width:
                      data.track.length_ms > 0
                        ? `${Math.min(100, (data.track.position_ms / data.track.length_ms) * 100)}%`
                        : "0%",
                  }}
                />
              </div>
              <div className="flex justify-between font-mono text-[13px] text-text2">
                <span>{data.track.position_fmt}</span>
                <span>{data.track.length_fmt}</span>
              </div>
            </div>
          )}

          {/* Controls */}
          <div className="flex gap-2">
            <Button
              variant="elevated"
              className={cn(
                "flex-1 py-[13px]",
                paused && "border-c-green/40 text-c-green",
              )}
              disabled={!hasTrack}
              onClick={() => action("pause")}
            >
              {paused ? <Play size={14} /> : <Pause size={14} />}
              {paused ? "Resume" : "Pause"}
            </Button>
            <Button
              variant="elevated"
              className="flex-1 py-[13px]"
              disabled={!hasTrack}
              onClick={() => action("skip")}
            >
              <SkipForward size={14} />
              Skip
            </Button>
            <Button
              variant="destructive"
              className="flex-1 py-[13px]"
              disabled={!hasTrack}
              onClick={() => action("stop")}
            >
              <Square size={14} />
              Stop
            </Button>
            <Button
              variant="elevated"
              className={cn(
                "flex-1 py-[13px]",
                loopMode !== "off" && "border-accent/40 text-accent",
              )}
              disabled={!data?.playing}
              onClick={() => action("loop")}
            >
              <Repeat size={14} />
              Loop
            </Button>
          </div>
        </CardBody>
      </div>

      <SiteFooter
        links={[
          { href: "/", label: "Home" },
          { href: `${backendUrl}/api/health`, label: "Health" },
          { href: `${backendUrl}/api/docs`, label: "API Docs" },
        ]}
      />
    </main>
  );
}

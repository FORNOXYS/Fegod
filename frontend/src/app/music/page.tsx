'use client'

import { useCallback, useEffect, useRef, useState } from 'react'
import { Pause, Play, Repeat, SkipForward, Square } from 'lucide-react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardCap } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { SiteFooter } from '@/components/site-footer'
import { cn } from '@/lib/utils'

type LoopMode = 'off' | 'track' | 'queue'

interface TrackInfo {
  title: string
  author: string
  uri: string | null
  length_ms: number
  position_ms: number
  length_fmt: string
  position_fmt: string
  is_stream: boolean
}

interface NowPlayingData {
  playing: boolean
  paused: boolean
  loop_mode: LoopMode
  track: TrackInfo | null
}

function escHtml(str: string) {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

export default function MusicPage() {
  const [inputValue, setInputValue] = useState('')
  const [guildId, setGuildId] = useState<string | null>(null)
  const [data, setData] = useState<NowPlayingData | null>(null)
  const [error, setError] = useState<string | null>(null)
  const timerRef = useRef<ReturnType<typeof setInterval> | null>(null)

  const poll = useCallback(async (id: string) => {
    try {
      const res = await fetch(`/api/music/${id}/now-playing`)
      if (!res.ok) {
        setError(`Server error ${res.status}`)
        return
      }
      setError(null)
      setData(await res.json())
    } catch {
      setError('Could not reach the bot server.')
    }
  }, [])

  const connect = useCallback(
    (id?: string) => {
      const raw = (id ?? inputValue).trim()
      if (!raw) return
      if (!/^\d+$/.test(raw)) {
        setError('Guild ID must be a number.')
        return
      }
      if (timerRef.current) clearInterval(timerRef.current)
      localStorage.setItem('fegod_guild_id', raw)
      setGuildId(raw)
      setError(null)
      poll(raw)
      timerRef.current = setInterval(() => poll(raw), 3000)
    },
    [inputValue, poll],
  )

  useEffect(() => {
    const fromUrl = new URLSearchParams(window.location.search).get('guild')
    const saved = fromUrl ?? localStorage.getItem('fegod_guild_id')
    if (saved) {
      setInputValue(saved)
      connect(saved)
    }
    return () => {
      if (timerRef.current) clearInterval(timerRef.current)
    }
    // run once on mount
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  const action = async (type: 'pause' | 'skip' | 'stop' | 'loop') => {
    if (!guildId) return
    try {
      const res = await fetch(`/api/music/${guildId}/${type}`, { method: 'POST' })
      if (!res.ok) {
        const body = await res.json().catch(() => ({}))
        setError((body as { error?: string }).error ?? `Action failed (${res.status})`)
        return
      }
      setError(null)
      await poll(guildId)
    } catch {
      setError('Request failed.')
    }
  }

  const playing = !!data?.playing && !data?.paused
  const paused = !!data?.playing && !!data?.paused
  const hasTrack = !!data?.track
  const loopMode = data?.loop_mode ?? 'off'

  const statusVariant = playing ? 'playing' : paused ? 'paused' : 'idle'
  const statusText = playing ? 'Playing' : paused ? 'Paused' : 'Idle'

  return (
    <main className="min-h-screen flex flex-col items-center justify-center px-4 py-6 gap-4">
      {/* Guild ID bar */}
      <div className="flex flex-col gap-1.5 w-full max-w-[500px] animate-rise-fast">
        <div className="flex gap-2 items-center">
          <Input
            value={inputValue}
            onChange={(e) => setInputValue(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && connect()}
            placeholder="Guild ID (server snowflake)"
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
          Use <code className="text-text1">/music web</code> in Discord to get a pre-filled link, or
          enable <strong>Developer Mode</strong> (User Settings → Advanced), then right-click your
          server icon and choose <strong>Copy Server ID</strong>.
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
                  'w-1.5 h-1.5 rounded-full bg-current',
                  playing && 'animate-pulse-dot',
                )}
              />
              {statusText}
            </Badge>
            <Badge variant={loopMode !== 'off' ? 'loopActive' : 'loop'}>
              {loopMode === 'track' ? 'Loop: Track' : loopMode === 'queue' ? 'Loop: Queue' : 'Loop: Off'}
            </Badge>
          </div>

          {/* Track info */}
          <div className="flex flex-col gap-1">
            {!data?.track ? (
              <p className="text-center text-text2 text-sm py-3">
                {guildId ? 'Nothing is playing right now.' : 'Enter your server ID above to connect.'}
              </p>
            ) : (
              <>
                <div className="font-syne text-[19px] font-bold text-text1 leading-tight overflow-hidden text-ellipsis whitespace-nowrap">
                  {data.track.uri ? (
                    <a
                      href={escHtml(data.track.uri)}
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
                        : '0%',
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
              variant={paused ? 'elevated' : 'elevated'}
              className={cn('flex-1 py-[13px]', paused && 'border-c-green/40 text-c-green')}
              disabled={!hasTrack}
              onClick={() => action('pause')}
            >
              {paused ? <Play size={14} /> : <Pause size={14} />}
              {paused ? 'Resume' : 'Pause'}
            </Button>
            <Button
              variant="elevated"
              className="flex-1 py-[13px]"
              disabled={!hasTrack}
              onClick={() => action('skip')}
            >
              <SkipForward size={14} />
              Skip
            </Button>
            <Button
              variant="destructive"
              className="flex-1 py-[13px]"
              disabled={!hasTrack}
              onClick={() => action('stop')}
            >
              <Square size={14} />
              Stop
            </Button>
            <Button
              variant="elevated"
              className={cn(
                'flex-1 py-[13px]',
                loopMode !== 'off' && 'border-accent/40 text-accent',
              )}
              disabled={!data?.playing}
              onClick={() => action('loop')}
            >
              <Repeat size={14} />
              Loop
            </Button>
          </div>
        </CardBody>
      </div>

      <SiteFooter
        links={[
          { href: '/', label: 'Home' },
          { href: '/api/health', label: 'Health' },
          { href: '/api/redoc', label: 'API Docs' },
        ]}
      />
    </main>
  )
}

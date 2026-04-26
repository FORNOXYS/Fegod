import type { Config } from 'tailwindcss'

const config: Config = {
  content: [
    './src/pages/**/*.{js,ts,jsx,tsx,mdx}',
    './src/components/**/*.{js,ts,jsx,tsx,mdx}',
    './src/app/**/*.{js,ts,jsx,tsx,mdx}',
  ],
  theme: {
    extend: {
      colors: {
        bg: '#0d1117',
        surface: '#161b22',
        elevated: '#252d38',
        'border-std': '#21262d',
        'border-hi': '#30363d',
        accent: {
          DEFAULT: '#f0883e',
          hover: '#f79a55',
          dim: 'rgba(240,136,62,0.10)',
          glow: 'rgba(240,136,62,0.18)',
        },
        'c-blue': '#58a6ff',
        text1: '#f0f6fc',
        text2: '#8b949e',
        text3: '#7d8590',
        'c-green': '#22c55e',
        'c-red': '#ef4444',
        'c-amber': '#f59e0b',
      },
      fontFamily: {
        syne: ['var(--font-syne)', 'system-ui', 'sans-serif'],
        mono: ['var(--font-jetbrains)', 'monospace'],
      },
      keyframes: {
        rise: {
          from: { opacity: '0', transform: 'translateY(20px)' },
          to: { opacity: '1', transform: 'translateY(0)' },
        },
        'pulse-dot': {
          '0%, 100%': { opacity: '1' },
          '50%': { opacity: '0.3' },
        },
      },
      animation: {
        rise: 'rise 0.55s cubic-bezier(0.22, 1, 0.36, 1) both',
        'rise-fast': 'rise 0.5s cubic-bezier(0.22, 1, 0.36, 1) both',
        'pulse-dot': 'pulse-dot 1.4s ease-in-out infinite',
      },
    },
  },
  plugins: [],
}

export default config

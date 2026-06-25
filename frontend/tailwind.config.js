/** @type {import('tailwindcss').Config} */
module.exports = {
  content: [
    "./src/**/*.{rs,html,js}",
    "./dist/**/*.html",
  ],
  theme: {
    extend: {
      colors: {
        'ai-dark': '#0B0D17',
        'ai-card': '#141726',
        'ai-purple': '#A855F7',
        'ai-blue': '#3B82F6',
        'ai-cyan': '#22D3EE',
        'ai-accent': '#6366F1',
      },
      backgroundImage: {
        'ai-gradient': 'linear-gradient(135deg, #141726 0%, #0B0D17 100%)',
        'glow-purple': 'radial-gradient(circle, rgba(168, 85, 247, 0.15) 0%, transparent 70%)',
        'glow-blue': 'radial-gradient(circle, rgba(59, 130, 246, 0.15) 0%, transparent 70%)',
      },
      animation: {
        'pulse-slow': 'pulse 4s cubic-bezier(0.4, 0, 0.6, 1) infinite',
        'float': 'float 6s ease-in-out infinite',
      },
      keyframes: {
        float: {
          '0%, 100%': { transform: 'translateY(0)' },
          '50%': { transform: 'translateY(-10px)' },
        }
      }
    },
  },
  plugins: [],
}

/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        sentinela: {
          bg: '#0B1120',
          bgSecondary: '#111827',
          surface: '#182235',
          surfaceHover: '#1F2C44',
          border: '#263449',
          blue: '#3B82F6',
          blueLight: '#60A5FA',
          text: '#F8FAFC',
          textMuted: '#94A3B8',
          green: '#22C55E',
          yellow: '#EAB308',
          orange: '#F97316',
          red: '#EF4444',
          gray: '#64748B',
        },
      },
      fontFamily: {
        sans: ['Inter', 'Geist', 'Roboto', 'system-ui', '-apple-system', 'sans-serif'],
      },
    },
  },
  plugins: [],
};

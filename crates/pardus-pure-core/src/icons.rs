//! Original colorful Pixel-style circular SVG icons (64x64 viewBox) and abstract vector wallpaper.
//! Symbolic icons are strictly reserved for the top status bar and quick settings shade.

const WALLPAPER_PIXEL_DARK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 853" preserveAspectRatio="xMidYMid slice">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="0.4" y2="1">
      <stop offset="0%" stop-color="#080C14"/>
      <stop offset="52%" stop-color="#0D1424"/>
      <stop offset="100%" stop-color="#0B111E"/>
    </linearGradient>
    <radialGradient id="amberGlow" cx="0.78" cy="0.22" r="0.55">
      <stop offset="0%" stop-color="#F5A623" stop-opacity="0.34"/>
      <stop offset="55%" stop-color="#D97706" stop-opacity="0.10"/>
      <stop offset="100%" stop-color="#080C14" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="indigoGlow" cx="0.18" cy="0.58" r="0.62">
      <stop offset="0%" stop-color="#3B82F6" stop-opacity="0.28"/>
      <stop offset="60%" stop-color="#1E3A8A" stop-opacity="0.10"/>
      <stop offset="100%" stop-color="#080C14" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="silk1" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#1E293B" stop-opacity="0.88"/>
      <stop offset="50%" stop-color="#312E81" stop-opacity="0.56"/>
      <stop offset="100%" stop-color="#0F172A" stop-opacity="0.92"/>
    </linearGradient>
    <linearGradient id="silk2" x1="0.1" y1="0.2" x2="0.9" y2="0.85">
      <stop offset="0%" stop-color="#1E3A8A" stop-opacity="0.45"/>
      <stop offset="65%" stop-color="#0F172A" stop-opacity="0.85"/>
      <stop offset="100%" stop-color="#080C14" stop-opacity="0.95"/>
    </linearGradient>
    <linearGradient id="goldRibbon" x1="0" y1="0" x2="1" y2="0.6">
      <stop offset="0%" stop-color="#F5A623" stop-opacity="0.0"/>
      <stop offset="45%" stop-color="#F5A623" stop-opacity="0.42"/>
      <stop offset="75%" stop-color="#FBBF24" stop-opacity="0.26"/>
      <stop offset="100%" stop-color="#D97706" stop-opacity="0.0"/>
    </linearGradient>
    <linearGradient id="goldRibbon2" x1="0.1" y1="0.9" x2="0.9" y2="0.1">
      <stop offset="0%" stop-color="#D97706" stop-opacity="0.0"/>
      <stop offset="50%" stop-color="#F5A623" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#FDE68A" stop-opacity="0.0"/>
    </linearGradient>
  </defs>

  <rect width="480" height="853" fill="url(#bg)"/>
  <rect width="480" height="853" fill="url(#indigoGlow)"/>
  <rect width="480" height="853" fill="url(#amberGlow)"/>

  <!-- Flowing Pixel silk wave layers -->
  <path d="M-40,190 C110,95 260,310 520,165 L520,890 L-40,890 Z" fill="url(#silk1)"/>
  <path d="M-40,380 C150,275 310,490 520,340 L520,890 L-40,890 Z" fill="url(#silk2)"/>
  <path d="M-40,610 C130,520 330,700 520,575 L520,890 L-40,890 Z" fill="#0B111E" opacity="0.88"/>

  <!-- Subtle luminous silk edge strokes & amber ribbons -->
  <path d="M-30,210 C120,115 265,325 510,175 C320,350 130,155 -30,255 Z" fill="url(#goldRibbon)"/>
  <path d="M-20,540 C160,440 315,630 510,485 C330,665 155,495 -20,580 Z" fill="url(#goldRibbon2)"/>
  <path d="M-40,380 C150,275 310,490 520,340" fill="none" stroke="rgba(148, 163, 184, 0.14)" stroke-width="1.5"/>
  <path d="M-40,190 C110,95 260,310 520,165" fill="none" stroke="rgba(245, 166, 35, 0.22)" stroke-width="1.4"/>
</svg>"##;

const ICON_PHONE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#34D399"/>
      <stop offset="100%" stop-color="#059669"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <path d="M22.5 17.5c-1.8 0-3.5 1.4-3.8 3.2-.6 4 .7 9.7 5.7 16.3 5 6.6 10.6 9.2 14.8 9.6 1.8.2 3.5-1.2 3.9-3l1-4.3c.3-1.4-.5-2.8-1.9-3.2l-4.9-1.4c-1.2-.3-2.5.1-3.2 1.1l-1.5 2c-3.1-1.6-6-4.7-7.7-8l2.2-1.4c1.1-.7 1.6-2 1.3-3.2l-1.3-5c-.3-1.4-1.6-2.5-3-2.6l-1.6-.1z" fill="#FFFFFF"/>
</svg>"##;

const ICON_MESSAGES: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#38BDF8"/>
      <stop offset="100%" stop-color="#1D4ED8"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <path d="M17 22c0-3.3 2.7-6 6-6h18c3.3 0 6 2.7 6 6v14c0 3.3-2.7 6-6 6H27l-8 6.5c-.7.6-1.8.1-1.8-.9V42H17V22z" fill="#FFFFFF"/>
  <circle cx="25.5" cy="29" r="2.4" fill="#1D4ED8"/>
  <circle cx="32" cy="29" r="2.4" fill="#F5A623"/>
  <circle cx="38.5" cy="29" r="2.4" fill="#1D4ED8"/>
</svg>"##;

const ICON_BROWSER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#FFFFFF"/>
      <stop offset="100%" stop-color="#E2E8F0"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <circle cx="32" cy="32" r="20" fill="#2563EB"/>
  <circle cx="32" cy="32" r="14" fill="none" stroke="#93C5FD" stroke-width="1.8" opacity="0.7"/>
  <polygon points="41,20 35.5,35.5 23,44 28.5,28.5" fill="#FFFFFF"/>
  <polygon points="41,20 35.5,35.5 28.5,28.5" fill="#F5A623"/>
  <circle cx="32" cy="32" r="2.5" fill="#1E3A8A"/>
</svg>"##;

const ICON_SETTINGS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#64748B"/>
      <stop offset="100%" stop-color="#334155"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <path d="M35.2 14h-6.4l-1.1 4.2a13.5 13.5 0 0 0-3.2 1.3l-3.8-2.2-4.5 4.5 2.2 3.8a13.5 13.5 0 0 0-1.3 3.2L13 30v6.4l4.2 1.1c.3 1.1.8 2.2 1.3 3.2l-2.2 3.8 4.5 4.5 3.8-2.2c1 .5 2.1 1 3.2 1.3L28.8 52h6.4l1.1-4.2c1.1-.3 2.2-.8 3.2-1.3l3.8 2.2 4.5-4.5-2.2-3.8c.5-1 1-2.1 1.3-3.2L51 36.4V30l-4.2-1.1a13.5 13.5 0 0 0-1.3-3.2l2.2-3.8-4.5-4.5-3.8 2.2a13.5 13.5 0 0 0-3.2-1.3L35.2 14z" fill="#F5A623"/>
  <circle cx="32" cy="33.2" r="7.5" fill="#1E293B"/>
  <circle cx="32" cy="33.2" r="3.6" fill="#F8FAFC"/>
</svg>"##;

const ICON_FILES: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#FBBF24"/>
      <stop offset="100%" stop-color="#EA580C"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.25)" stroke-width="1.2"/>
  <path d="M16 22c0-2 1.6-3.6 3.6-3.6h8.8l3.2 3.6H44.4c2 0 3.6 1.6 3.6 3.6v18c0 2-1.6 3.6-3.6 3.6H19.6c-2 0-3.6-1.6-3.6-3.6V22z" fill="#FFFBEB"/>
  <rect x="16" y="25.5" width="32" height="21.5" rx="3.5" fill="#FFFFFF"/>
  <rect x="21" y="31.5" width="22" height="3" rx="1.5" fill="#3B82F6"/>
  <rect x="21" y="37.5" width="15" height="3" rx="1.5" fill="#F5A623"/>
</svg>"##;

const ICON_CALC: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#475569"/>
      <stop offset="100%" stop-color="#1E293B"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <rect x="16" y="15" width="32" height="10" rx="3.5" fill="#0F172A"/>
  <circle cx="22" cy="33" r="4" fill="#F8FAFC"/>
  <circle cx="32" cy="33" r="4" fill="#F8FAFC"/>
  <circle cx="22" cy="44" r="4" fill="#F8FAFC"/>
  <circle cx="32" cy="44" r="4" fill="#F8FAFC"/>
  <rect x="39" y="29" width="9" height="19" rx="4.5" fill="#F5A623"/>
  <rect x="41.2" y="35.8" width="4.6" height="1.8" rx="0.9" fill="#0F172A"/>
  <rect x="41.2" y="39.4" width="4.6" height="1.8" rx="0.9" fill="#0F172A"/>
</svg>"##;

const ICON_STORE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#FFFFFF"/>
      <stop offset="100%" stop-color="#E2E8F0"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <path d="M24 23v-3a8 8 0 0 1 16 0v3" fill="none" stroke="#7C3AED" stroke-width="3.4" stroke-linecap="round"/>
  <rect x="17" y="23" width="30" height="26" rx="6" fill="#7C3AED"/>
  <polygon points="32,29 34.4,34 39.8,34.7 35.9,38.5 36.8,43.8 32,41.3 27.2,43.8 28.1,38.5 24.2,34.7 29.6,34" fill="#F5A623"/>
</svg>"##;

const ICON_CLOCKS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#60A5FA"/>
      <stop offset="100%" stop-color="#1D4ED8"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <circle cx="32" cy="32" r="18.5" fill="#F8FAFC"/>
  <line x1="32" y1="32" x2="32" y2="21" stroke="#0F172A" stroke-width="3.4" stroke-linecap="round"/>
  <line x1="32" y1="32" x2="41.5" y2="36" stroke="#F5A623" stroke-width="3.2" stroke-linecap="round"/>
  <circle cx="32" cy="32" r="2.6" fill="#1D4ED8"/>
</svg>"##;

const ICON_CALENDAR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#FFFFFF"/>
      <stop offset="100%" stop-color="#E2E8F0"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="16" y="16" width="32" height="32" rx="7" fill="#FFFFFF" stroke="#2563EB" stroke-width="2.5"/>
  <path d="M16 23c0-3.9 3.1-7 7-7h18c3.9 0 7 3.1 7 7v3H16v-3z" fill="#2563EB"/>
  <circle cx="24" cy="21" r="2" fill="#F5A623"/>
  <circle cx="40" cy="21" r="2" fill="#F5A623"/>
  <text x="32" y="42.5" text-anchor="middle" font-family="sans-serif" font-weight="800" font-size="17" fill="#0F172A">23</text>
</svg>"##;

const ICON_CONTACTS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#2DD4BF"/>
      <stop offset="100%" stop-color="#0F766E"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <circle cx="32" cy="24" r="7.8" fill="#FFFFFF"/>
  <path d="M17.5 47c0-7.4 6.5-12.5 14.5-12.5S46.5 39.6 46.5 47v1.5h-29V47z" fill="#FFFFFF"/>
  <circle cx="45.5" cy="21" r="4" fill="#F5A623"/>
</svg>"##;

const ICON_GALLERY: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#FFFFFF"/>
      <stop offset="100%" stop-color="#F1F5F9"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <path d="M32 32 L32 14 A14 14 0 0 1 46 32 Z" fill="#F5A623"/>
  <path d="M32 32 L50 32 A14 14 0 0 1 32 46 Z" fill="#EC4899"/>
  <path d="M32 32 L32 50 A14 14 0 0 1 18 32 Z" fill="#3B82F6"/>
  <path d="M32 32 L14 32 A14 14 0 0 1 32 18 Z" fill="#10B981"/>
  <circle cx="32" cy="32" r="4.2" fill="#FFFFFF"/>
</svg>"##;

const ICON_CONSOLE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#334155"/>
      <stop offset="100%" stop-color="#0F172A"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <circle cx="32" cy="32" r="26" fill="none" stroke="#34D399" stroke-width="2.4"/>
  <polyline points="20,24 30,32 20,40" fill="none" stroke="#F5A623" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round"/>
  <line x1="33" y1="40" x2="45" y2="40" stroke="#34D399" stroke-width="4.5" stroke-linecap="round"/>
</svg>"##;

const ICON_ABOUT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#60A5FA"/>
      <stop offset="100%" stop-color="#2563EB"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <circle cx="32" cy="32" r="18" fill="none" stroke="#F5A623" stroke-width="3.5"/>
  <circle cx="32" cy="22" r="3" fill="#FFFFFF"/>
  <rect x="29.2" y="28" width="5.6" height="15" rx="2.8" fill="#FFFFFF"/>
</svg>"##;

const ICON_WEATHER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#38BDF8"/>
      <stop offset="100%" stop-color="#0284C7"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <circle cx="39" cy="24" r="9" fill="#F5A623"/>
  <path d="M21 44h22.5a7.2 7.2 0 0 0 1-14.3A10.2 10.2 0 0 0 24.8 27.2 8.2 8.2 0 0 0 21 44z" fill="#FFFFFF"/>
</svg>"##;

const ICON_MYCOMPUTER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#64748B"/>
      <stop offset="100%" stop-color="#334155"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <rect x="15" y="17" width="34" height="23" rx="4" fill="#0F172A" stroke="#F8FAFC" stroke-width="2.8"/>
  <rect x="19" y="21" width="26" height="15" rx="2" fill="#38BDF8"/>
  <rect x="28.5" y="40.5" width="7" height="5" fill="#F8FAFC"/>
  <rect x="22" y="45.5" width="20" height="3.5" rx="1.7" fill="#F5A623"/>
</svg>"##;

const ICON_UPDATE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#34D399"/>
      <stop offset="100%" stop-color="#047857"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <circle cx="32" cy="32" r="16.5" fill="#ECFDF5"/>
  <path d="M32 21l-8.5 9.5h5.5V42h6V30.5h5.5L32 21z" fill="#047857"/>
  <circle cx="45" cy="19" r="4.5" fill="#F5A623"/>
</svg>"##;

const ICON_POWER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#4ADE80"/>
      <stop offset="100%" stop-color="#16A34A"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <rect x="21" y="19" width="22" height="30" rx="4.5" fill="#FFFFFF"/>
  <rect x="27" y="14" width="10" height="5" rx="2" fill="#E2E8F0"/>
  <polygon points="34,23 25.5,35 31.5,35 29,45 38.5,32 32,32" fill="#F5A623"/>
</svg>"##;

const ICON_SYSTEM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#818CF8"/>
      <stop offset="100%" stop-color="#4338CA"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <rect x="16" y="21.5" width="32" height="5" rx="2.5" fill="#E0E7FF"/>
  <circle cx="38" cy="24" r="5.5" fill="#F5A623"/>
  <rect x="16" y="37.5" width="32" height="5" rx="2.5" fill="#E0E7FF"/>
  <circle cx="26" cy="40" r="5.5" fill="#FFFFFF"/>
</svg>"##;

const ICON_PACKAGE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#FB923C"/>
      <stop offset="100%" stop-color="#C2410C"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <rect x="17" y="19" width="30" height="26" rx="5" fill="#FFF7ED"/>
  <rect x="28" y="19" width="8" height="11" fill="#F5A623"/>
  <path d="M32 41l6.5-6.5h-4.2v-4.5h-4.6v4.5H25.5L32 41z" fill="#C2410C"/>
</svg>"##;

const ICON_NIGHTLIGHT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#4F46E5"/>
      <stop offset="100%" stop-color="#1E1B4B"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <path d="M37 16a16 16 0 1 0 11 27.6A13 13 0 0 1 37 16z" fill="#F5A623"/>
  <circle cx="44" cy="22" r="2.2" fill="#FDE68A"/>
  <circle cx="47.5" cy="30" r="1.6" fill="#FDE68A"/>
</svg>"##;

const ICON_FALLBACK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#F5A623"/>
      <stop offset="100%" stop-color="#D97706"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="30" fill="url(#g)"/>
  <rect x="3" y="3" width="58" height="58" rx="29" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.2"/>
  <rect x="19" y="19" width="11" height="11" rx="3" fill="#FFFFFF"/>
  <rect x="34" y="19" width="11" height="11" rx="3" fill="#FFFFFF" opacity="0.82"/>
  <rect x="19" y="34" width="11" height="11" rx="3" fill="#FFFFFF" opacity="0.82"/>
  <rect x="34" y="34" width="11" height="11" rx="3" fill="#0F172A"/>
</svg>"##;

const LOCK_EMBLEM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="lg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#F5A623"/>
      <stop offset="100%" stop-color="#D97706"/>
    </linearGradient>
  </defs>
  <circle cx="32" cy="32" r="28" fill="rgba(245, 166, 35, 0.14)" stroke="url(#lg)" stroke-width="2.2"/>
  <path d="M23 29v-5a9 9 0 0 1 18 0v5" fill="none" stroke="#F4F6FA" stroke-width="3.5" stroke-linecap="round"/>
  <rect x="19" y="29" width="26" height="20" rx="6" fill="url(#lg)"/>
  <circle cx="32" cy="38" r="2.8" fill="#0B0D12"/>
  <rect x="30.6" y="39" width="2.8" height="5" rx="1.4" fill="#0B0D12"/>
</svg>"##;

fn turkish_lowercase(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            'İ' => out.push('i'),
            'I' => out.push('ı'),
            _ => out.extend(ch.to_lowercase()),
        }
    }
    out
}

fn match_icon_svg(key: &str) -> Option<&'static str> {
    let k = turkish_lowercase(key.trim());
    if k.is_empty() {
        return None;
    }
    if k.contains("calls") || k == "telefon" {
        Some(ICON_PHONE)
    } else if k.contains("chatty") || k == "mesajlar" {
        Some(ICON_MESSAGES)
    } else if k.contains("epiphany") || k == "tarayıcı" || k == "tarayici" {
        Some(ICON_BROWSER)
    } else if k.contains("puresettings") || k.contains("pure-settings") || k == "ayarlar" {
        Some(ICON_SETTINGS)
    } else if k.contains("purefiles") || k.contains("pure-files") || k == "dosyalar" {
        Some(ICON_FILES)
    } else if k.contains("purecalc") || k.contains("pure-calc") || k == "hesap" {
        Some(ICON_CALC)
    } else if k.contains("software") || k == "mağaza" || k == "magaza" {
        Some(ICON_STORE)
    } else if k.contains("clocks") || k == "saatler" {
        Some(ICON_CLOCKS)
    } else if k.contains("calendar") || k == "takvim" {
        Some(ICON_CALENDAR)
    } else if k.contains("contacts") || k == "kişiler" || k == "kisiler" {
        Some(ICON_CONTACTS)
    } else if k.contains("eog") || k == "galeri" {
        Some(ICON_GALLERY)
    } else if k.contains("console") || k == "kgx" || k == "konsol" {
        Some(ICON_CONSOLE)
    } else if k.contains("pardus-about") || k.contains("pardus.about") || k == "hakkında" {
        Some(ICON_ABOUT)
    } else if k.contains("weather") || k == "hava" {
        Some(ICON_WEATHER)
    } else if k.contains("mycomputer") || k == "bilgisayarım" {
        Some(ICON_MYCOMPUTER)
    } else if k.contains("pardus-update") || k.contains("pardus.update") || k == "güncelle" {
        Some(ICON_UPDATE)
    } else if k.contains("power-manager") || k == "güç" {
        Some(ICON_POWER)
    } else if k.contains("control-center") || k.contains("gnome.settings") || k == "sistem" {
        Some(ICON_SYSTEM)
    } else if k.contains("package-installer") || k == "paket kur" {
        Some(ICON_PACKAGE)
    } else if k.contains("night-light") || k == "gece ışığı" {
        Some(ICON_NIGHTLIGHT)
    } else {
        None
    }
}

pub fn app_icon_svg(key: &str) -> &'static str {
    match_icon_svg(key).unwrap_or(ICON_FALLBACK)
}

pub fn has_dedicated_icon(key: &str) -> bool {
    match_icon_svg(key).is_some()
}

pub fn lock_emblem_svg() -> &'static str {
    LOCK_EMBLEM
}

pub fn wallpaper_svg() -> &'static str {
    WALLPAPER_PIXEL_DARK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_valid_svgs_and_cover_core_apps() {
        for key in [
            "org.gnome.Calls",
            "sm.puri.Chatty",
            "org.gnome.Epiphany",
            "tr.org.pardus.PureSettings",
            "tr.org.pardus.PureFiles",
            "tr.org.pardus.PureCalc",
            "org.gnome.Weather",
            "kgx",
        ] {
            assert!(has_dedicated_icon(key), "missing icon for {key}");
            let svg = app_icon_svg(key);
            assert!(svg.contains("<svg") && svg.contains("viewBox=\"0 0 64 64\""));
        }
        assert!(!has_dedicated_icon("unknown.external.app"));
        assert!(app_icon_svg("unknown.external.app").contains("<svg"));
        assert!(lock_emblem_svg().contains("<svg"));
        assert!(wallpaper_svg().contains("viewBox=\"0 0 480 853\""));
    }
}

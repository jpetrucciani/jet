import { defineConfig } from 'vitepress';

export default defineConfig({
  lang: 'en-US',
  title: 'jet',
  description: 'A fast, native GPU terminal on libghostty-vt, plus jetmux',
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/jet.svg' }],
  ],
  themeConfig: {
    logo: '/jet.svg',
    nav: [
      { text: 'Home', link: '/' },
      { text: 'Getting Started', link: '/getting-started' },
      { text: 'jet', link: '/configuration' },
      { text: 'jetmux', link: '/jetmux' },
      { text: 'iOS', link: '/ios' },
      { text: 'Reference', link: '/reference-config' },
    ],
    sidebar: [
      {
        text: 'Introduction',
        items: [
          { text: 'Getting Started', link: '/getting-started' },
          { text: 'Ghostty & Themes', link: '/ghostty-and-themes' },
        ],
      },
      {
        text: 'jet Terminal',
        items: [
          { text: 'Configuration', link: '/configuration' },
          { text: 'Keybinds, Search & Copy', link: '/keybinds' },
          { text: 'Profiles, Hosts & Plumbing', link: '/profiles-and-plumbing' },
          { text: 'Status Bar', link: '/status' },
          { text: 'Quake Mode', link: '/quake' },
          { text: 'CLI & Scripting', link: '/cli' },
        ],
      },
      {
        text: 'jetmux',
        items: [
          { text: 'Overview & Native Tabs', link: '/jetmux' },
          { text: 'Profiles, Persistence & Roaming', link: '/jetmux-sessions' },
          { text: 'Web, MCP, Notify & Rec', link: '/jetmux-companions' },
        ],
      },
      {
        text: 'Mobile',
        items: [
          { text: 'jet for iOS', link: '/ios' },
          { text: 'Privacy Policy', link: '/privacy' },
        ],
      },
      {
        text: 'Reference',
        items: [
          { text: 'Full config.toml', link: '/reference-config' },
          { text: 'Full jetmux.toml', link: '/reference-jetmux' },
          { text: 'Terminal Protocols & OSC', link: '/protocols' },
          { text: 'Nix & Home Manager', link: '/nix' },
        ],
      },
    ],
    socialLinks: [
      { icon: 'github', link: 'https://github.com/jpetrucciani/jet' },
    ],
    search: {
      provider: 'local',
    },
    editLink: {
      pattern: 'https://github.com/jpetrucciani/jet/edit/main/docs/:path',
      text: 'Edit this page on GitHub',
    },
  },
  cleanUrls: true,
  sitemap: {
    hostname: 'https://jet.gemologic.dev',
    lastmodDateOnly: false,
  },
});

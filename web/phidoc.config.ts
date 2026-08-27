import type { PhiDocSiteConfig } from '@phiace/phidoc';

const config: PhiDocSiteConfig = {
  title: 'Phixum',
  description: 'Production-grade, Rust-native options trading engine.',
  version: '0.1.0',
  brandId: 'phixum',
  docs: {
    path: 'docs',
    routeBasePath: 'docs',
  },
  blog: {
    path: 'blog',
    routeBasePath: 'blog',
  },
  home: {
    title: 'Rust-native options trading infrastructure',
    tagline: 'Deterministic pricing, lock-free state, parallel Greeks, and production deployment primitives.',
    actions: [
      { label: 'Get Started', href: '/docs/getting-started/quickstart', variant: 'primary' },
      { label: 'Architecture', href: '/docs/architecture/overview', variant: 'outline' },
      { label: 'Blog', href: '/blog', variant: 'secondary' },
    ],
    features: [
      {
        title: 'Rust-native Engine',
        description: 'Low-latency pricing and risk evaluation with explicit ownership and concurrency boundaries.',
        href: '/docs/architecture/overview',
      },
      {
        title: 'Institutional Roles',
        description: 'Sixteen focused roles coordinate quoting, risk, execution, and lifecycle operations.',
        href: '/docs/roles',
      },
      {
        title: 'Protocol Surface',
        description: 'gRPC, REST, WebSocket, and Rust APIs expose the same production engine.',
        href: '/docs/api/overview',
      },
    ],
  },
  nav: [
    { label: 'Docs', href: '/docs/intro' },
    { label: 'Architecture', href: '/docs/architecture/overview' },
    { label: 'API', href: '/docs/api/overview' },
    { label: 'Blog', href: '/blog' },
    { label: 'GitHub', href: 'https://github.com/phixum/phixum', external: true },
  ],
  sidebar: {
    mode: 'auto',
  },
  blogSidebar: {
    mode: 'auto',
  },
  layout: {
    navbarSticky: true,
    navbarVariant: 'default',
    sidebarCollapsed: false,
  },
};

export default config;

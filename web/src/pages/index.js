import React from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import Layout from '@theme/Layout';
import Heading from '@theme/Heading';

import styles from './index.module.css';

// Custom Gradient SVG Icons
function ZapGradientIcon() {
  return (
    <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="zapGrad" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stopColor="#38bdf8" />
          <stop offset="100%" stopColor="#2563eb" />
        </linearGradient>
      </defs>
      <path d="M13 2L3 14H12L11 22L21 10H12L13 2Z" fill="url(#zapGrad)" stroke="#38bdf8" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

function ShieldGradientIcon() {
  return (
    <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="shieldGrad" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stopColor="#a855f7" />
          <stop offset="100%" stopColor="#6366f1" />
        </linearGradient>
      </defs>
      <path d="M12 22S20 18 20 12V5L12 2L4 5V12C4 18 12 22 12 22Z" fill="url(#shieldGrad)" fillOpacity="0.25" stroke="url(#shieldGrad)" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
      <path d="M9 12L11 14L15 10" stroke="#c084fc" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

function RocketGradientIcon() {
  return (
    <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="rocketGrad" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stopColor="#f59e0b" />
          <stop offset="100%" stopColor="#ef4444" />
        </linearGradient>
      </defs>
      <path d="M4.5 16.5C3.5 17.5 3 20 3 20C3 20 5.5 19.5 6.5 18.5C7.5 17.5 8 16 8 16L4.5 12.5C4.5 12.5 3 13 4.5 16.5Z" fill="url(#rocketGrad)" />
      <path d="M14.5 4.5C12.5 2.5 9 3 9 3C9 3 9.5 6.5 11.5 8.5L15.5 12.5C17.5 14.5 21 15 21 15C21 15 21.5 11.5 19.5 9.5L14.5 4.5Z" fill="url(#rocketGrad)" fillOpacity="0.3" stroke="url(#rocketGrad)" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
      <circle cx="15" cy="9" r="1.5" fill="#fef08a" />
    </svg>
  );
}

function BarChartGradientIcon() {
  return (
    <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="chartGrad" x1="0" y1="24" x2="24" y2="0" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#10b981" />
          <stop offset="100%" stopColor="#06b6d4" />
        </linearGradient>
      </defs>
      <path d="M18 20V10" stroke="url(#chartGrad)" strokeWidth="2.5" strokeLinecap="round" />
      <path d="M12 20V4" stroke="url(#chartGrad)" strokeWidth="2.5" strokeLinecap="round" />
      <path d="M6 20V14" stroke="url(#chartGrad)" strokeWidth="2.5" strokeLinecap="round" />
    </svg>
  );
}

function CpuGradientIcon() {
  return (
    <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="cpuGrad" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stopColor="#ec4899" />
          <stop offset="100%" stopColor="#8b5cf6" />
        </linearGradient>
      </defs>
      <rect x="4" y="4" width="16" height="16" rx="3" fill="url(#cpuGrad)" fillOpacity="0.2" stroke="url(#cpuGrad)" strokeWidth="2" />
      <rect x="8" y="8" width="8" height="8" rx="1.5" fill="url(#cpuGrad)" />
      <path d="M9 1V4M15 1V4M9 20V23M15 20V23M1 9H4M1 15H4M20 9H23M20 15H23" stroke="#f472b6" strokeWidth="2" strokeLinecap="round" />
    </svg>
  );
}

function GlobeGradientIcon() {
  return (
    <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="globeGrad" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stopColor="#0ea5e9" />
          <stop offset="100%" stopColor="#3b82f6" />
        </linearGradient>
      </defs>
      <circle cx="12" cy="12" r="10" stroke="url(#globeGrad)" strokeWidth="2" />
      <path d="M2 12H22" stroke="url(#globeGrad)" strokeWidth="1.5" />
      <path d="M12 2C14.5 6 16 9 16 12C16 15 14.5 18 12 22C9.5 18 8 15 8 12C8 9 9.5 6 12 2Z" stroke="url(#globeGrad)" strokeWidth="1.5" />
    </svg>
  );
}

function HomepageHeader() {
  const { siteConfig } = useDocusaurusContext();
  return (
    <header className={clsx('hero', styles.heroBanner)}>
      <div className="container">
        <div className={styles.badgeContainer}>
          <span className={styles.versionBadge}>v0.1.0 Institutional Edition</span>
          <span className={styles.statusBadge}>🟢 280 Quotes/Sec Live</span>
        </div>
        <Heading as="h1" className={styles.heroTitle}>
          {siteConfig.title}
        </Heading>
        <p className={styles.heroSubtitle}>{siteConfig.tagline}</p>

        {/* Quick Highlights Bar */}
        <div className={styles.highlightsBar}>
          <div className={styles.highlightItem}>
            <span className={styles.highlightVal}>94 ns</span>
            <span className={styles.highlightLabel}>Greeks Latency</span>
          </div>
          <div className={styles.highlightItem}>
            <span className={styles.highlightVal}>Zero</span>
            <span className={styles.highlightLabel}>Heap Allocations</span>
          </div>
          <div className={styles.highlightItem}>
            <span className={styles.highlightVal}>23</span>
            <span className={styles.highlightLabel}>Verified Crates</span>
          </div>
          <div className={styles.highlightItem}>
            <span className={styles.highlightVal}>Move-VM</span>
            <span className={styles.highlightLabel}>Linear Collateral</span>
          </div>
        </div>

        <div className={styles.buttons}>
          <Link
            className={clsx('button button--primary button--lg', styles.getStartedBtn)}
            to="/docs/intro">
            Get Started
          </Link>
          <Link
            className={clsx('button button--secondary button--lg', styles.apiBtn)}
            to="/docs/api/overview">
            API Reference
          </Link>
          <Link
            className={clsx('button button--outline button--lg', styles.githubBtn)}
            to="https://github.com/phixum/phixum">
            GitHub
          </Link>
        </div>
      </div>
    </header>
  );
}

function FeatureCard({ title, tag, description, icon, link }) {
  return (
    <div className={clsx('col col--4', styles.featureCol)}>
      <Link to={link} className={styles.cardLink}>
        <div className={styles.featureCard}>
          <div className={styles.cardHeader}>
            <div className={styles.iconWrapper}>{icon}</div>
            <span className={styles.cardTag}>{tag}</span>
          </div>
          <Heading as="h3" className={styles.cardTitle}>{title}</Heading>
          <p className={styles.cardDesc}>{description}</p>
          <div className={styles.cardAction}>
            <span>Read Guide</span>
            <span className={styles.arrowIcon}>→</span>
          </div>
        </div>
      </Link>
    </div>
  );
}

function HomepageFeatures() {
  const features = [
    {
      title: 'High Performance',
      tag: 'Core Latency',
      link: '/docs/architecture/overview',
      icon: <ZapGradientIcon />,
      description:
        'Lock-free reads with ArcSwap, f32 hot-path for sub-100ns Greeks computation, and multi-threaded Rayon parallelism for peak market conditions.',
    },
    {
      title: 'Diem Move Safety',
      tag: 'Linear Types',
      link: '/docs/concepts/risk-management',
      icon: <ShieldGradientIcon />,
      description:
        'Diem Move-inspired substructural resource management. Collateral tokens cannot be cloned or double-spent, enforcing compile-time capital safety.',
    },
    {
      title: 'Production Daemon',
      tag: 'Node Runtime',
      link: '/docs/architecture/crates',
      icon: <RocketGradientIcon />,
      description:
        'High-frequency daemon with Write-Ahead Logging (WAL), snapshot replay, Prometheus metrics, and automated risk-controlled order routing.',
    },
    {
      title: 'Black-Scholes & Greeks',
      tag: 'Analytics',
      link: '/docs/concepts/options-pricing',
      icon: <BarChartGradientIcon />,
      description:
        'Closed-form pricing, analytical higher-order Greeks (Delta, Gamma, Vega, Theta, Rho, Volga), and cubic Halley implied volatility surface solvers.',
    },
    {
      title: 'Avellaneda-Stoikov MM',
      tag: 'Quantitative',
      link: '/docs/concepts/order-execution',
      icon: <CpuGradientIcon />,
      description:
        'Optimal stochastic control quoter with inventory risk skewing, TWAP/VWAP/Iceberg execution slicers, and Order Flow Imbalance (OFI) metrics.',
    },
    {
      title: 'Multi-Venue Adapters',
      tag: 'Connectivity',
      link: '/docs/types/adapters',
      icon: <GlobeGradientIcon />,
      description:
        'High-speed connectors for Binance, Hyperliquid, Coinbase, OKX, Bybit, Kraken, BitMEX, Interactive Brokers, Polymarket, and Deribit.',
    },
  ];

  return (
    <section className={styles.featuresSection}>
      <div className="container">
        <div className="row">
          {features.map((props, idx) => (
            <FeatureCard key={idx} {...props} />
          ))}
        </div>
      </div>
    </section>
  );
}

export default function Home() {
  const { siteConfig } = useDocusaurusContext();
  return (
    <Layout
      title={`${siteConfig.title} - Institutional Rust Options Trading Engine`}
      description="Production-grade, Rust-native options trading engine and quantitative analytics platform">
      <HomepageHeader />
      <main>
        <HomepageFeatures />
      </main>
    </Layout>
  );
}

import React from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import Layout from '@theme/Layout';
import Heading from '@theme/Heading';

import styles from './index.module.css';
import {
  ZapGradientIcon,
  ShieldGradientIcon,
  RocketGradientIcon,
  BarChartGradientIcon,
  CpuGradientIcon,
  GlobeGradientIcon,
} from '../components/FeatureIcons.jsx';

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

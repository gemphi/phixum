/**
 * Gradient SVG icons for the PHIXUM landing page feature cards.
 */

import React from 'react';

export function ZapGradientIcon() {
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

export function ShieldGradientIcon() {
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

export function RocketGradientIcon() {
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

export function BarChartGradientIcon() {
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

export function CpuGradientIcon() {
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

export function GlobeGradientIcon() {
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

import React, { useEffect } from 'react';

const BRAND_THEMES = [
  { id: 'edx', name: 'edX Paragon', primary: '#00262b', gradient: 'linear-gradient(135deg, #00262b 0%, #007382 100%)' },
  { id: 'phixum', name: 'Phixum', primary: '#0284c7', gradient: 'linear-gradient(135deg, #0284c7 0%, #38bdf8 100%)' },
  { id: 'phiano', name: 'Phiano', primary: '#6366f1', gradient: 'linear-gradient(135deg, #4f46e5 0%, #818cf8 100%)' },
  { id: 'blueprint', name: 'Blueprint', primary: '#2b95d6', gradient: 'linear-gradient(135deg, #137cbd 0%, #2b95d6 100%)' },
  { id: 'foundry', name: 'Foundry', primary: '#48aff0', gradient: 'linear-gradient(135deg, #215db0 0%, #48aff0 100%)' },
  { id: 'emerald', name: 'Emerald', primary: '#059669', gradient: 'linear-gradient(135deg, #047857 0%, #10b981 100%)' },
  { id: 'midnight', name: 'Midnight', primary: '#6366f1', gradient: 'linear-gradient(135deg, #4338ca 0%, #6366f1 100%)' },
  { id: 'amber', name: 'Amber', primary: '#d97706', gradient: 'linear-gradient(135deg, #b45309 0%, #f59e0b 100%)' },
  { id: 'sapphire', name: 'Sapphire', primary: '#2563eb', gradient: 'linear-gradient(135deg, #1d4ed8 0%, #3b82f6 100%)' },
  { id: 'crimson', name: 'Crimson', primary: '#dc2626', gradient: 'linear-gradient(135deg, #b91c1c 0%, #ef4444 100%)' },
  { id: 'amethyst', name: 'Amethyst', primary: '#7c3aed', gradient: 'linear-gradient(135deg, #6d28d9 0%, #8b5cf6 100%)' },
  { id: 'obsidian', name: 'Obsidian', primary: '#475569', gradient: 'linear-gradient(135deg, #334155 0%, #64748b 100%)' },
  { id: 'coral', name: 'Coral', primary: '#ea580c', gradient: 'linear-gradient(135deg, #c2410c 0%, #f97316 100%)' },
  { id: 'titanium', name: 'Titanium', primary: '#52525b', gradient: 'linear-gradient(135deg, #3f3f46 0%, #71717a 100%)' },
  { id: 'aurora', name: 'Aurora', primary: '#0d9488', gradient: 'linear-gradient(135deg, #0f766e 0%, #14b8a6 100%)' },
  { id: 'zenith', name: 'Zenith', primary: '#0284c7', gradient: 'linear-gradient(135deg, #0369a1 0%, #38bdf8 100%)' },
];

export default function Root({ children }) {
  useEffect(() => {
    const applyBrand = (brandId) => {
      const brand = BRAND_THEMES.find((b) => b.id === brandId) || BRAND_THEMES[1]; // default phixum
      document.documentElement.style.setProperty('--phx-accent', brand.primary);
      document.documentElement.style.setProperty('--ifm-color-primary', brand.primary);
      document.documentElement.style.setProperty('--phi-color-primary', brand.primary);
      document.documentElement.style.setProperty('--phx-brand-gradient', brand.gradient);
    };

    if (typeof window !== 'undefined') {
      const urlBrand = new URLSearchParams(window.location.search).get('brand');
      const savedBrand = urlBrand || localStorage.getItem('pui-brand-theme') || 'phixum';
      if (urlBrand) {
        localStorage.setItem('pui-brand-theme', urlBrand);
      }
      applyBrand(savedBrand);

      const handleBrandChanged = (e) => {
        if (e.detail?.id) {
          applyBrand(e.detail.id);
        }
      };
      window.addEventListener('pui-brand-changed', handleBrandChanged);
      return () => window.removeEventListener('pui-brand-changed', handleBrandChanged);
    }
  }, []);

  return <>{children}</>;
}

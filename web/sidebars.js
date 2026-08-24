// @ts-check

/** @type {import('@docusaurus/plugin-content-docs').SidebarsConfig} */
const sidebars = {
  // Main documentation sidebar with clean vector categories
  docsSidebar: [
    'intro',
    {
      type: 'category',
      label: 'Architecture & Crates',
      collapsed: false,
      items: [
        'architecture/overview',
        'architecture/crates',
        'architecture/data-flow',
        'architecture/concurrency',
        'architecture/deployment',
      ],
    },
    {
      type: 'category',
      label: 'Core Concepts & Math',
      collapsed: false,
      items: [
        'concepts/options-pricing',
        'concepts/greeks',
        'concepts/risk-management',
        'concepts/order-execution',
        'concepts/ml-optimization',
      ],
    },
    {
      type: 'category',
      label: 'Getting Started & Guides',
      collapsed: false,
      items: [
        'getting-started/installation',
        'getting-started/quickstart',
        'getting-started/configuration',
      ],
    },
    {
      type: 'category',
      label: 'Deployment & Infra',
      collapsed: true,
      items: [
        'deployment/docker',
        'deployment/terraform',
        'deployment/kubernetes',
        'deployment/monitoring',
      ],
    },
    {
      type: 'category',
      label: 'Community & Dev',
      collapsed: true,
      items: [
        'contributing/guidelines',
        'contributing/code-style',
        'contributing/testing',
      ],
    },
  ],

  // API reference sidebar
  apiSidebar: [
    {
      type: 'category',
      label: 'API Protocols',
      collapsed: false,
      items: [
        'api/overview',
        'api/grpc',
        'api/rest',
        'api/rust',
        'api/websocket',
      ],
    },
    {
      type: 'category',
      label: 'System Paradigms',
      collapsed: false,
      items: [
        'types/adapters',
        'types/configurations',
        'types/resources',
        'types/values',
      ],
    },
    {
      type: 'category',
      label: 'Data Types',
      collapsed: false,
      items: [
        'types/greeks',
        'types/orders',
        'types/instruments',
        'types/events',
      ],
    },
  ],
};

module.exports = sidebars;

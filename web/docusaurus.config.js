// @ts-check
// Note: type annotations allow type checking and IDEs autocompletion

const { themes } = require('prism-react-renderer');
const lightTheme = themes.github;
const darkTheme = themes.dracula;

/** @type {import('@docusaurus/types').Config} */
const config = {
  title: 'phixum',
  tagline: 'Production-grade, Rust-native options trading engine',
  favicon: 'img/favicon.ico',

  // Set the production url of your site here
  url: 'https://phixum.github.io',
  // Set the /<baseUrl>/ pathname under which your site is served
  baseUrl: '/phixum/',

  // GitHub pages deployment config
  organizationName: 'phixum',
  projectName: 'phixum',

  onBrokenLinks: 'throw',
  onBrokenMarkdownLinks: 'warn',

  // Client modules for dynamic scroll listeners
  clientModules: [
    require.resolve('./src/clientModules/navbarScroll.js'),
  ],

  // Even if you don't use internationalization, you can use this field to
  // set useful metadata like html lang
  i18n: {
    defaultLocale: 'en',
    locales: ['en'],
  },

  presets: [
    [
      'classic',
      /** @type {import('@docusaurus/preset-classic').Options} */
      ({
        docs: {
          sidebarPath: './sidebars.js',
          editUrl: 'https://github.com/phixum/phixum/tree/main/web/',
          routeBasePath: 'docs',
          breadcrumbs: true,
        },
        blog: {
          showReadingTime: true,
          editUrl: 'https://github.com/phixum/phixum/tree/main/web/',
        },
        theme: {
          customCss: './src/css/custom.css',
        },
      }),
    ],
  ],

  plugins: [
    function progressPluginSchemaPatch() {
      return {
        name: 'progress-plugin-schema-patch',
        configureWebpack(config) {
          config.plugins = (config.plugins || []).map((pluginInstance) => {
            if (!pluginInstance) {
              return pluginInstance;
            }
            const isObject = typeof pluginInstance === 'object';
            const hasOptions = isObject && 'options' in pluginInstance;
            const isProgressPlugin = isObject && (
              pluginInstance.constructor?.name === 'ProgressPlugin' ||
              pluginInstance.constructor?.name === 'WebpackBar' ||
              pluginInstance.constructor?.name === 'WebpackBarPlugin'
            );
            if (isProgressPlugin && hasOptions) {
              let options = /** @type {any} */ (pluginInstance).options;
              if (
                options?.name ||
                options?.color ||
                options?.reporters ||
                options?.reporter
              ) {
                const { name, color, reporters, reporter, ...rest } = options;
                options = {
                  ...rest,
                  progressBar: {
                    ...(options.progressBar ?? {}),
                    ...(name ? { name } : {}),
                    ...(color ? { color } : {}),
                  },
                };
                if (name) Object.defineProperty(options, 'name', { value: name, enumerable: false, writable: true, configurable: true });
                if (color) Object.defineProperty(options, 'color', { value: color, enumerable: false, writable: true, configurable: true });
                if (reporters) Object.defineProperty(options, 'reporters', { value: reporters, enumerable: false, writable: true, configurable: true });
                if (reporter) Object.defineProperty(options, 'reporter', { value: reporter, enumerable: false, writable: true, configurable: true });
                /** @type {any} */ (pluginInstance).options = options;
              }
            }
            return pluginInstance;
          });
          return {};
        },
      };
    },
  ],

  themeConfig:
    /** @type {import('@docusaurus/preset-classic').ThemeConfig} */
    ({
      // Replace with your project's social card
      image: 'img/phixum-social-card.png',
      navbar: {
        title: 'PHIXUM',
        logo: {
          alt: 'phixum Logo',
          src: 'img/logo.svg',
        },
        items: [
          {
            type: 'docSidebar',
            sidebarId: 'docsSidebar',
            position: 'left',
            label: 'DOCS',
          },
          {
            type: 'docSidebar',
            sidebarId: 'apiSidebar',
            position: 'left',
            label: 'API',
          },
          {
            to: '/docs/architecture/overview',
            label: 'ARCHITECTURE',
            position: 'left',
          },
          {
            to: '/docs/concepts/options-pricing',
            label: 'CONCEPTS',
            position: 'left',
          },
          {
            to: '/blog',
            label: 'CHANGELOG',
            position: 'left',
          },
          {
            href: 'https://github.com/phixum/phixum',
            label: 'GITHUB',
            position: 'right',
            className: 'navbar__link--github',
          },
          {
            href: 'https://docs.rs/phixum',
            label: 'RUST DOCS',
            position: 'right',
            className: 'navbar__link--rustdocs',
          },
        ],
      },
      footer: {
        style: 'dark',
        links: [
          {
            title: 'Documentation',
            items: [
              {
                label: 'Getting Started',
                to: '/docs/intro',
              },
              {
                label: 'Architecture',
                to: '/docs/architecture/overview',
              },
              {
                label: 'API Reference',
                to: '/docs/api/grpc',
              },
            ],
          },
          {
            title: 'Community',
            items: [
              {
                label: 'GitHub Discussions',
                href: 'https://github.com/phixum/phixum/discussions',
              },
              {
                label: 'Twitter',
                href: 'https://twitter.com/phixum_trade',
              },
            ],
          },
          {
            title: 'More',
            items: [
              {
                label: 'Blog',
                to: '/blog',
              },
              {
                label: 'GitHub',
                href: 'https://github.com/phixum/phixum',
              },
            ],
          },
        ],
        copyright: `Copyright © ${new Date().getFullYear()} phixum. Built with Docusaurus.`,
      },
      prism: {
        theme: lightTheme,
        darkTheme: darkTheme,
        additionalLanguages: ['rust', 'toml', 'yaml', 'bash', 'json'],
      },
    }),
};

module.exports = config;

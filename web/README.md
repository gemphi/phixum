# phixum Documentation Site

This is the documentation website for phixum, built with [Docusaurus](https://docusaurus.io/).

## Installation

```bash
npm install
```

## Local Development

```bash
npm start
```

This command starts a local development server and opens up a browser window. Most changes are reflected live without having to restart the server.

## Build

```bash
npm run build
```

This command generates static content into the `build` directory and can be served using any static contents hosting service.

## Deployment

### GitHub Pages

```bash
USE_SSH=true npm run deploy
```

### Vercel

```bash
vercel --prod
```

## Structure

```
web/
├── docs/              # Documentation markdown files
│   ├── intro.md      # Landing page for docs
│   ├── getting-started/
│   ├── architecture/
│   ├── api/
│   └── ...
├── src/
│   ├── pages/        # React pages
│   │   └── index.js  # Homepage
│   └── css/
│       └── custom.css # Custom styles
├── static/           # Static assets
│   └── img/
├── docusaurus.config.js
├── sidebars.js
└── package.json
```

## Adding Documentation

1. Create a new `.md` file in `docs/`
2. Add frontmatter:
   ```yaml
   ---
   sidebar_position: 1
   id: my-doc
   title: My Document
   ---
   ```
3. Add to sidebar in `sidebars.js`

## Customization

### Colors

Edit `src/css/custom.css`:

```css
:root {
  --ifm-color-primary: #e94560;
  --ifm-color-primary-dark: #d63650;
  /* ... */
}
```

### Navigation

Edit `docusaurus.config.js`:

```javascript
navbar: {
  items: [
    {to: '/docs/intro', label: 'Docs', position: 'left'},
    // ...
  ]
}
```

## Features

- **Search**: Powered by Algolia (configure in `docusaurus.config.js`)
- **Dark Mode**: Automatic theme switching
- **Code Highlighting**: Syntax highlighting for Rust, TOML, YAML, and more
- **MDX**: Interactive documentation with React components

## Contributing

See [CONTRIBUTING.md](../CONTRIBUTING.md) for guidelines.

## License

MIT License - same as phixum project.

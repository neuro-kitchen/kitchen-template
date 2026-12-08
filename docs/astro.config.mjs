// @ts-check
// The {{px}} documentation: Starlight (Astro), in the neuro-kitchen family (the same structure as
// dsp-kitchen's and lucem's docs). Served at https://neuro-kitchen.github.io/{{project-name}}/, with
// the app in the browser at /viewer/ (docs.yml).
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

const repo = 'https://github.com/neuro-kitchen/{{project-name}}';

export default defineConfig({
  site: 'https://neuro-kitchen.github.io',
  base: '/{{project-name}}',
  // Fonts and images as files, not data: URIs (a Content-Security-Policy can then say 'self')
  vite: { build: { assetsInlineLimit: 0 } },
  integrations: [
    starlight({
      title: '{{px}}',
      description: '{{description}}',
      social: [{ icon: 'github', label: 'GitHub', href: repo }],
      editLink: { baseUrl: `${repo}/edit/main/docs/` },
      lastUpdated: true,
      customCss: ['@fontsource-variable/ibm-plex-sans', '@fontsource/ibm-plex-mono/400.css', '@fontsource/ibm-plex-mono/600.css', './src/styles/neuro-kitchen.css', './src/styles/theme.css'],
      sidebar: [
        { label: 'Learn', items: [{ autogenerate: { directory: 'learn' } }] },
        { label: 'Structure', items: [{ autogenerate: { directory: 'structure' } }] },
        { label: 'Reference', items: [{ autogenerate: { directory: 'reference' } }] },
      ],
    }),
  ],
});

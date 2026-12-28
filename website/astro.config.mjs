// @ts-check
import { defineConfig } from "astro/config";
import { unified } from "@astrojs/markdown-remark";
import starlight from "@astrojs/starlight";
import react from "@astrojs/react";
import remarkMath from "remark-math";
import rehypeMathjax from "rehype-mathjax";
import mdx from "@astrojs/mdx";
import tailwindcss from "@tailwindcss/vite";
import sitemap from "@astrojs/sitemap";
import starlightBlog from "starlight-blog";

import { passthroughImageService } from "astro/config";

// https://astro.build/config
export default defineConfig({
  site: "https://code2prompt.dev",
  redirects: {
    "/docs/how_to/tui": "/docs/tutorials/tui/",
    "/de/docs/how_to/tui": "/de/docs/tutorials/tui/",
    "/es/docs/how_to/tui": "/es/docs/tutorials/tui/",
    "/fr/docs/how_to/tui": "/fr/docs/tutorials/tui/",
    "/ja/docs/how_to/tui": "/ja/docs/tutorials/tui/",
    "/ru/docs/how_to/tui": "/ru/docs/tutorials/tui/",
    "/zh/docs/how_to/tui": "/zh/docs/tutorials/tui/",
    "/docs/learn/templates": "/docs/tutorials/learn_templates/",
    "/fr": "/",
    "/de": "/",
    "/es": "/",
    "/zh": "/",
    "/ja": "/",
    "/ru": "/",
  },
  integrations: [
    starlight({
      title: "Code2prompt",
      logo: {
        light: "./src/assets/logo_dark_v0.0.1.svg",
        dark: "./src/assets/logo_light_v0.0.1.svg",
      },
      defaultLocale: "root",
      locales: {
        // English docs in `src/content/docs/`
        root: {
          label: "English",
          lang: "en",
        },
        // French docs in `src/content/docs/fr/docs/`
        fr: {
          label: "Français",
          lang: "fr",
        },
        // German docs in `src/content/docs/de/docs/`
        de: {
          label: "Deutsch",
          lang: "de",
        },
        // Spanish docs in `src/content/docs/es/docs/`
        es: {
          label: "Español",
          lang: "es",
        },
        // Chinese docs in `src/content/docs/zh/docs/`
        zh: {
          label: "中文",
          lang: "zh",
        },
        // Japanese docs in `src/content/docs/ja/docs/`
        ja: {
          label: "日本語",
          lang: "ja",
        },
        // Russian docs in `src/content/docs/ru/docs/`
        ru: {
          label: "Русский",
          lang: "ru",
        },
      },
      social: [
        {
          icon: "discord",
          label: "Discord",
          href: "https://discord.gg/ZZyBbsHTwH",
        },
        {
          icon: "github",
          label: "GitHub",
          href: "https://github.com/mufeedvh/code2prompt",
        },
      ],
      sidebar: [
        {
          label: "Documentation 🚀 ",
          items: [
            {
              label: "Tutorials",
              items: [
                {
                  label: "Getting Started",
                  link: "docs/tutorials/getting_started",
                },
                {
                  label: "Learn Templating",
                  link: "docs/tutorials/learn_templates",
                },
                {
                  label: "Learn Filtering",
                  link: "docs/tutorials/learn_filters",
                },
                {
                  label: "Learn Compression and Entity Maps",
                  translations: {
                    fr: "Compression et cartes d’entités",
                    de: "Komprimierung und Entitätskarten",
                    es: "Compresión y mapas de entidades",
                    zh: "代码压缩和实体映射",
                    ja: "コード圧縮とエンティティマップ",
                    ru: "Сжатие кода и карты сущностей",
                  },
                  link: "docs/tutorials/compression_and_entity_maps",
                },
                { 
                  label: "Learn Configuration", 
                  link: "docs/tutorials/configuration"
                },
                {
                  label: "Build your first prompt in the TUI",
                  translations: {
                    fr: "Créer votre premier prompt dans la TUI",
                    de: "Den ersten Prompt in der TUI erstellen",
                    es: "Crea tu primer prompt en la TUI",
                    zh: "在 TUI 中创建第一个提示词",
                    ja: "TUI で最初のプロンプトを作成する",
                    ru: "Создать первый промпт в TUI",
                  },
                  link: "docs/tutorials/tui",
                }
              ],
            },
            {
              label: "Explanations",
              items: [
                {
                  label: "What are Glob Patterns?",
                  link: "docs/explanations/glob_patterns",
                },
                {
                  label: "How the Glob Pattern Filter Works",
                  link: "docs/explanations/glob_pattern_filter",
                },
                {
                  label: "Understanding Tokenizers",
                  link: "docs/explanations/tokenizers",
                },
              ],
            },
            {
              label: "How-To Guides",
              items: [
                { label: "Install Code2prompt", link: "docs/how_to/install" },
                {
                  label: "Install the Code2Prompt Skill",
                  translations: {
                    fr: "Installer le skill Code2Prompt",
                    de: "Code2Prompt-Skill installieren",
                    es: "Instalar el skill de Code2Prompt",
                    zh: "安装 Code2Prompt 技能",
                    ja: "Code2Prompt スキルのインストール",
                    ru: "Установка навыка Code2Prompt",
                  },
                  link: "docs/how_to/install_skill",
                },
                { label: "Basic Usage", link: "docs/how_to/cli" },
                {
                  label: "Trace calls and imports",
                  translations: {
                    fr: "Explorer les appels et les imports",
                    de: "Aufrufe und Importe nachverfolgen",
                    es: "Rastrea llamadas e importaciones",
                    zh: "追踪调用与导入关系",
                    ja: "呼び出しとインポートを追跡する",
                    ru: "Отслеживать вызовы и импорты",
                  },
                  link: "docs/how_to/graphs",
                },
                {
                  label: "How to gather an import graph",
                  translations: {
                    fr: "Générer un graphe d’imports",
                    de: "Einen Importgraphen erstellen",
                    es: "Cómo generar un grafo de importaciones",
                    zh: "生成导入关系图",
                    ja: "インポートグラフを生成する",
                    ru: "Как построить граф импортов",
                  },
                  link: "docs/how_to/import_graph",
                },
                { label: "Configuration File", link: "docs/how_to/config" },
                { label: "Use with SSH", link: "docs/how_to/ssh" },
              ],
            },
            {
              label: "Reference",
              items: [
                { label: 'API Rust Docs', link: 'https://docs.rs/code2prompt_core' },
              ]},
          ],
        },
        { label: "Welcome 👋", link: "docs/welcome" },
        {
          label: "Vision 🔮",
          link: "docs/vision",
        },
      ],
      plugins: [
        starlightBlog({
          authors: {
            ODAncona: {
              name: "Olivier D'Ancona",
              title: "ML Engineer",
              picture: "assets/images/odancona.png",
              url: "https://www.linkedin.com/in/odancona/",
            },
          },
        }),
      ],
    }),
    react(),
    mdx(),
    sitemap(),
  ],

  markdown: {
    processor: unified({
      remarkPlugins: [remarkMath],
      rehypePlugins: [rehypeMathjax],
    }),
  },

  vite: {
    plugins: [tailwindcss()],
  },
  image: {
    service: passthroughImageService(),
  },
});

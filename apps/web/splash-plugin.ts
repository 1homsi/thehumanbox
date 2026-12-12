import { readFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import type { Plugin } from 'vite'

// Inline artwork and critical styles in both dev and production. The first
// paint must not wait for React, the simulation, or additional asset requests.
export function splashPlugin(): Plugin {
  const scenes = ['nap', 'gust', 'hug', 'frog']
  return {
    name: 'thb-splash',
    transformIndexHtml: {
      order: 'pre',
      handler(html, { server, filename }) {
        if (!html.includes('<!-- splash -->')) return html
        const read = (file: string) => {
          const path = resolve(dirname(filename), 'src/splash', file)
          server?.watcher.add(path)
          return readFileSync(path, 'utf8')
        }
        const art = scenes.map((name) => read('scenes/' + name + '.svg')).join('\n')
        const camp = read('campsite.svg').replace('<!-- scenes -->', art)
        const styles = [
          '../styles/text-colors.css',
          'campsite.css',
          ...scenes.map((name) => 'scenes/' + name + '.css'),
          'splash.css', // Reduced-motion overrides must follow every scene.
        ]
        return html
          .replace('<!-- splash-styles -->', '<style>\n' + styles.map(read).join('\n') + '</style>')
          .replace(
            '<!-- splash -->',
            read('splash.html').replace('__SCENES__', scenes.join(' ')).replace('<!-- campsite -->', camp),
          )
      },
    },
  }
}

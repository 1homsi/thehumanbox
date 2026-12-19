// Render the game's actual home sprites for visual review: node scripts/civic-homes.mjs > homes.svg
import { historicalStyles } from "../apps/web/src/game/model/historical-styles.ts";
import { lookOfName } from "../apps/web/src/game/model/era-branches.ts";
import { home } from "../apps/web/src/game/render/pixel-art/buildings/home-by-era.ts";
import { hexOf } from "../apps/web/src/game/render/pixel-art/palette.ts";

const space = process.argv.includes("--space");
const styles = space ? historicalStyles.slice(43, 83) : historicalStyles.slice(33, 43);
if (styles.length !== (space ? 40 : 10)) throw new Error("Incomplete era preview");
console.log(
  `<svg xmlns="http://www.w3.org/2000/svg" width="1100" height="${250 * Math.ceil(styles.length / 5)}">`,
);
console.log('<rect width="100%" height="100%" fill="#233441"/>');
for (const [i, { name }] of styles.entries()) {
  const art = home({
    kind: "Hut",
    fw: 2,
    fh: 2,
    variant: 0,
    night: process.argv.includes("--night") ? 1 : 0,
    tier: 0,
    era: lookOfName(name),
    state: "",
    land: "",
  });
  const cx = 110 + (i % 5) * 220;
  const floor = 195 + Math.floor(i / 5) * 250;
  const scale = Math.floor(185 / Math.max(art.w, art.h));
  console.log(
    `<text x="${cx}" y="${floor + 30}" fill="white" text-anchor="middle" font-family="monospace">${name}</text>`,
  );
  console.log(
    `<g transform="translate(${cx - Math.floor((art.w * scale) / 2)} ${floor - art.h * scale}) scale(${scale})">`,
  );
  const paths = new Map();
  for (let y = 0; y < art.h; y++) {
    for (let x = 0; x < art.w;) {
      const c = art.get(x, y);
      const start = x++;
      while (x < art.w && art.get(x, y) === c) x++;
      if (c)
        paths.set(c, (paths.get(c) ?? "") + `M${start} ${y}H${x}v1H${start}Z`);
    }
  }
  for (const [c, d] of paths)
    console.log(`<path fill="${hexOf(c)}" d="${d}"/>`);
  console.log("</g>");
}
console.log("</svg>");

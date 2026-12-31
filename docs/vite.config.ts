import tailwindcss from "@tailwindcss/vite";
import { fumadocsMdx } from "fumadocs-mdx/vite";
import press from "fumapress/vite";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [
    press({ components: "./src/components/mdx-components.tsx" }),
    fumadocsMdx(),
    tailwindcss(),
  ],
  // Keep TranslationProvider on the same React instance as the dev SSR renderer.
  ssr: { noExternal: ["@fuma-translate/react"] },
  // Process both sides of the Base UI alias so RSC sees the MDX client boundaries.
  environments: {
    rsc: { resolve: { noExternal: ["fumadocs-ui", "@fumadocs/ui"] } },
  },
  resolve: {
    tsconfigPaths: true,
  },
});

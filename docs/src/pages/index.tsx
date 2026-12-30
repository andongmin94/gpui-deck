import type { WakuRouteConfig } from "fumapress";

import { i18n } from "@/lib/i18n";
import { SITE_NAME } from "@/lib/site";

export function getConfig(): WakuRouteConfig {
  return { autoI18n: false, data: { title: SITE_NAME, noindex: true } };
}

export default function LanguageRedirect() {
  const fallback = `/${i18n.defaultLanguage}`;
  return (
    <>
      <script>{`
        const supported = ${JSON.stringify(i18n.languages)};
        const lang = navigator.languages
          .map(tag => tag.split("-")[0].toLowerCase())
          .find(code => supported.includes(code)) ?? ${JSON.stringify(i18n.defaultLanguage)};
        location.replace("/" + lang + location.search + location.hash);
      `}</script>
      <noscript>
        <meta httpEquiv="refresh" content={`0; url=${fallback}`} />
        <a href={fallback}>{SITE_NAME}</a>
      </noscript>
    </>
  );
}

import type { APIRoute } from "astro";
import { getCollection } from "astro:content";

const staticPages = ["/", "/blog/", "/projects/", "/subscription/"];

type SitemapUrl = {
  path: string;
  lastmod?: Date;
};

export const GET: APIRoute = async ({ site }) => {
  const posts = await getCollection("blog");
  const urls: SitemapUrl[] = [
    ...staticPages.map((path) => ({ path })),
    ...posts.map((post) => ({
      path: `/blog/${post.slug}/`,
      lastmod: post.data.updatedDate ?? post.data.pubDate,
    })),
  ];

  const body = `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${urls
  .map(({ path, lastmod }) => {
    const lastmodTag = lastmod
      ? `\n    <lastmod>${lastmod.toISOString().slice(0, 10)}</lastmod>`
      : "";

    return `  <url>
    <loc>${new URL(path, site).href}</loc>${lastmodTag}
  </url>`;
  })
  .join("\n")}
</urlset>`;

  return new Response(body, {
    headers: {
      "Content-Type": "application/xml",
    },
  });
};

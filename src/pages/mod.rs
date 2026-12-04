//! Site page definitions.

use super::*;

pub mod blog;
pub mod error;
pub mod index;
pub mod links;
pub mod meta;
pub mod projects;
pub mod slashpages;

/// All pages helper.
pub struct Pages {
    pub index: index::IndexPage,
    pub blogs: blog::BlogpostPages,
    pub links: links::LinksPage,
    pub projects: projects::ProjectsPage,
    pub slashpages: slashpages::SlashPages,
    pub error: error::ErrorPage,
    #[allow(unused)]
    pub meta: meta::MetaPages,
    router: Router<Site>,
}

impl Pages {
    /// Generate helper for all pages.
    pub fn new(packed_data: Arc<PackedData>) -> Result<Self> {
        let mut pages = Pages {
            index: index::IndexPage::new(packed_data.clone())?,
            blogs: blog::BlogpostPages::new(packed_data.clone())?,
            links: links::LinksPage::new(packed_data.clone())?,
            projects: projects::ProjectsPage::new(packed_data.clone())?,
            slashpages: slashpages::SlashPages::new(packed_data.clone())?,
            error: error::ErrorPage::new(packed_data.clone())?,
            meta: meta::MetaPages::new(packed_data.clone())?,
            router: Router::<Site>::new(),
        };

        // Build router & sitemap:

        let build_time =
            chrono::DateTime::<chrono::FixedOffset>::parse_from_rfc3339(env!("BUILD_TIME"))?;
        let mut sitemap = SiteMapBuilder::default();

        pages.router = pages.router.route("/", get(pages::index::visit_index));
        sitemap.add_page("/", build_time.clone());

        pages.router = pages
            .router
            .route("/blog", get(pages::blog::visit_blog_index));
        sitemap.add_page("/blog", build_time.clone());
        pages.router = pages.router.redirect("/archive", "/blog");
        pages.router = pages
            .router
            .route("/blog.feed", get(pages::blog::visit_blog_feed));
        pages.router = pages
            .router
            .route("/blog/{:path}", get(pages::blog::visit_blog));
        for post in pages.blogs.posts() {
            if post.unpublished {
                continue;
            }
            sitemap.add_page(
                format!("/blog/{}", &post.uri),
                chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                    chrono::NaiveDateTime::new(
                        post.date.clone(),
                        chrono::NaiveTime::from_hms_opt(12, 0, 0)
                            .ok_or_else(|| anyhow!("Failed to create time."))?,
                    ),
                    chrono::Utc,
                )
                .into(),
            );
        }
        pages.router = pages.router.route(
            "/blog/media/{*resource}",
            get(pages::blog::get_blog_resource),
        );
        pages.router = pages
            .router
            .route("/blog/tag/{:tag}", get(pages::blog::visit_tag));
        pages.router = pages.router.redirect("/feed", "/blog.feed");
        pages.router = pages.router.redirect("/feed.xml", "/blog.feed");
        pages.router = pages.router.redirect("/atom.xml", "/blog.feed");

        pages.router = pages
            .router
            .route("/links", get(pages::links::visit_links_index));
        sitemap.add_page("/links", build_time.clone());
        pages.router = pages.router.redirect("/bookmarks", "/links");
        pages.router = pages.router.redirect("/postroll", "/links");
        pages.router = pages
            .router
            .route("/links/feed.xml", get(pages::links::visit_links_feed));
        pages.router = pages.router.redirect("/links.feed", "/links/feed.xml");
        pages.router = pages.router.redirect("/links/atom.xml", "/links/feed.xml");

        pages.router = pages
            .router
            .route("/projects", get(pages::projects::visit_projects));
        sitemap.add_page("/projects", build_time.clone());

        pages.router = pages
            .slashpages
            .add_routes(pages.router, &mut sitemap, build_time.clone());

        pages.router = pages.router.fallback(get(pages::error::visit_404));

        pages.router = pages
            .router
            .route("/sitemap.xml", get(pages::meta::sitemap));
        pages.router = pages.router.route("/version", get(pages::meta::version));

        pages.meta.sitemap = sitemap.build()?;

        Ok(pages)
    }

    pub fn router(&self) -> Router<Site> {
        self.router.clone()
    }
}

/// Embedded page templates.
#[derive(RustEmbed)]
#[folder = "resources/pages"]
#[include = "*.html.hbs"]
struct EmbeddedPages;

struct SiteMapBuilder {
    pages: Vec<SiteMapPage>,
}

impl Default for SiteMapBuilder {
    fn default() -> Self {
        Self { pages: Vec::new() }
    }
}

impl SiteMapBuilder {
    fn add_page(
        &mut self,
        url: impl Into<String>,
        last_modified: chrono::DateTime<chrono::FixedOffset>,
    ) {
        self.pages.push(SiteMapPage {
            url: url.into(),
            last_modified,
        });
    }

    fn build(&self) -> Result<String> {
        let mut urls = Vec::<sitemap_rs::url::Url>::new();
        for page in &self.pages {
            urls.push(
                sitemap_rs::url::Url::builder(format!(
                    "https://hachha.dev/{}",
                    match page.url.strip_prefix("/") {
                        Some(rest) => rest,
                        None => &page.url,
                    }
                ))
                .last_modified(page.last_modified.clone())
                .change_frequency(sitemap_rs::url::ChangeFrequency::Weekly)
                .build()?,
            )
        }

        let url_set = sitemap_rs::url_set::UrlSet::new(urls).unwrap();
        let mut buf: Vec<u8> = Vec::<u8>::new();
        url_set.write(&mut buf).unwrap();

        Ok(String::from_utf8(buf)?)
    }
}

struct SiteMapPage {
    url: String,
    last_modified: chrono::DateTime<chrono::FixedOffset>,
}

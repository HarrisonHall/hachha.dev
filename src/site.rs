//! Site state management.

use super::*;

use clap::Parser;
use handlebars::Handlebars;

/// Shareable site state wrapper.
#[derive(Clone)]
pub struct Site(Arc<SiteState>);

impl Site {
    /// Generate shared site.
    pub async fn new() -> Result<Self> {
        Ok(Site(Arc::new(SiteState::new().await?)))
    }

    /// Serve site.
    pub async fn serve(&self) -> Result<()> {
        // Set up routing:
        let mut router = Router::new();

        // Add base routes:
        router = router.route("/styles/{*path}", get(resources::get_style));
        router = router.route("/theme.css", get(theme::get_theme));
        router = router.route("/fonts/{*path}", get(resources::get_font));
        router = router.route("/media/{*path}", get(resources::get_media));
        router = router.route("/favicon.ico", get(resources::get_favicon));
        router = router.route("/robots.txt", get(resources::get_robots_txt));

        // Add page routes:
        router = router.merge(self.0.pages.router());

        // Custom routes:
        router = router.redirect("/parks", "https://parks.hachha.dev");

        // Add logging layer:
        router = router.layer(tower_http::trace::TraceLayer::new_for_http());

        // Add self as state:
        let app = router.with_state(self.clone());

        // Serve:
        tracing::info!("Serving haccha.dev on {}", self.config().port);
        tracing::debug!("Debug @ http://127.0.0.1:{}", self.config().port);
        let addr = SocketAddr::from(([0, 0, 0, 0], self.config().port));
        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app.into_make_service()).await?;

        Ok(())
    }

    /// Get config.
    pub fn config(&self) -> &SiteConfig {
        &self.0.config
    }

    /// Get db.
    pub fn db(&self) -> &Database {
        &self.0.db
    }

    /// Get pages.
    pub fn pages(&self) -> Arc<Pages> {
        match cfg!(debug_assertions) {
            true => match pages::Pages::new(self.packed_data()) {
                Ok(pages) => Arc::new(pages),
                Err(e) => {
                    tracing::error!("Unable to rebuild pages!");
                    panic!("{e}");
                }
            },
            false => self.0.pages.clone(),
        }
    }

    /// Get theme provider.
    pub fn theme_provider(&self) -> Arc<ThemeProvider> {
        self.0.theme_provider.clone()
    }

    /// Get packed data.
    pub fn packed_data(&self) -> Arc<PackedData> {
        self.0.packed_data.clone()
    }

    /// Get page cache.
    pub fn page_cache(&self) -> &Cache<RenderedHtml> {
        &self.0.page_cache
    }

    /// Generate base context.
    pub fn base_context(&self) -> serde_json::Value {
        let current_time = chrono::Utc::now();
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "year": current_time.year(),
        })
    }

    /// Render page with templater given json values.
    pub fn render_page(&self, page: impl AsRef<str>, metadata: &serde_json::Value) -> RenderedHtml {
        // Compute complete json to render page.
        let mut render_context = self.base_context();
        if util::merge_json(&mut render_context, metadata).is_err() {
            tracing::error!("Unable to merge json to render page.");
            return RenderedHtml::new(pages::error::WORST_CASE_404);
        };

        RenderedHtml::new(
            match self
                .0
                .templater
                .render_template(page.as_ref(), &render_context)
            {
                Ok(rendered_page) => {
                    let updated_rendered_page =
                        rendered_page.replace("<img ", "<img loading=\"lazy\" ");
                    updated_rendered_page
                }
                Err(e) => {
                    tracing::error!("Error rendering page: {e}");
                    pages::error::WORST_CASE_404.to_string()
                }
            },
        )
    }
}

/// Site state.
struct SiteState {
    config: SiteConfig,
    db: Arc<Database>,
    templater: Arc<Handlebars<'static>>,
    pages: Arc<Pages>,
    theme_provider: Arc<ThemeProvider>,
    packed_data: Arc<PackedData>,
    page_cache: Cache<RenderedHtml>,
}

impl SiteState {
    /// Generate new site object.
    async fn new() -> Result<Self> {
        // Parse arguments.
        let args: SiteConfig = SiteConfig::parse();

        // Set logging.
        color_eyre::install()?;
        util::init_logging(args.debug)?;

        // Parse packed data into memory.
        let packed_data = Arc::new(PackedData::new(args.packed_data())?);

        // Configure site struct.
        Ok(SiteState {
            db: Arc::new(Database::new("site.db").await?),
            templater: Arc::new(create_templater()?),
            pages: Arc::new(Pages::new(packed_data.clone())?),
            theme_provider: Arc::new(ThemeProvider::new(packed_data.clone())?),
            page_cache: Cache::new(args.cache_timeout),
            packed_data,
            config: args,
        })
    }
}

/// CLI arguments for server.
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct SiteConfig {
    /// Port to serve on.
    #[arg(short, long, value_name = "PORT", default_value_t = 8443)]
    pub port: u16,
    /// Log file path.
    #[arg(long, value_name = "PACKED_DATA_PATH")]
    pub packed_data: Option<PathBuf>,
    /// Log file path.
    #[arg(long, value_name = "LOG_PATH")]
    pub log: Option<String>,
    /// Timeout for cache (seconds).
    #[arg(long, default_value_t = 5.0 * 60.0)]
    pub cache_timeout: f32,
    /// Debug logging.
    #[arg(short, long, default_value_t = false)]
    pub debug: bool,
}

impl SiteConfig {
    fn packed_data(&self) -> PathBuf {
        match &self.packed_data {
            Some(path) => path.clone(),
            None => "./site.tgz".into(),
        }
    }
}

#[derive(RustEmbed)]
#[folder = "resources/templates/"]
#[include = "*.html.hbs"]
pub struct Templates;

/// Create handlebars templater for the site.
fn create_templater<'a>() -> Result<Handlebars<'a>> {
    use handlebars::handlebars_helper;

    let mut templater = Handlebars::new();

    // Register templates.
    for item in Templates::iter() {
        let raw_template = match Templates::get(&item) {
            Some(raw) => raw,
            None => bail!("Unabel to get template for templater: {item:?}"),
        };
        let template = std::str::from_utf8(&raw_template.data)?;
        let template_name: String = item.to_string(); //.strip_prefix("templates/").expect("...").to_owned();
        let res = templater.register_partial(&format!("templates/{}", template_name), template);
        if res.is_err() {
            tracing::error!("Unable to register partial {}: {:?}", template_name, res);
        }
    }

    // Compile markdown to html.
    handlebars_helper!(markdown_helper: |content: String| {
        let mut options = comrak::Options::default();
        options.extension.strikethrough = true;
        options.extension.table = true;
        options.extension.tasklist = true;
        options.extension.autolink = true;
        options.extension.header_id_prefix_in_href = true;
        options.extension.header_id_prefix = Some("".into());
        options.extension.footnotes = true;
        options.extension.inline_footnotes = true;
        options.extension.alerts = true;
        options.extension.shortcodes = true;
        options.extension.wikilinks_title_before_pipe = true;
        options.extension.underline = true;
        options.extension.subscript = true;
        options.extension.superscript = true;
        options.extension.spoiler = true;
        options.extension.greentext = true;
        options.extension.cjk_friendly_emphasis = true;
        options.extension.subtext = true;
        options.extension.highlight = true;

        options.render.gfm_quirks = true;
        options.render.github_pre_lang = true;
        options.render.r#unsafe = true;
        // options.extension.phoenix_heex = true;

        // FUTURE: Look at HeadingAdapter to make clickable.

        let mut as_html = comrak::markdown_to_html(&content, &options);

        if let Ok(icon_re) = regex::Regex::new(r"\{\{\s*icon\s*(?P<icon>\S+)\s*\}\}") {
            as_html = icon_re.replace_all(&as_html, "<i class=\"ph-fill ph-$icon\"></i>").to_string();
        } else {
            tracing::error!("Failed to compile icon regex.");
        }

        as_html
    });

    // Allow html to be rendered normally (not escaped)-- dangerous, if used incorrectly.
    handlebars_helper!(html_helper: |content: String| {
        content
    });

    // Compare strings.
    handlebars_helper!(matches_helper: |a: String, b: String| {
        a == b
    });

    // Easily map to icon.
    handlebars_helper!(icon_helper: |icon: String| {
        format!("<i class=\"ph-fill ph-{icon}\"></i>")
    });

    // Register helpers.
    templater.register_helper("markdown", Box::new(markdown_helper));
    templater.register_helper("html", Box::new(html_helper));
    templater.register_helper("matches", Box::new(matches_helper));
    templater.register_helper("icon", Box::new(icon_helper));

    Ok(templater)
}

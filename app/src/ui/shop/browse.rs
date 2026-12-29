//! The Browse page (module 821816, `pageWrapper_4Qm5zV`): the sort select and the filter toggle, the filter panel at the
//! right, and below them either the catalog's collections (a banner and the cards of each) or the answer of a search.
//! A collection page (a category's own page) reuses the grid under that category's banner.

use super::data::{self, Category, Filters, Sort};
use super::{Root, color, icon, text};
use crate::parity::Parity;
use gpui::{
    AnyElement, Context, IntoElement, ListAlignment, ListOffset, ListState, SharedString, Window,
    div, img, list, prelude::*, px,
};

/// How many collections one page of the catalog read asks for (module 821816's page size).
const PAGE: u32 = 5;
/// How many products one page of `/shop/search` asks for on the Browse tab.
pub(in crate::ui) const SEARCH_PAGE_SIZE: u32 = 24;
const COLUMN_GAP: f32 = 24.;

const ITEM_TYPES: [(&str, &str); 5] = [
    ("Avatar Decorations", "AVATAR_DECORATION"),
    ("Nameplates", "NAMEPLATE"),
    ("Profile Effects", "PROFILE_EFFECT"),
    ("Profile Frames", "PROFILE_FRAME"),
    ("Bundles", "BUNDLE"),
];
const COLORS: [(&str, &str); 10] = [
    ("#9B59B6", "COLLECTIBLES_COLOR_PURPLE"),
    ("#3498DB", "COLLECTIBLES_COLOR_BLUE"),
    ("#2ECC71", "COLLECTIBLES_COLOR_GREEN"),
    ("#A0522D", "COLLECTIBLES_COLOR_BROWN"),
    ("#F1C40F", "COLLECTIBLES_COLOR_YELLOW"),
    ("#E67E22", "COLLECTIBLES_COLOR_ORANGE"),
    ("#E74C3C", "COLLECTIBLES_COLOR_RED"),
    ("#EC407A", "COLLECTIBLES_COLOR_PINK"),
    ("#FFFFFF", "COLLECTIBLES_COLOR_WHITE"),
    ("#262626", "COLLECTIBLES_COLOR_BLACK"),
];
const THEMES: [(&str, &str, &str); 10] = [
    ("Anime", "COLLECTIBLES_THEME_ANIME", "shop_theme_anime"),
    ("Gaming", "COLLECTIBLES_THEME_GAMING", "shop_theme_gaming"),
    (
        "Cute & Cozy",
        "COLLECTIBLES_THEME_CUTE_COZY",
        "shop_theme_cute_cozy",
    ),
    ("Sci-Fi", "COLLECTIBLES_THEME_SCI_FI", "shop_theme_sci_fi"),
    (
        "Food & Drinks",
        "COLLECTIBLES_THEME_FOOD_DRINKS",
        "shop_theme_food_drinks",
    ),
    (
        "Fantasy",
        "COLLECTIBLES_THEME_FANTASY",
        "shop_theme_fantasy",
    ),
    (
        "Animals & Pets",
        "COLLECTIBLES_THEME_ANIMALS_PETS",
        "shop_theme_animals_pets",
    ),
    ("Nature", "COLLECTIBLES_THEME_NATURE", "shop_theme_nature"),
    (
        "Movies & TV",
        "COLLECTIBLES_THEME_MOVIES_TV_SHOWS",
        "shop_theme_movies_tv",
    ),
    (
        "Dark & Moody",
        "COLLECTIBLES_THEME_DARK_MOODY",
        "shop_theme_dark_moody",
    ),
];

/// Module 812760 (`LimitedTimeBadge`): formats remaining days badge when `unpublished_at` is
/// within `<= 60` days (`8gsP5M` `"{days} days left in Shop"` when `days > 1`, `Bc13HF` `"Last day to buy"` when `<= 1`).
pub(super) fn catalog_limited_time_badge_label(
    unpublished_at: Option<&str>,
    now: chrono::DateTime<chrono::Utc>,
) -> Option<String> {
    let raw = unpublished_at?;
    let end = chrono::DateTime::parse_from_rfc3339(raw)
        .ok()?
        .with_timezone(&chrono::Utc);
    let secs = (end - now).num_seconds();
    if secs <= 0 {
        return None;
    }
    let days = (secs + 86_399) / 86_400;
    if days > 60 {
        return None;
    }
    if days > 1 {
        Some(dc_intl::format(
            "8gsP5M",
            &[("days", dc_intl::Arg::Num(days as f64))],
        ))
    } else {
        Some(dc_intl::t("Bc13HF").to_owned())
    }
}

impl Root {
    /// Whether the Browse tab is showing paginated `/shop/search` results (filters, search query, or explicit sort)
    /// rather than the default collections catalog.
    fn shop_browse_uses_search(&self) -> bool {
        !self.shop.filters.is_empty() || self.shop.sort_chosen
    }

    /// Total pages known for the current Shop Browse search results.
    pub(in crate::ui) fn shop_browse_total_pages(&self) -> u64 {
        let Some(results) = self.shop.results.as_ref() else {
            return 1;
        };
        let selected = u64::from(self.shop.browse_page.max(1));
        match results.total {
            Some(total) => total.div_ceil(u64::from(SEARCH_PAGE_SIZE)).max(1),
            None => (selected.max(u64::from(self.shop.browse_max_page))
                + u64::from(results.has_more))
            .max(1),
        }
    }

    /// Turns the Shop Browse search paginator to 1-indexed `page` and scrolls back to the top.
    pub(in crate::ui) fn shop_browse_set_page(&mut self, page: u64, cx: &mut Context<Self>) {
        let next = page.max(1).min(u64::from(u32::MAX)) as u32;
        self.shop.browse_jump = None;
        if self.shop.browse_page.max(1) == next && self.shop.results.is_some() {
            return;
        }
        self.shop.browse_page = next;
        if next > self.shop.browse_max_page {
            self.shop.browse_max_page = next;
        }
        if let Some(list) = &self.shop.browse_list {
            list.scroll_to(ListOffset {
                item_ix: 0,
                offset_in_item: px(0.),
            });
        }
        self.shop_run_search();
        if !crate::ui::regions::wake_kinds(cx, &[crate::ui::regions::Kind::Shop]) {
            cx.notify();
        }
    }

    /// Starts the reads the Browse page needs: the first catalog page, or the search for the chosen filters/sort.
    pub(super) fn shop_browse_enter(&mut self) {
        if self.shop_browse_uses_search() {
            self.shop_run_search();
        } else {
            self.shop_catalog_page(0);
        }
    }

    fn shop_catalog_page(&mut self, page: u32) {
        let key = format!("shop:collections:{page}");
        self.shop_request(&key, data::collections_route(page * PAGE, PAGE));
    }

    /// The search read for the current filters, sort, and page; its key names them so cached pages flip instantly.
    fn shop_run_search(&mut self) {
        let page = self.shop.browse_page.max(1);
        let offset = (page - 1) * SEARCH_PAGE_SIZE;
        let route = data::search_route(&self.shop.filters, self.shop.sort, offset, SEARCH_PAGE_SIZE);
        let key = format!("shop:search:{}", route.len() as u64 * 31 + hash(&route));
        if let Some(body) = self.fetched.get(&key).cloned() {
            let parsed = data::parse_search_page(&body);
            self.shop_need_products(&parsed.skus);
            self.shop.results = Some(parsed);
        } else {
            self.shop.results = None;
        }
        self.shop.results_key = key.clone();
        self.shop_request(&key, route);
    }

    /// Virtualized Browse tab (controls + either paginated search results or infinite-scrolling collections catalog).
    pub(super) fn shop_browse_virtual(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let filters_open = self.shop.filters_open;
        let uses_search = self.shop_browse_uses_search();
        // The page's 20px left and 12px right padding.
        let width = (self.shop_content_width(window) - 32.).max(0.);
        let (columns, column) = data::feed_columns(width);

        #[derive(Clone)]
        enum BrowseRow {
            Controls,
            Loading,
            CategoryBanner(usize),
            CardRow(Vec<String>),
            Pager,
        }

        let mut plan: Vec<BrowseRow> = vec![BrowseRow::Controls];
        let query_sig: u64 = if uses_search {
            hash(&self.shop.results_key) ^ (columns as u64).rotate_left(17)
        } else {
            (columns as u64).rotate_left(17)
        };

        if uses_search {
            match self.shop.results.as_ref() {
                Some(results) => {
                    let shown: Vec<String> = results
                        .skus
                        .iter()
                        .filter(|sku| !self.shop.absent.contains(*sku))
                        .cloned()
                        .collect();
                    for chunk in shown.chunks(columns) {
                        plan.push(BrowseRow::CardRow(chunk.to_vec()));
                    }
                    if self.shop_browse_total_pages() > 1 {
                        plan.push(BrowseRow::Pager);
                    }
                }
                None => plan.push(BrowseRow::Loading),
            }
        } else {
            for (cat_ix, category) in self.shop.collections.iter().enumerate() {
                plan.push(BrowseRow::CategoryBanner(cat_ix));
                let shown: Vec<String> = category
                    .products
                    .iter()
                    .map(|p| p.sku_id.clone())
                    .filter(|sku| !self.shop.absent.contains(sku))
                    .collect();
                for chunk in shown.chunks(columns) {
                    plan.push(BrowseRow::CardRow(chunk.to_vec()));
                }
            }
        }

        let item_count = plan.len();
        let list_state = self
            .shop
            .browse_list
            .get_or_insert_with(|| ListState::new(0, ListAlignment::Top, px(600.)))
            .clone();
        let (prev_search, prev_sig, prev_count) = self.shop.browse_list_sig;
        if prev_search != uses_search || prev_sig != query_sig || item_count < prev_count {
            list_state.reset(item_count);
        } else if item_count > prev_count {
            list_state.splice(prev_count..prev_count, item_count - prev_count);
        }
        self.shop.browse_list_sig = (uses_search, query_sig, item_count);

        if !uses_search {
            let loaded = self.shop.collections.len();
            let total = self.shop.collections_total as usize;
            let max = f32::from(list_state.max_offset_for_scrollbar().y);
            let scrolled = -f32::from(list_state.scroll_px_offset_for_scrollbar().y);
            let near_end = max <= 0.
                || scrolled + 600. >= max
                || list_state.is_scrolled_to_end() == Some(true);
            if near_end && loaded < total {
                let next = (loaded as u32).div_ceil(PAGE);
                self.shop_catalog_page(next);
            }
        }

        let plan = std::rc::Rc::new(plan);
        let rows = list(
            list_state.clone(),
            cx.processor(move |this, index: usize, window, cx| {
                let Some(row) = plan.get(index) else {
                    return div().into_any_element();
                };
                match row {
                    BrowseRow::Controls => this.shop_browse_controls(cx),
                    BrowseRow::Loading => div().pt(px(24.)).h(px(400.)).into_any_element(),
                    BrowseRow::CategoryBanner(cat_ix) => {
                        let Some(category) = this.shop.collections.get(*cat_ix).cloned() else {
                            return div().into_any_element();
                        };
                        div()
                            .pt(px(24.))
                            .w_full()
                            .child(this.shop_category_banner(&category, cx))
                            .into_any_element()
                    }
                    BrowseRow::CardRow(skus) => {
                        let mut grid = div().w_full().flex().gap(px(COLUMN_GAP));
                        for sku in skus {
                            grid = grid.child(this.shop_card(sku, Some(column), window, cx));
                        }
                        div()
                            .pt(px(24.))
                            .w_full()
                            .child(grid)
                            .into_any_element()
                    }
                    BrowseRow::Pager => div()
                        .pt(px(24.))
                        .w_full()
                        .children(this.shop_browse_pager(cx))
                        .into_any_element(),
                }
            }),
        )
        .size_full()
        .pl(px(20.))
        .pr(px(12. + super::GUTTER))
        .pb(px(40.));

        let panel = filters_open.then(|| self.shop_filter_panel(cx));
        div()
            .id("shop-scroll")
            .parity("shop-browse")
            .relative()
            .size_full()
            .child(rows)
            .child(crate::ui::scrollbar::list_vertical(
                list_state,
                crate::ui::scrollbar::GUTTER,
                false,
                None,
                None,
            ))
            .children(panel)
            .into_any_element()
    }

    fn shop_browse_controls(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let filters_open = self.shop.filters_open;
        let sort = self.shop.sort;
        let label = dc_intl::tr(match sort {
            Sort::Recent => "Recently Added",
            Sort::PriceLow => "Price: Low to High",
            Sort::PriceHigh => "Price: High to Low",
            Sort::Popular | Sort::Recommended => "Popular",
            Sort::Relevance => "Relevance",
        });
        let mut options = vec![
            ("Recently Added", Sort::Recent),
            ("Price: Low to High", Sort::PriceLow),
            ("Price: High to Low", Sort::PriceHigh),
            ("Popular", Sort::Popular),
        ];
        if !self.shop.filters.search.is_empty() {
            options.push(("Relevance", Sort::Relevance));
        }
        let select = self.shop_select(
            "shop-browse-sort",
            label,
            200.,
            self.shop.sort_open,
            |this, open, cx| {
                this.shop.sort_open = open;
                cx.notify();
            },
            &options,
            |this, sort, cx| {
                this.shop.sort = sort;
                this.shop.sort_chosen = true;
                this.shop.sort_open = false;
                this.shop.browse_page = 1;
                this.shop.browse_max_page = 1;
                this.shop.browse_jump = None;
                this.shop_browse_enter();
                cx.notify();
            },
            cx,
        );
        let toggle = div()
            .id("shop-filters-toggle")
            .parity("shop-filters-toggle")
            .h(px(40.))
            .px(px(14.))
            .rounded(px(crate::ui::theme_radius(8.)))
            .bg(color("--background-mod-subtle"))
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .hover(|button| button.bg(color("--background-mod-strong")))
            .on_click(cx.listener(|this, _, _, cx| {
                this.shop.filters_open = !this.shop.filters_open;
                cx.notify();
            }))
            .child(
                text(16., 20., 500., "--text-strong").child(dc_intl::tr(if filters_open {
                    "Hide Filters"
                } else {
                    "Show Filters"
                })),
            )
            .child(icon("shop_filters", 20., "--text-strong"));
        div()
            .parity("shop-controls")
            .w_full()
            .pt(px(20.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(self.shop_results_title())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                text(16., 20., 600., "--text-default")
                                    .child(dc_intl::tr("Sort by")),
                            )
                            .child(select),
                    )
                    .child(toggle),
            )
            .into_any_element()
    }

    /// The count line at the left of the controls ("12 results for ..."), empty in catalog mode.
    fn shop_results_title(&self) -> gpui::Div {
        let filters = &self.shop.filters;
        if !self.shop_browse_uses_search() {
            return div();
        }
        let Some(results) = self.shop.results.as_ref() else {
            return div();
        };
        let count = results.total.unwrap_or_else(|| {
            u64::from(self.shop.browse_page.max(1) - 1) * u64::from(SEARCH_PAGE_SIZE)
                + results.skus.len() as u64
        });
        let title = if !filters.search.is_empty() {
            dc_intl::format(
                "KJMJOz",
                &[
                    ("search", filters.search.clone().into()),
                    (
                        "count",
                        if results.total.is_none() && results.has_more {
                            format!("{count}+").into()
                        } else {
                            count.to_string().into()
                        },
                    ),
                ],
            )
        } else if results.total.is_none() && results.has_more {
            format!("{count}+ results")
        } else {
            dc_intl::format("Aq+8wB", &[("count", dc_intl::Arg::Num(count as f64))])
        };
        div().child(text(20., 24., 600., "--text-strong").child(title))
    }

    fn shop_category_banner(&mut self, category: &Category, cx: &mut Context<Self>) -> AnyElement {
        let banner = self.shop_cover_left(
            category
                .catalog_banner_url
                .as_deref()
                .or(category.hero_banner_url.as_deref()),
            865. / 180.,
        );
        let logo = category
            .hero_logo_url
            .as_deref()
            .and_then(|url| self.shop_img_box(url, 175., 92.));
        // Module 812760: LimitedTimeBadge (<= 60 days) + View Collection (`o1ol+T`) round arrow button.
        let limited_badge = catalog_limited_time_badge_label(
            category.unpublished_at.as_deref(),
            chrono::Utc::now(),
        );
        let id = category.sku_id.clone();
        let arrow_id = id.clone();
        let view_collection_btn = self.with_tip(
            format!("shop-category-view-tip-{arrow_id}"),
            crate::ui::tooltip::Tip::text(dc_intl::t("o1ol+T"), crate::ui::tooltip::Side::Top),
            div()
                .id(SharedString::from(format!("shop-category-view-{arrow_id}")))
                .size(px(32.))
                .rounded_full()
                .bg(gpui::rgba(0x00000099))
                .hover(|s| s.bg(gpui::rgba(0x000000cc)))
                .border_1()
                .border_color(gpui::rgba(0xffffff33))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.shop_open_collection(&arrow_id, cx);
                }))
                .child(icon("chevron_right", 18., "--white")),
            cx,
        );
        div()
            .id(SharedString::from(format!("shop-category-{id}")))
            .parity("shop-category")
            .relative()
            .w_full()
            .h(px(180.))
            .rounded(px(crate::ui::theme_radius(32.)))
            .overflow_hidden()
            .bg(crate::ui::settings::client_theme::solid("--background-base-low"))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.shop_open_collection(&id, cx)))
            .children(banner)
            .children(logo.map(|logo| {
                div()
                    .absolute()
                    .left(px(52.))
                    .top_0()
                    .bottom_0()
                    .w(px(175.))
                    .flex()
                    .items_center()
                    .child(
                        img(logo)
                            .w(px(175.))
                            .h(px(92.))
                            .object_fit(gpui::ObjectFit::Contain),
                    )
            }))
            .children(limited_badge.map(|badge| {
                div()
                    .absolute()
                    .top(px(12.))
                    .right(px(16.))
                    .px(px(10.))
                    .py(px(4.))
                    .rounded(px(crate::ui::theme_radius(999.)))
                    .bg(gpui::rgba(0x000000b3))
                    .border_1()
                    .border_color(gpui::rgba(0xffffff29))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(gpui::FontWeight(600.))
                    .text_color(color("--white"))
                    .child(badge)
            }))
            .child(
                div()
                    .absolute()
                    .right(px(16.))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(view_collection_btn),
            )
            .into_any_element()
    }

    /// Fallback wishlist view when opened without a current user session.
    pub(super) fn shop_wishlist_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let skus = self.shop.wishlist_order.clone();
        let body = if skus.is_empty() {
            div()
                .h(px(200.))
                .flex()
                .items_center()
                .child(text(16., 20., 400., "--text-muted").child(dc_intl::t!("/X1ny6")))
                .into_any_element()
        } else {
            self.shop_grid(&skus, false, window, cx)
        };
        div()
            .parity("shop-wishlist-page")
            .flex()
            .flex_col()
            .gap(px(24.))
            .px(px(32.))
            .pt(px(32.))
            .pb(px(32.))
            .child(text(32., 40., 700., "--text-strong").child(dc_intl::t!("7lZ31J")))
            .child(body)
            .into_any_element()
    }

    /// The cards (`cardsContainer_Mqg79R`): as many columns of 246px or more as the page holds, 24px apart (three
    /// columns of 272.33 in the 865px page of the 1280 capture: `repeat(auto-fill, minmax(246px, 1fr))`).
    fn shop_grid(
        &mut self,
        skus: &[String],
        filters_open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let _ = filters_open;
        // The page's 20px left and 12px right padding.
        let width = (self.shop_content_width(window) - 32.).max(0.);
        let (columns, column) = data::feed_columns(width);
        let mut grid = div()
            .w_full()
            .grid()
            .grid_cols(columns as u16)
            .gap(px(COLUMN_GAP));
        let shown: Vec<String> = skus
            .iter()
            .filter(|sku| !self.shop.absent.contains(*sku))
            .cloned()
            .collect();
        for sku in &shown {
            grid = grid.child(self.shop_card(sku, Some(column), window, cx));
        }
        grid.into_any_element()
    }

    /// A category's own page: its banner and every product.
    pub(super) fn shop_collection_page(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let category = self
            .shop
            .home
            .categories
            .iter()
            .chain(self.shop.orbs.categories.iter())
            .chain(self.shop.collections.iter())
            .find(|category| category.sku_id == id)
            .cloned();
        let Some(category) = category else {
            return div().h(px(400.)).into_any_element();
        };
        let banner = self.shop_cover(
            category
                .catalog_banner_url
                .as_deref()
                .or(category.hero_banner_url.as_deref()),
        );
        let skus: Vec<String> = category.products.iter().map(|p| p.sku_id.clone()).collect();
        let grid = self.shop_grid(&skus, false, window, cx);
        let breadcrumb = self.shop_collection_breadcrumb(&category.name, cx);
        let related = self.shop_vault_and_related_row(cx);
        let footer = self.shop_collection_footer(cx);
        div()
            .parity("shop-collection")
            .w_full()
            .px(px(20.))
            .pt(px(20.))
            .pb(px(40.))
            .flex()
            .flex_col()
            .gap(px(24.))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(180.))
                    .rounded(px(crate::ui::theme_radius(16.)))
                    .overflow_hidden()
                    .bg(crate::ui::settings::client_theme::solid("--background-base-low"))
                    .children(banner)
                    .child(
                        div()
                            .absolute()
                            .top(px(10.))
                            .left(px(16.))
                            .child(breadcrumb),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(24.))
                            .bottom(px(16.))
                            .child(text(24., 32., 600., "--text-strong").child(category.name)),
                    ),
            )
            .child(grid)
            .child(related)
            .child(footer)
            .into_any_element()
    }

    /// `filterOverlay_4Qm5zV`: 262 by 562 over the right of the page, 16px padded, 24px between the sections.
    fn shop_filter_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let filters = self.shop.filters.clone();
        let heading =
            |label: &'static str| text(16., 20., 600., "--text-strong").child(dc_intl::tr(label));
        let checkbox = |id: String, label: &'static str, checked: bool| {
            div()
                .id(SharedString::from(id))
                .h(px(36.))
                .flex()
                .items_center()
                .gap(px(12.))
                .cursor_pointer()
                .child(
                    div()
                        .size(px(20.))
                        .flex_none()
                        .rounded(px(crate::ui::theme_radius(4.)))
                        .border(px(2.))
                        .border_color(color(if checked {
                            "--background-brand"
                        } else {
                            "--interactive-text-default"
                        }))
                        .when(checked, |box_| box_.bg(color("--background-brand")))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(checked, |box_| {
                            box_.child(icon("checkbox_check", 14., "--white"))
                        }),
                )
                .child(text(16., 20., 500., "--text-default").child(dc_intl::tr(label)))
        };
        let mut types = div().flex().flex_col();
        for (label, kind) in ITEM_TYPES {
            let on = filters.item_types.iter().any(|entry| entry == kind);
            types = types.child(
                checkbox(format!("shop-filter-type-{kind}"), label, on).on_click(cx.listener(
                    move |this, _, _, cx| {
                        Filters::toggled(&mut this.shop.filters.item_types, kind);
                        this.shop_filters_changed(cx);
                    },
                )),
            );
        }
        let only = div()
            .flex()
            .flex_col()
            .child(
                checkbox(
                    "shop-filter-orbs".into(),
                    "Orbs Eligible",
                    filters.orbs_eligible,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.shop.filters.orbs_eligible = !this.shop.filters.orbs_eligible;
                    this.shop_filters_changed(cx);
                })),
            )
            .child(
                checkbox("shop-filter-collabs".into(), "Collabs", filters.collabs).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.shop.filters.collabs = !this.shop.filters.collabs;
                        this.shop_filters_changed(cx);
                    }),
                ),
            );
        let mut swatches = div().flex().flex_wrap().gap(px(8.)).w(px(236.));
        for (hex, name) in COLORS {
            let on = filters.colors.iter().any(|entry| entry == name);
            let value = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
            swatches = swatches.child(
                div()
                    .id(SharedString::from(format!("shop-filter-color-{name}")))
                    .size(px(36.))
                    .flex_none()
                    .rounded_full()
                    .bg(gpui::rgb(value))
                    .border(px(2.))
                    .border_color(if on {
                        color("--text-strong")
                    } else {
                        gpui::Rgba {
                            a: 0.,
                            ..color("--text-strong")
                        }
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        Filters::toggled(&mut this.shop.filters.colors, name);
                        this.shop_filters_changed(cx);
                    })),
            );
        }
        let mut themes = div().flex().flex_wrap().gap(px(8.));
        for (label, name, art) in THEMES {
            let on = filters.themes.iter().any(|entry| entry == name);
            themes = themes.child(
                div()
                    .id(SharedString::from(format!("shop-filter-theme-{name}")))
                    .h(px(40.))
                    .px(px(12.))
                    .rounded(px(crate::ui::theme_radius(8.)))
                    .border(px(1.))
                    .border_color(color(if on {
                        "--text-strong"
                    } else {
                        "--border-subtle"
                    }))
                    .bg(crate::ui::settings::client_theme::solid("--background-base-low"))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        Filters::toggled(&mut this.shop.filters.themes, name);
                        this.shop_filters_changed(cx);
                    }))
                    .child(icon(art, 16., "--text-strong"))
                    .child(text(14., 18., 500., "--text-strong").child(dc_intl::tr(label))),
            );
        }
        let reset = div()
            .id("shop-filters-reset")
            .h(px(32.))
            .px(px(16.))
            .rounded(px(crate::ui::theme_radius(8.)))
            .bg(color("--background-mod-subtle"))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                let search = std::mem::take(&mut this.shop.filters.search);
                this.shop.filters = Filters {
                    search,
                    ..Filters::default()
                };
                this.shop_filters_changed(cx);
            }))
            .child(text(14., 18., 500., "--text-strong").child(dc_intl::tr("Reset")));
        let filter_scroll = self.shop.filter_scroll.clone();
        div()
            .id("shop-filter-panel")
            .parity("shop-filters")
            .occlude()
            .absolute()
            .top(px(84.))
            .right(px(12.))
            .w(px(262.))
            .h(px(562.))
            .rounded(px(crate::ui::theme_radius(8.)))
            .border(px(1.))
            .border_color(color("--border-subtle"))
            .bg(crate::ui::settings::client_theme::solid("--background-base-low"))
            .overflow_hidden()
            .child(
                div()
                    .id("shop-filter-panel-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&filter_scroll)
                    .p(px(16.))
                    .flex()
                    .flex_col()
                    .gap(px(24.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(heading("Item Type"))
                            .child(types),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(heading("Show Only"))
                            .child(only),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .child(heading("Color"))
                            .child(swatches),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .child(heading("Theme"))
                            .child(themes),
                    )
                    .child(reset),
            )
            .child(crate::ui::settings::auto_scrollbar(filter_scroll))
            .into_any_element()
    }

    fn shop_filters_changed(&mut self, cx: &mut Context<Self>) {
        self.shop.collection = None;
        self.shop.browse_page = 1;
        self.shop.browse_max_page = 1;
        self.shop.browse_jump = None;
        self.shop_default_sort();
        self.shop_browse_enter();
        cx.notify();
    }
}

fn hash(text: &str) -> u64 {
    text.bytes().fold(1469598103934665603u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(1099511628211)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_banner_812760_limited_time_badge_and_keys() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-11-22T12:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let in_10_days = (now + chrono::Duration::days(10)).to_rfc3339();
        let lbl = catalog_limited_time_badge_label(Some(&in_10_days), now).unwrap();
        assert!(lbl.contains("10"), "got {lbl}");
        let in_6_hours = (now + chrono::Duration::hours(6)).to_rfc3339();
        assert_eq!(
            catalog_limited_time_badge_label(Some(&in_6_hours), now).as_deref(),
            Some(dc_intl::t("Bc13HF"))
        );
        let in_70_days = (now + chrono::Duration::days(70)).to_rfc3339();
        assert_eq!(
            catalog_limited_time_badge_label(Some(&in_70_days), now),
            None
        );
        assert_eq!(dc_intl::t("o1ol+T"), "View Collection");
    }
}

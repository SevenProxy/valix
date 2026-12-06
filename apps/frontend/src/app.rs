use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use yew::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Dashboard,
    Products,
    Alerts,
    Settings,
}

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Light,
    Dark,
}

impl Theme {
    fn as_attr(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Theme::Light => "Claro",
            Theme::Dark => "Escuro",
        }
    }

    fn toggle(self) -> Self {
        match self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        }
    }

    fn from_attr(value: &str) -> Option<Self> {
        match value {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            _ => None,
        }
    }
}

const THEME_KEY: &str = "valix-theme";

fn load_theme() -> Theme {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(THEME_KEY).ok().flatten())
        .and_then(|v| Theme::from_attr(&v))
        .unwrap_or(Theme::Light)
}

fn save_theme(theme: Theme) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(THEME_KEY, theme.as_attr());
    }
}

#[derive(Clone, PartialEq)]
struct ProductRow {
    name: &'static str,
    category: &'static str,
    barcode: &'static str,
    image_url: String,
    lot: &'static str,
    qty: &'static str,
    expiry: &'static str,
    status: &'static str,
    status_kind: &'static str,
}

struct AlertRow {
    title: &'static str,
    desc: &'static str,
    time: &'static str,
    kind: &'static str,
}

async fn fetch_image_by_name(name: &str) -> Option<String> {
    let query: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    let query = query.split_whitespace().collect::<Vec<_>>().join("+");
    let url = format!(
        "https://world.openfoodfacts.org/cgi/search.pl?search_terms={}&search_simple=1&action=process&json=1&page_size=1&fields=product_name,image_front_small_url,image_url",
        query
    );

    let window = web_sys::window()?;
    let resp_value = JsFuture::from(window.fetch_with_str(&url)).await.ok()?;
    let resp: web_sys::Response = resp_value.dyn_into().ok()?;
    let json = JsFuture::from(resp.json().ok()?).await.ok()?;
    let products = js_sys::Reflect::get(&json, &"products".into()).ok()?;
    let first = js_sys::Array::from(&products).get(0);
    if first.is_undefined() || first.is_null() {
        return None;
    }
    let img = js_sys::Reflect::get(&first, &"image_front_small_url".into())
        .ok()
        .and_then(|v| v.as_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            js_sys::Reflect::get(&first, &"image_url".into())
                .ok()
                .and_then(|v| v.as_string())
                .filter(|s| !s.is_empty())
        });
    img
}

fn products() -> Vec<ProductRow> {
    vec![
        ProductRow {
            name: "Iogurte Natural 170g",
            category: "Laticínios",
            barcode: "7891000289102",
            image_url: String::new(),
            lot: "L-2041",
            qty: "24 un",
            expiry: "06/12/2026",
            status: "Vence hoje",
            status_kind: "danger",
        },
        ProductRow {
            name: "Leite Integral 1L",
            category: "Laticínios",
            barcode: "7898215151708",
            image_url: String::new(),
            lot: "L-1988",
            qty: "36 un",
            expiry: "09/12/2026",
            status: "Próximo",
            status_kind: "warning",
        },
        ProductRow {
            name: "Nescau 400g",
            category: "Mercearia",
            barcode: "7891000053508",
            image_url: String::new(),
            lot: "L-2003",
            qty: "18 un",
            expiry: "14/12/2026",
            status: "Próximo",
            status_kind: "warning",
        },
        ProductRow {
            name: "Suco de Laranja 1L",
            category: "Bebidas",
            barcode: "7894900031515",
            image_url: String::new(),
            lot: "L-2110",
            qty: "40 un",
            expiry: "28/12/2026",
            status: "Em dia",
            status_kind: "ok",
        },
        ProductRow {
            name: "Pão Integral 500g",
            category: "Padaria",
            barcode: "7896002301644",
            image_url: String::new(),
            lot: "L-2155",
            qty: "12 un",
            expiry: "05/12/2026",
            status: "Vencido",
            status_kind: "danger",
        },
    ]
}

fn alerts() -> Vec<AlertRow> {
    vec![
        AlertRow {
            title: "Lote vencendo hoje",
            desc: "Iogurte Natural 170g (L-2041) vence hoje. 24 unidades em risco.",
            time: "Agora",
            kind: "danger",
        },
        AlertRow {
            title: "Validade próxima",
            desc: "Leite Integral 1L (L-1988) vence em 3 dias.",
            time: "Há 10 min",
            kind: "warning",
        },
        AlertRow {
            title: "Lote vencido",
            desc: "Pão Integral 500g (L-2155) venceu há 1 dia. Remover do estoque.",
            time: "Há 1 h",
            kind: "danger",
        },
        AlertRow {
            title: "Notificação enviada",
            desc: "Resumo diário enviado por e-mail para a equipe.",
            time: "Hoje, 08:00",
            kind: "ok",
        },
    ]
}

#[function_component(App)]
pub fn app() -> Html {
    let page = use_state(|| Page::Dashboard);
    let theme = use_state(load_theme);
    let items = use_state(products);

    {
        let items = items.clone();
        use_effect_with((), move |_| {
            let items = items.clone();
            spawn_local(async move {
                let mut current = (*items).clone();
                for (idx, product) in current.clone().iter().enumerate() {
                    if let Some(img) = fetch_image_by_name(product.name).await {
                        if let Some(row) = current.get_mut(idx) {
                            row.image_url = img;
                            items.set(current.clone());
                        }
                    }
                }
            });
            || ()
        });
    }

    let toggle_theme = {
        let theme = theme.clone();
        Callback::from(move |_| {
            let next = theme.toggle();
            save_theme(next);
            theme.set(next);
        })
    };

    let (title, subtitle) = match *page {
        Page::Dashboard => ("Dashboard", "Visão geral da validade dos produtos."),
        Page::Products => ("Produtos", "Cadastro e acompanhamento de lotes por validade."),
        Page::Alerts => ("Alertas", "Notificações e itens que precisam de atenção."),
        Page::Settings => ("Configurações", "Preferências básicas do sistema."),
    };

    let go_products = {
        let page = page.clone();
        Callback::from(move |_| page.set(Page::Products))
    };

    html! {
        <div class="app" data-theme={theme.as_attr()}>
            <aside class="sidebar">
                <div class="brand">
                    <div class="brand-mark">{"V"}</div>
                    <div>
                        <div class="brand-name">{"Valix"}</div>
                        <div class="brand-sub">{"Controle de validade"}</div>
                    </div>
                </div>

                <nav class="nav">
                    <div class="nav-label">{"Menu"}</div>
                    { nav_item(Page::Dashboard, *page, page.clone(), "Dashboard", icon_dashboard()) }
                    { nav_item(Page::Products, *page, page.clone(), "Produtos", icon_products()) }
                    { nav_item(Page::Alerts, *page, page.clone(), "Alertas", icon_alerts()) }
                    { nav_item(Page::Settings, *page, page.clone(), "Configurações", icon_settings()) }
                </nav>

                <div class="sidebar-footer">
                    <button class="theme-toggle" onclick={toggle_theme}>
                        <span class="theme-toggle-label">
                            { icon_theme() }
                            <span>{"Tema"}</span>
                        </span>
                        <span class="pill">{ theme.label() }</span>
                    </button>
                </div>
            </aside>

            <main class="main">
                <header class="topbar">
                    <div>
                        <h1 class="page-title">{ title }</h1>
                        <p class="page-subtitle">{ subtitle }</p>
                    </div>
                    <div class="topbar-actions">
                        { match *page {
                            Page::Products => html!{ <button class="btn btn-primary">{ icon_plus() }<span>{"Novo produto"}</span></button> },
                            _ => html!{
                                <>
                                    <button class="btn btn-secondary">{ icon_calendar() }<span>{"Hoje"}</span></button>
                                    <button class="btn btn-primary" onclick={go_products.clone()}>{ icon_plus() }<span>{"Novo produto"}</span></button>
                                </>
                            }
                        }}
                    </div>
                </header>

                { match *page {
                    Page::Dashboard => view_dashboard(page.clone(), (*items).clone()),
                    Page::Products => view_products((*items).clone()),
                    Page::Alerts => view_alerts(),
                    Page::Settings => view_settings(*theme),
                }}
            </main>
        </div>
    }
}

fn nav_item(target: Page, current: Page, page: UseStateHandle<Page>, label: &'static str, icon: Html) -> Html {
    let active = if target == current { "nav-item active" } else { "nav-item" };
    let onclick = Callback::from(move |_| page.set(target));
    html! {
        <button class={active} {onclick}>
            <span class="nav-icon">{ icon }</span>
            <span>{ label }</span>
        </button>
    }
}

fn view_dashboard(page: UseStateHandle<Page>, items: Vec<ProductRow>) -> Html {
    let recent: Vec<_> = items.into_iter().take(4).collect();
    let alert_items = alerts();
    let alert_preview: Vec<_> = alert_items.into_iter().take(3).collect();

    html! {
        <>
            <section class="stats-grid">
                { stat_card("Produtos cadastrados", "128", "No catálogo ativo", "neutral", icon_products()) }
                { stat_card("Lotes ativos", "342", "Monitorados agora", "primary", icon_box()) }
                { stat_card("Próximos do vencimento", "12", "Precisam de atenção", "warning", icon_clock()) }
                { stat_card("Vencidos", "3", "Remover do estoque", "danger", icon_alerts()) }
            </section>

            <section class="content-grid">
                <div class="panel">
                    <div class="panel-header">
                        <div>
                            <h2 class="panel-title">{"Próximos vencimentos"}</h2>
                            <p class="panel-subtitle">{"Lotes que exigem ação prioritária."}</p>
                        </div>
                        <button class="btn btn-secondary" onclick={Callback::from(move |_| page.set(Page::Products))}>{"Ver todos"}</button>
                    </div>
                    <div class="table-wrap">
                        <table>
                            <thead>
                                <tr>
                                    <th>{"Produto"}</th>
                                    <th>{"Lote"}</th>
                                    <th>{"Qtd."}</th>
                                    <th>{"Validade"}</th>
                                    <th>{"Status"}</th>
                                </tr>
                            </thead>
                            <tbody>
                                { for recent.iter().map(|p| html!{
                                    <tr>
                                        <td>
                                            <div class="product-main">
                                                <img class="product-thumb" src={p.image_url.clone()} alt={p.name} loading="lazy" />
                                                <div class="product-cell">
                                                    <span class="product-name">{ p.name }</span>
                                                    <span class="product-meta">{ format!("{} • {}", p.category, p.barcode) }</span>
                                                </div>
                                            </div>
                                        </td>
                                        <td>{ p.lot }</td>
                                        <td>{ p.qty }</td>
                                        <td>{ p.expiry }</td>
                                        <td>{ status_badge(p.status, p.status_kind) }</td>
                                    </tr>
                                }) }
                            </tbody>
                        </table>
                    </div>
                </div>

                <div class="panel">
                    <div class="panel-header">
                        <div>
                            <h2 class="panel-title">{"Alertas recentes"}</h2>
                            <p class="panel-subtitle">{"Últimas notificações do sistema."}</p>
                        </div>
                    </div>
                    <div class="alert-list">
                        { for alert_preview.iter().map(|a| html!{
                            <div class="alert-item">
                                <div class={classes!("alert-icon", a.kind)}>
                                    { match a.kind { "danger" => icon_alerts(), "warning" => icon_clock(), _ => icon_check() } }
                                </div>
                                <div class="alert-content">
                                    <p class="alert-title">{ a.title }</p>
                                    <p class="alert-desc">{ a.desc }</p>
                                </div>
                                <div class="alert-time">{ a.time }</div>
                            </div>
                        }) }
                    </div>
                </div>
            </section>
        </>
    }
}

fn view_products(items: Vec<ProductRow>) -> Html {
    html! {
        <section class="panel">
            <div class="panel-header">
                <div>
                    <h2 class="panel-title">{"Lista de produtos"}</h2>
                    <p class="panel-subtitle">{"Acompanhe lotes, quantidades e validade."}</p>
                </div>
            </div>
            <div class="toolbar">
                <div class="search">
                    { icon_search() }
                    <input type="text" placeholder="Buscar produto, lote ou categoria..." />
                </div>
                <div class="filters">
                    <button class="filter-chip active">{"Todos"}</button>
                    <button class="filter-chip">{"Próximos"}</button>
                    <button class="filter-chip">{"Vencidos"}</button>
                </div>
            </div>
            <div class="table-wrap">
                <table>
                    <thead>
                        <tr>
                            <th>{"Produto"}</th>
                            <th>{"Lote"}</th>
                            <th>{"Quantidade"}</th>
                            <th>{"Validade"}</th>
                            <th>{"Status"}</th>
                        </tr>
                    </thead>
                    <tbody>
                        { for items.iter().map(|p| html!{
                            <tr>
                                <td>
                                    <div class="product-main">
                                        <img class="product-thumb" src={p.image_url.clone()} alt={p.name} loading="lazy" />
                                        <div class="product-cell">
                                            <span class="product-name">{ p.name }</span>
                                            <span class="product-meta">{ format!("{} • {}", p.category, p.barcode) }</span>
                                        </div>
                                    </div>
                                </td>
                                <td>{ p.lot }</td>
                                <td>{ p.qty }</td>
                                <td>{ p.expiry }</td>
                                <td>{ status_badge(p.status, p.status_kind) }</td>
                            </tr>
                        }) }
                    </tbody>
                </table>
            </div>
        </section>
    }
}

fn view_alerts() -> Html {
    let items = alerts();
    html! {
        <section class="panel">
            <div class="panel-header">
                <div>
                    <h2 class="panel-title">{"Central de alertas"}</h2>
                    <p class="panel-subtitle">{"Histórico recente de eventos e notificações."}</p>
                </div>
                <span class="pill">{"4 novos"}</span>
            </div>
            <div class="alert-list">
                { for items.iter().map(|a| html!{
                    <div class="alert-item">
                        <div class={classes!("alert-icon", a.kind)}>
                            { match a.kind { "danger" => icon_alerts(), "warning" => icon_clock(), _ => icon_check() } }
                        </div>
                        <div class="alert-content">
                            <p class="alert-title">{ a.title }</p>
                            <p class="alert-desc">{ a.desc }</p>
                        </div>
                        <div class="alert-time">{ a.time }</div>
                    </div>
                }) }
            </div>
        </section>
    }
}

fn view_settings(theme: Theme) -> Html {
    html! {
        <section class="settings-grid">
            <div class="panel">
                <div class="panel-header">
                    <div>
                        <h2 class="panel-title">{"Notificações"}</h2>
                        <p class="panel-subtitle">{"Canais usados para avisos de vencimento."}</p>
                    </div>
                </div>
                <div>
                    { setting_row("Notificações no app", "Receber alertas push no dispositivo.", true) }
                    { setting_row("E-mail", "Enviar resumo e alertas por e-mail.", true) }
                    { setting_row("WhatsApp", "Enviar alertas críticos pelo WhatsApp.", false) }
                </div>
            </div>

            <div class="panel">
                <div class="panel-header">
                    <div>
                        <h2 class="panel-title">{"Aparência"}</h2>
                        <p class="panel-subtitle">{"Personalização básica da interface."}</p>
                    </div>
                </div>
                <div>
                    <div class="setting-row">
                        <div>
                            <p class="setting-name">{"Tema atual"}</p>
                            <p class="setting-desc">{"Alternância disponível no menu lateral."}</p>
                        </div>
                        <span class="pill">{ theme.label() }</span>
                    </div>
                    { setting_row("Alertas críticos", "Destacar produtos vencidos no topo.", true) }
                    { setting_row("Resumo diário", "Mostrar resumo ao abrir o app.", true) }
                </div>
            </div>
        </section>
    }
}

fn setting_row(name: &'static str, desc: &'static str, on: bool) -> Html {
    let class = if on { "toggle on" } else { "toggle" };
    html! {
        <div class="setting-row">
            <div>
                <p class="setting-name">{ name }</p>
                <p class="setting-desc">{ desc }</p>
            </div>
            <button class={class} aria-label={name}>
                <div class="toggle-knob"></div>
            </button>
        </div>
    }
}

fn stat_card(label: &'static str, value: &'static str, meta: &'static str, tone: &'static str, icon: Html) -> Html {
    let icon_class = classes!("stat-icon", tone);
    html! {
        <article class="stat-card">
            <div class="stat-header">
                <span class="stat-label">{ label }</span>
                <div class={icon_class}>{ icon }</div>
            </div>
            <div class="stat-value">{ value }</div>
            <div class="stat-meta">{ meta }</div>
        </article>
    }
}

fn status_badge(label: &'static str, kind: &'static str) -> Html {
    let class = match kind {
        "ok" => "badge badge-ok",
        "warning" => "badge badge-warning",
        "danger" => "badge badge-danger",
        _ => "badge badge-neutral",
    };
    html! {
        <span class={class}>
            <span class="badge-dot"></span>
            { label }
        </span>
    }
}

/* Simple inline icons (Lucide-style, 20x20) */
fn icon_dashboard() -> Html { svg_icon(html!{ <>
    <rect x="3" y="3" width="7" height="7" rx="1.5"/>
    <rect x="14" y="3" width="7" height="7" rx="1.5"/>
    <rect x="14" y="14" width="7" height="7" rx="1.5"/>
    <rect x="3" y="14" width="7" height="7" rx="1.5"/>
</> }) }
fn icon_products() -> Html { svg_icon(html!{ <>
    <path d="M20 7.5 12 3 4 7.5 12 12l8-4.5Z"/>
    <path d="M4 7.5V16l8 4.5 8-4.5V7.5"/>
    <path d="M12 12v8.5"/>
</> }) }
fn icon_alerts() -> Html { svg_icon(html!{ <>
    <path d="M12 3 2.5 19.5h19L12 3Z"/>
    <path d="M12 9v4"/>
    <path d="M12 16h.01"/>
</> }) }
fn icon_settings() -> Html { svg_icon(html!{ <>
    <circle cx="12" cy="12" r="3"/>
    <path d="M19 12a7 7 0 0 0-.1-1l2.1-1.6-1.8-3.1-2.5 1a7 7 0 0 0-1.7-1l-.4-2.6h-3.6l-.4 2.6c-.6.2-1.2.6-1.7 1l-2.5-1-1.8 3.1L5.1 11a7 7 0 0 0 0 2l-2.1 1.6 1.8 3.1 2.5-1c.5.4 1.1.8 1.7 1l.4 2.6h3.6l.4-2.6c.6-.2 1.2-.6 1.7-1l2.5 1 1.8-3.1L18.9 13c.1-.3.1-.7.1-1Z"/>
</> }) }
fn icon_theme() -> Html { svg_icon(html!{ <>
    <path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z"/>
</> }) }
fn icon_plus() -> Html { svg_icon(html!{ <>
    <path d="M12 5v14"/>
    <path d="M5 12h14"/>
</> }) }
fn icon_calendar() -> Html { svg_icon(html!{ <>
    <rect x="3" y="4" width="18" height="18" rx="2"/>
    <path d="M16 2v4"/>
    <path d="M8 2v4"/>
    <path d="M3 10h18"/>
</> }) }
fn icon_box() -> Html { svg_icon(html!{ <>
    <path d="M21 8.5 12 3 3 8.5 12 14l9-5.5Z"/>
    <path d="m3 8.5 9 5.5 9-5.5"/>
    <path d="M3 8.5V16l9 5 9-5V8.5"/>
    <path d="M12 14v7"/>
</> }) }
fn icon_clock() -> Html { svg_icon(html!{ <>
    <circle cx="12" cy="12" r="9"/>
    <path d="M12 7v5l3 3"/>
</> }) }
fn icon_check() -> Html { svg_icon(html!{ <>
    <circle cx="12" cy="12" r="9"/>
    <path d="m8.5 12 2.5 2.5 4.5-5"/>
</> }) }
fn icon_search() -> Html { svg_icon(html!{ <>
    <circle cx="11" cy="11" r="7"/>
    <path d="m20 20-3.5-3.5"/>
</> }) }

fn svg_icon(inner: Html) -> Html {
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24"
            fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            { inner }
        </svg>
    }
}

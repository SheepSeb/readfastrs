#[cfg(feature = "ssr")]
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    use actix_files::Files;
    use actix_web::*;
    use leptos::config::get_configuration;
    use leptos_actix::{generate_route_list, LeptosRoutes};
    use readfs_rs::app::App;

    let conf = get_configuration(None)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    let addr = conf.leptos_options.site_addr.clone();

    HttpServer::new(move || {
        let routes = generate_route_list(App);
        let leptos_options = conf.leptos_options.clone();
        let site_root = leptos_options.site_root.clone();

        println!("listening on http://{}", &addr);

        App::new()
            // Serve JS/WASM/CSS from `pkg`
            .service(Files::new("/pkg", format!("{}/pkg", site_root)))
            // Serve other assets from the `assets` directory
            .service(Files::new("/assets", &*site_root))
            // Serve the favicon from /favicon.ico
            .service(favicon)
            .leptos_routes(routes, {
                let leptos_options = leptos_options.clone();
                move || {
                    use leptos::prelude::*;
                    use leptos_meta::MetaTags;
                    use leptos_actix::*;
                    use readfs_rs::app::App;

                    view! {
                        <!DOCTYPE html>
                        <html lang="en">
                            <head>
                                <meta charset="utf-8"/>
                                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                                <link rel="icon" type="image/svg+xml" href="/assets/favicon.svg"/>
                                <link rel="icon" type="image/x-icon" href="/favicon.ico"/>
                                <AutoReload options=leptos_options.clone() />
                                <HydrationScripts options=leptos_options.clone()/>
                                <MetaTags/>
                            </head>
                            <body>
                                <App/>
                            </body>
                        </html>
                    }
                }
            })
            .app_data(web::Data::new(leptos_options))
    })
    .bind(&addr)?
    .run()
    .await
}

/// Favicon handler
#[cfg(feature = "ssr")]
#[actix_web::get("favicon.ico")]
async fn favicon(
    leptos_options: actix_web::web::Data<leptos::config::LeptosOptions>,
) -> actix_web::Result<actix_files::NamedFile> {
    let site_root = &leptos_options.site_root;
    actix_files::NamedFile::open(format!("{}/favicon.ico", site_root))
        .map_err(|e| actix_web::error::ErrorInternalServerError(e))
}

#[cfg(not(any(feature = "ssr", feature = "csr")))]
pub fn main() {
    // No client-side main function
    // Unless we want this to work with e.g., Trunk for pure client-side testing
    // See lib.rs for hydration function instead
    // See optional feature `csr` instead
}

#[cfg(all(not(feature = "ssr"), feature = "csr"))]
pub fn main() {
    // A client-side main function is required for using `trunk serve`
    // Prefer using `cargo leptos serve` instead
    // To run: `trunk serve --open --features csr`
    use readfs_rs::app::App;

    console_error_panic_hook::set_once();
    leptos::mount_to_body(App);
}

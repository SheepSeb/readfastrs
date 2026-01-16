use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment, WildcardSegment,
};

pub mod components;
pub mod constants;
pub mod models;
pub mod text_processing;

// Server functions need to be in the module root for the macro to work properly
#[cfg(feature = "ssr")]
use leptos::prelude::{ServerFnError, server};

/// Server function to fetch PDF from arXiv and extract text
#[server(LoadArxivPaper, "/api/load-arxiv-paper")]
pub async fn load_arxiv_paper(url: String) -> Result<(String, String), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use reqwest;
        use pdf_extract;

        let pdf_url = normalize_arxiv_url(&url)?;

        // Fetch the PDF
        let response = reqwest::get(&pdf_url)
            .await
            .map_err(|e| {
                ServerFnError::new(format!("Failed to fetch PDF from {}: {}", pdf_url, e))
            })?;

        if !response.status().is_success() {
            return Err(ServerFnError::new(format!(
                "Failed to fetch PDF: HTTP {}",
                response.status()
            )));
        }

        let pdf_bytes = response
            .bytes()
            .await
            .map_err(|e| ServerFnError::new(format!("Failed to read PDF data: {}", e)))?;

        // Extract text from PDF
        let text = pdf_extract::extract_text_from_mem(&pdf_bytes)
            .map_err(|e| ServerFnError::new(format!("Failed to extract text from PDF: {}", e)))?;

        // Remove references section using regex
        let cleaned_text = crate::app::text_processing::remove_references(&text);

        Ok((pdf_url, cleaned_text))
    }

    #[cfg(not(feature = "ssr"))]
    {
        Err(ServerFnError::new("This function only works on the server"))
    }
}

/// Normalizes arXiv URL to PDF URL format
#[cfg(feature = "ssr")]
fn normalize_arxiv_url(url: &str) -> Result<String, ServerFnError> {
    if url.contains("arxiv.org/abs/") {
        Ok(url.replace("/abs/", "/pdf/") + ".pdf")
    } else if url.contains("arxiv.org/pdf/") {
        if url.ends_with(".pdf") {
            Ok(url.to_string())
        } else {
            Ok(url.to_string() + ".pdf")
        }
    } else if url.contains("arxiv.org") && !url.contains("/pdf/") {
        // Assume it's an abstract URL without /abs/
        if url.ends_with(".pdf") {
            Ok(url.to_string())
        } else {
            Ok(format!("{}.pdf", url))
        }
    } else {
        Ok(url.to_string())
    }
}

pub use components::{HomePage, NotFound};

/// Main application component
#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/readfs-rs.css"/>

        // sets the document title
        <Title text="readfastrs"/>

        // content for this welcome page
        <Router>
            <main>
                <Routes fallback=move || "Not found.">
                    <Route path=StaticSegment("") view=HomePage/>
                    <Route path=WildcardSegment("any") view=NotFound/>
                </Routes>
            </main>
        </Router>
    }
}

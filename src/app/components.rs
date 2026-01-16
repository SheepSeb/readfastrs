use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use std::sync::Arc;
use crate::app::{
    constants::{DEFAULT_WPM, PREVIEW_CHUNK_SIZE},
    load_arxiv_paper,
    models::Section,
    text_processing::{detect_sections, parse_words},
};

/// Renders the home page of the application
#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <SpeedReader/>
    }
}

/// Speed reading component that displays words one at a time with letter highlighting
#[component]
pub fn SpeedReader() -> impl IntoView {
    let (arxiv_url, set_arxiv_url) = signal(String::new());
    let (pdf_url, set_pdf_url) = signal::<Option<String>>(None);
    let text_resource = Resource::new(
        move || arxiv_url.get(),
        |url| async move {
            if url.is_empty() {
                return Ok((String::new(), String::new()));
            }
            load_arxiv_paper(url).await
        },
    );

    // Update PDF URL when resource loads - this is in an Effect, so it's safe
    Effect::new(move |_| {
        if let Some(Ok((pdf, _))) = text_resource.get() {
            if !pdf.is_empty() {
                set_pdf_url.set(Some(pdf));
            }
        }
    });

    let (current_word_index, set_current_word_index) = signal(0);
    let (is_playing, set_is_playing) = signal(false);
    let (wpm, set_wpm) = signal(DEFAULT_WPM);
    let interval_id = StoredValue::new(None::<i32>);
    let (show_preview, set_show_preview) = signal(false);
    let (preview_text, set_preview_text) = signal::<Option<String>>(None);
    // Store word count for handlers in SpeedReaderControls
    let (word_count, set_word_count) = signal(0);
    // Store sections for navigation handlers
    let sections_signal = RwSignal::new(Vec::<crate::app::models::Section>::new());

    view! {
        <div class="speed-reader-container">
            <SpeedReaderControls
                arxiv_url=arxiv_url
                set_arxiv_url=set_arxiv_url
                wpm=wpm
                set_wpm=set_wpm
                is_playing=is_playing
                set_is_playing=set_is_playing
                show_preview=show_preview
                set_show_preview=set_show_preview
                current_word_index=current_word_index
                set_current_word_index=set_current_word_index
                word_count=word_count
                interval_id=interval_id
                sections=sections_signal
            />
            <TextPreviewOverlay
                show_preview=show_preview
                preview_text=preview_text
            />
            <Suspense fallback=move || view! { 
                <div class="speed-reader-content-loading">
                    <div class="section-info">
                        <div class="section-display">
                            <span class="section-label">"Loading..."</span>
                        </div>
                    </div>
                    <div class="speed-reader-main">
                        <div class="pdf-viewer">
                            <div class="pdf-placeholder"><span>Loading PDF...</span></div>
                        </div>
                        <div class="speed-reader-display">
                            <div class="word-display">
                                <span class="word-placeholder">"Loading..."</span>
                            </div>
                        </div>
                    </div>
                    <div class="error-display"></div>
                </div>
            }>
                <SpeedReaderContent
                    text_resource=move || text_resource.get()
                    pdf_url=pdf_url
                    current_word_index=current_word_index
                    set_current_word_index=set_current_word_index
                    is_playing=is_playing
                    set_is_playing=set_is_playing
                    wpm=wpm
                    interval_id=interval_id
                    preview_text=preview_text
                    set_preview_text=set_preview_text
                    set_word_count=set_word_count
                    sections_signal=sections_signal
                />
            </Suspense>
        </div>
    }
}

/// Content component that reads the resource inside Suspense
#[component]
fn SpeedReaderContent(
    text_resource: impl Fn() -> Option<Result<(String, String), leptos::prelude::ServerFnError>> + Send + Sync + 'static,
    pdf_url: ReadSignal<Option<String>>,
    current_word_index: ReadSignal<usize>,
    set_current_word_index: WriteSignal<usize>,
    is_playing: ReadSignal<bool>,
    set_is_playing: WriteSignal<bool>,
    wpm: ReadSignal<u32>,
    interval_id: StoredValue<Option<i32>>,
    preview_text: ReadSignal<Option<String>>,
    set_preview_text: WriteSignal<Option<String>>,
    set_word_count: WriteSignal<usize>,
    sections_signal: RwSignal<Vec<crate::app::models::Section>>,
) -> impl IntoView {
    // Mark unused parameters (handlers moved to SpeedReaderControls)
    let _ = (set_current_word_index, is_playing, set_is_playing, interval_id, preview_text);
    // Wrap in Arc to share between multiple Memos
    let text_resource = Arc::new(text_resource);
    let text_resource_clone1 = text_resource.clone();
    let text_resource_clone2 = text_resource.clone();
    let text_resource_clone3 = text_resource.clone();
    
    // Now we can safely read the resource inside Suspense
    let full_text = Memo::new(move |_| {
        text_resource_clone1()
            .and_then(|result| result.ok())
            .map(|(_, text)| text)
            .unwrap_or_default()
    });

    // Parse words from text
    let words = Memo::new(move |_| {
        text_resource_clone2()
            .and_then(|result| result.ok())
            .map(|(_, text)| parse_words(&text))
            .unwrap_or_default()
    });

    // Update preview text when resource loads
    Effect::new(move |_| {
        let text = full_text.get();
        if !text.is_empty() {
            set_preview_text.set(Some(text));
        }
    });

    // Detect sections in the text
    let sections = Memo::new(move |_| {
        let words_vec = words.get();
        detect_sections(&words_vec)
    });
    
    // Update word count and sections in parent component
    Effect::new(move |_| {
        let words_vec = words.get();
        set_word_count.set(words_vec.len());
    });
    
    Effect::new(move |_| {
        let sections_vec = sections.get();
        sections_signal.set(sections_vec);
    });

    // Find current section based on word index
    let current_section = Memo::new(move |_| {
        let sections_vec = sections.get();
        let current_idx = current_word_index.get();

        sections_vec
            .iter()
            .enumerate()
            .rev()
            .find(|(_, section)| section.word_index <= current_idx)
            .map(|(idx, section)| (idx, section.clone()))
            .unwrap_or_else(|| {
                if let Some(first) = sections_vec.first() {
                    (0, first.clone())
                } else {
                    (0, Section::new("Document".to_string(), 0))
                }
            })
    });

    // Find next section
    let next_section = Memo::new(move |_| {
        let sections_vec = sections.get();
        let (current_section_idx, _) = current_section.get();

        if current_section_idx + 1 < sections_vec.len() {
            Some(sections_vec[current_section_idx + 1].clone())
        } else {
            None
        }
    });

    let current_word = Memo::new(move |_| {
        let words_vec = words.get();
        let idx = current_word_index.get();
        if idx < words_vec.len() {
            words_vec[idx].clone()
        } else {
            String::new()
        }
    });

    // Calculate center letter index for highlighting
    let center_letter_index = Memo::new(move |_| {
        let word = current_word.get();
        if word.is_empty() {
            return None;
        }
        let len = word.chars().count();
        if len == 0 {
            return None;
        }
        // Find the center character (or slightly left of center for even-length words)
        Some(len / 2)
    });

    view! {
        <>
            <SectionInfo
                current_section=current_section
                sections=sections
                next_section=next_section
            />
            <SpeedReaderMain
                pdf_url=pdf_url
                current_word=current_word
                center_letter_index=center_letter_index
                wpm=wpm
            />
            <div class="error-display">
                {move || {
                    text_resource_clone3()
                        .and_then(|result| result.err())
                        .map(|err| view! { <p class="error">{err.to_string()}</p> })
                }}
            </div>
        </>
    }
}

/// Stops reading if currently playing
fn stop_reading_if_playing(
    is_playing: ReadSignal<bool>,
    interval_id: StoredValue<Option<i32>>,
    set_is_playing: WriteSignal<bool>,
) {
    if is_playing.get() {
        if let Some(id) = interval_id.get_value() {
            let window = web_sys::window().unwrap();
            window.clear_interval_with_handle(id);
        }
        interval_id.set_value(None);
        set_is_playing.set(false);
    }
}

/// Speed reader controls component
#[component]
fn SpeedReaderControls(
    arxiv_url: ReadSignal<String>,
    set_arxiv_url: WriteSignal<String>,
    wpm: ReadSignal<u32>,
    set_wpm: WriteSignal<u32>,
    is_playing: ReadSignal<bool>,
    set_is_playing: WriteSignal<bool>,
    show_preview: ReadSignal<bool>,
    set_show_preview: WriteSignal<bool>,
    current_word_index: ReadSignal<usize>,
    set_current_word_index: WriteSignal<usize>,
    word_count: ReadSignal<usize>,
    interval_id: StoredValue<Option<i32>>,
    sections: RwSignal<Vec<crate::app::models::Section>>,
) -> impl IntoView {
    // Toggle reading handler
    let toggle_reading = move |_: leptos::ev::MouseEvent| {
        if is_playing.get() {
            // Stop
            if let Some(id) = interval_id.get_value() {
                let window = web_sys::window().unwrap();
                window.clear_interval_with_handle(id);
            }
            interval_id.set_value(None);
            set_is_playing.set(false);
        } else {
            // Start
            let word_count_val = word_count.get();
            if current_word_index.get() >= word_count_val {
                set_current_word_index.set(0);
            }

            let set_idx = set_current_word_index.clone();
            let set_playing = set_is_playing.clone();
            let id_storage = interval_id.clone();
            let current_word_index_clone = current_word_index.clone();
            let word_count_clone = word_count.clone();

            let delay_ms = (60_000.0 / wpm.get() as f64) as i32;

            let closure = Closure::wrap(Box::new(move || {
                let current = current_word_index_clone.get();
                if current + 1 < word_count_clone.get() {
                    set_idx.set(current + 1);
                } else {
                    // Finished
                    set_playing.set(false);
                    id_storage.set_value(None);
                }
            }) as Box<dyn FnMut()>);

            let window = web_sys::window().unwrap();
            let id = window
                .set_interval_with_callback_and_timeout_and_arguments_0(
                    closure.as_ref().unchecked_ref(),
                    delay_ms,
                )
                .unwrap();

            closure.forget(); // Keep the closure alive
            interval_id.set_value(Some(id));
            set_is_playing.set(true);
        }
    };
    
    // Reset handler
    let reset = move |_: leptos::ev::MouseEvent| {
        set_current_word_index.set(0);
        if let Some(id) = interval_id.get_value() {
            let window = web_sys::window().unwrap();
            window.clear_interval_with_handle(id);
        }
        interval_id.set_value(None);
        set_is_playing.set(false);
    };
    
    // Skip to next section
    let skip_to_next_section = move |_: leptos::ev::MouseEvent| {
        let sections_vec = sections.get();
        let current_idx = current_word_index.get();
        
        // Find current section
        let current_section_idx = sections_vec
            .iter()
            .enumerate()
            .rev()
            .find(|(_, section)| section.word_index <= current_idx)
            .map(|(idx, _)| idx)
            .unwrap_or(0);
        
        if current_section_idx + 1 < sections_vec.len() {
            let next_section = &sections_vec[current_section_idx + 1];
            set_current_word_index.set(next_section.word_index);
            stop_reading_if_playing(is_playing, interval_id, set_is_playing);
        }
    };
    
    // Skip to previous section
    let skip_to_prev_section = move |_: leptos::ev::MouseEvent| {
        let sections_vec = sections.get();
        let current_idx = current_word_index.get();
        
        // Find current section
        let current_section_idx = sections_vec
            .iter()
            .enumerate()
            .rev()
            .find(|(_, section)| section.word_index <= current_idx)
            .map(|(idx, _)| idx)
            .unwrap_or(0);
        
        if current_section_idx > 0 {
            let prev_section = &sections_vec[current_section_idx - 1];
            set_current_word_index.set(prev_section.word_index);
            stop_reading_if_playing(is_playing, interval_id, set_is_playing);
        }
    };
    view! {
        <div class="speed-reader-controls">
            <input
                type="text"
                placeholder="arXiv paper URL (e.g., https://arxiv.org/abs/1234.5678)"
                prop:value=move || arxiv_url.get()
                on:input=move |ev| {
                    let value = event_target_value(&ev);
                    set_arxiv_url.set(value);
                }
            />
            <button on:click=move |_| {
                // Trigger reload by updating the URL signal
                let current_url = arxiv_url.get();
                if !current_url.is_empty() {
                    set_arxiv_url.set(String::new());
                    set_arxiv_url.set(current_url);
                }
            }>"Load Paper"</button>
            <div class="wpm-control">
                <label>"WPM: "</label>
                <input
                    type="number"
                    prop:value=move || wpm.get()
                    on:input=move |ev| {
                        let value = event_target_value(&ev).parse::<u32>().unwrap_or(DEFAULT_WPM);
                        set_wpm.set(value);
                    }
                />
            </div>
            <button on:click=toggle_reading>
                {move || if is_playing.get() { "Pause" } else { "Play" }}
            </button>
            <button on:click=reset>"Reset"</button>
            <button on:click=move |_| set_show_preview.set(!show_preview.get())>
                {move || if show_preview.get() { "Hide Preview" } else { "Choose Start Point" }}
            </button>
            <div class="section-controls">
                <button on:click=skip_to_prev_section>"← Prev Section"</button>
                <button on:click=skip_to_next_section>"Next Section →"</button>
            </div>
        </div>
    }
}

/// Text preview overlay component
#[component]
fn TextPreviewOverlay(
    show_preview: ReadSignal<bool>,
    preview_text: ReadSignal<Option<String>>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                if show_preview.get() {
                    "text-preview-overlay"
                } else {
                    "text-preview-overlay hidden"
                }
            }
        >
            {move || {
                if let Some(text) = preview_text.get() {
                    let words_vec: Vec<_> = text.split_whitespace().collect();
                    let chunks_html: String = words_vec
                        .chunks(PREVIEW_CHUNK_SIZE)
                        .enumerate()
                        .map(|(chunk_idx, chunk)| {
                            let start_word_idx = chunk_idx * PREVIEW_CHUNK_SIZE;
                            let chunk_text = chunk.join(" ").replace('"', "&quot;");
                            format!(
                                r#"<div class="text-preview-chunk" data-word-index="{}"><span class="chunk-number">Word {}: </span><span class="chunk-text">{}</span></div>"#,
                                start_word_idx, start_word_idx, chunk_text
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("");

                    let html = format!(
                        r#"<div class="text-preview-container"><div class="text-preview-header"><h3>Choose Starting Point</h3><button class="preview-close-btn" onclick="this.closest('.text-preview-overlay').classList.add('hidden')">Close</button></div><div class="text-preview-content">{}</div></div>"#,
                        chunks_html
                    );

                    view! {
                        <div inner_html=html></div>
                    }
                } else {
                    let html = r#"<div class="text-preview-container"><div class="text-preview-header"><h3>Choose Starting Point</h3><button class="preview-close-btn">Close</button></div><div class="text-preview-content"><p>No text loaded yet. Please load a paper first.</p></div></div>"#.to_string();
                    view! {
                        <div inner_html=html></div>
                    }
                }
            }}
        </div>
    }
}

/// Section info display component
#[component]
fn SectionInfo(
    current_section: Memo<(usize, Section)>,
    sections: Memo<Vec<Section>>,
    next_section: Memo<Option<Section>>,
) -> impl IntoView {
    view! {
        <div class="section-info">
            {move || {
                let (section_idx, section) = current_section.get();
                let sections_vec = sections.get();
                let next = next_section.get();
                view! {
                    <div class="section-display">
                        <span class="section-label">"Current: "</span>
                        <span class="section-title">{section.title.clone()}</span>
                        <span class="section-progress">
                            {format!(" ({}/{})", section_idx + 1, sections_vec.len())}
                        </span>
                    </div>
                    {if let Some(next_section) = next {
                        let jump_text = format!(" (at word {})", next_section.word_index);
                        view! {
                            <div class="next-section-display">
                                <span class="section-label">"Next: "</span>
                                <span class="section-title">{next_section.title}</span>
                                <span class="section-jump">{jump_text}</span>
                            </div>
                        }
                    } else {
                        let jump_text = String::new();
                        let end_title = "End of document".to_string();
                        view! {
                            <div class="next-section-display">
                                <span class="section-label">"Next: "</span>
                                <span class="section-title">{end_title}</span>
                                <span class="section-jump">{jump_text}</span>
                            </div>
                        }
                    }}
                }
            }}
        </div>
    }
}

/// Speed reader main display component
#[component]
fn SpeedReaderMain(
    pdf_url: ReadSignal<Option<String>>,
    current_word: Memo<String>,
    center_letter_index: Memo<Option<usize>>,
    wpm: ReadSignal<u32>,
) -> impl IntoView {
    view! {
        <div class="speed-reader-main">
            <PdfViewer pdf_url=pdf_url/>
            <SpeedReaderDisplay
                current_word=current_word
                center_letter_index=center_letter_index
                wpm=wpm
            />
        </div>
    }
}

/// PDF viewer component
#[component]
fn PdfViewer(pdf_url: ReadSignal<Option<String>>) -> impl IntoView {
    view! {
        <div class="pdf-viewer">
            {move || {
                if let Some(url) = pdf_url.get() {
                    let html = format!(
                        r#"<iframe src="{}" class="pdf-iframe" title="PDF Viewer"></iframe>"#,
                        url
                    );
                    view! {
                        <div class="pdf-container" inner_html=html></div>
                    }
                } else {
                    let html = r#"<div class="pdf-placeholder"><span>PDF will appear here after loading a paper</span></div>"#.to_string();
                    view! {
                        <div class="pdf-container" inner_html=html></div>
                    }
                }
            }}
        </div>
    }
}

/// Speed reader display component
#[component]
fn SpeedReaderDisplay(
    current_word: Memo<String>,
    center_letter_index: Memo<Option<usize>>,
    wpm: ReadSignal<u32>,
) -> impl IntoView {
    view! {
        <div class="speed-reader-display">
            <div class="guide-lines">
                <div class="guide-line-top"></div>
                <div class="guide-line-bottom"></div>
                <div class="guide-vertical-top"></div>
                <div class="guide-vertical-bottom"></div>
            </div>
            <div class="word-display">
                {move || {
                    let word = current_word.get();
                    let center_idx = center_letter_index.get();
                    let html = if word.is_empty() {
                        r#"<span class="word-placeholder">No text loaded</span>"#.to_string()
                    } else {
                        word.chars()
                            .enumerate()
                            .map(|(idx, ch)| {
                                let is_center = center_idx.map(|ci| idx == ci).unwrap_or(false);
                                if is_center {
                                    format!(r#"<span class="letter-center">{}</span>"#, ch)
                                } else {
                                    format!(r#"<span class="letter">{}</span>"#, ch)
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("")
                    };
                    view! {
                        <span inner_html=html></span>
                    }
                }}
            </div>
            <div class="wpm-display">
                {move || format!("{} wpm", wpm.get())}
            </div>
        </div>
    }
}

/// 404 - Not Found component
#[component]
pub fn NotFound() -> impl IntoView {
    // set an HTTP status code 404
    // this is feature gated because it can only be done during
    // initial server-side rendering
    // if you navigate to the 404 page subsequently, the status
    // code will not be set because there is not a new HTTP request
    // to the server
    #[cfg(feature = "ssr")]
    {
        // this can be done inline because it's synchronous
        // if it were async, we'd use a server function
        let resp = expect_context::<leptos_actix::ResponseOptions>();
        resp.set_status(actix_web::http::StatusCode::NOT_FOUND);
    }

    view! {
        <h1>"Not Found"</h1>
    }
}

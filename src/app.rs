use crate::HtmlParser;
use crate::Type;
use crate::TypeTable;
use crate::types::Effectiveness;
use egui::RichText;
use scraper::Html;

#[derive(Default)]
pub struct PokepediaApp {
    pub search_query: String,
    pub results: Vec<String>,
    pub error: Option<String>,
    pub selected_page: Option<String>,
    pub has_queried: bool,
    pub selected_page_content: Option<Page>,
}

pub enum Page {
    Pokemon(PokemonPage),
}

pub struct PokemonPage {
    pub name: String,
    pub english_name: String,
    pub url: String,
    pub image_url: String,
    pub image_bytes: Option<Vec<u8>>,
    pub stats: Option<Vec<(String, u32)>>,
    pub abilities: Option<Vec<(String, String)>>,
    pub types: Option<Vec<Type>>,
}

impl PokepediaApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for PokepediaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |mut ui| {
            ui.horizontal(|ui| {
                let response = ui.text_edit_singleline(&mut self.search_query);
                let enter_pressed =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Search").clicked() || enter_pressed {
                    self.has_queried = true;
                    match fetch_search_results(&self.search_query) {
                        Ok(titles) => {
                            self.selected_page_content = None;
                            if !titles.is_empty()
                                && titles[0].to_lowercase() == self.search_query.to_lowercase()
                            {
                                self.selected_page = Some(titles[0].clone());
                            } else {
                                self.results = titles;
                                self.error = None;
                            }
                        }
                        Err(e) => {
                            self.results.clear();
                            self.error = Some(e.to_string());
                        }
                    }
                }
            });

            if let Some(page) = &self.selected_page {
                ui.label(format!("Selected page: {}", page));
                self.fill_page(&mut ui);
            }
            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::RED, format!("Error: {}", err));
            } else if self.results.is_empty() && !self.search_query.is_empty() {
                ui.label("No results.");
            } else if self.has_queried {
                ui.label(format!("Found {} results:", self.results.len()));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for title in self.results.clone() {
                        if ui.button(&title).clicked() {
                            self.selected_page_content = None;
                            self.results.clear();
                            self.selected_page = Some(title.clone());
                        }
                    }
                });
            }
        });
    }
}

impl PokepediaApp {
    fn fill_page(&mut self, ui: &mut egui::Ui) {
        if self.selected_page_content.is_none() {
            if let Some(page) = &self.selected_page {
                match fetch_page_content(page) {
                    Ok(content) => {
                        self.selected_page_content = Some(content);
                        ui.ctx().request_repaint();
                    }
                    Err(e) => {
                        self.error = Some(e.to_string());
                    }
                }
            }
        } else {
            match &self.selected_page_content {
                Some(Page::Pokemon(pokemon)) => {
                    show_pokemon_page(ui, pokemon);
                }
                None => (),
            }
        }
    }
}

fn show_pokemon_page(ui: &mut egui::Ui, pokemon: &PokemonPage) {
    ui.heading(format!("{} ({})", &pokemon.name, &pokemon.english_name));
    ui.hyperlink(&pokemon.url);

    // Types
    ui.horizontal(|ui| {
        if let Some(types) = &pokemon.types {
            for type_ in types {
                ui.add(
                    egui::Image::new(type_.type_image_source())
                        .max_width(200.0)
                        .maintain_aspect_ratio(true)
                        .corner_radius(10),
                );
            }
        }
    });

    // Image + Stats
    let mut fittable_image = true;
    let mut image = None;
    let mut available_image = false;
    let stats_width = 300.0;
    if let Some(bytes) = &pokemon.image_bytes {
        let uri = format!("bytes://pokepedia/{}", pokemon.name);
        image = Some(egui::Image::from_bytes(uri, bytes.clone()));
        available_image = true;
    }
    ui.horizontal(|ui| {
        // Stats on the left, constrained to a fixed width
        if let Some(stats) = &pokemon.stats {
            ui.allocate_ui(egui::Vec2::new(stats_width, ui.available_height()), |ui| {
                create_stats_section(ui, stats);
            });
        }

        // Image on the right, sized to fill available height, except if too small
        if available_image {
            let available = ui.available_size();
            if available.x > available.y {
                ui.add(
                    image
                        .clone()
                        .expect("No image there")
                        .fit_to_exact_size(available)
                        .corner_radius(10),
                );
            } else {
                fittable_image = false;
            }
        } else if !pokemon.image_url.is_empty() {
            ui.label(format!(
                "URL trouvée mais image non chargée : {}",
                pokemon.image_url
            ));
        } else {
            ui.label("Image non disponible (URL introuvable).");
        }
    });

    if !fittable_image && available_image {
        ui.add(
            image
                .expect("No image there")
                .max_width(stats_width)
                .maintain_aspect_ratio(true)
                .corner_radius(10),
        );
    }

    // Abilities
    if let Some(abilities) = &pokemon.abilities {
        create_abilities_section(ui, abilities);
    }

    // Type effectiveness table
    let type_table = TypeTable::new();
    if let Some(types) = &pokemon.types
        && !types.is_empty()
    {
        ui.label("Type effectiveness");

        let available_width = ui.available_width();
        let item_width = 100.0;
        let spacing = 8.0;
        let cols = ((available_width / (item_width + spacing)).floor() as usize).max(1);
        let all_types: Vec<_> = Type::ALL.iter().collect();

        egui::Grid::new("type_effectiveness_grid")
            .num_columns(cols)
            .min_col_width(item_width)
            .max_col_width(item_width)
            .spacing([spacing, spacing])
            .show(ui, |ui| {
                for (i, type_) in all_types.iter().enumerate() {
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Image::new(type_.type_image_source())
                                .max_width(100.0)
                                .maintain_aspect_ratio(true)
                                .corner_radius(10),
                        );
                        let effectiveness = type_table.attack(
                            **type_,
                            types[0],
                            if types.len() > 1 {
                                Some(types[1])
                            } else {
                                None
                            },
                        );
                        ui.allocate_ui([item_width, 20.0].into(), |ui| {
                            let fill_color = Effectiveness::color(effectiveness);
                            egui::Frame::new()
                                .fill(fill_color)
                                .corner_radius(20.0)
                                .inner_margin(egui::Margin::symmetric(12, 6))
                                .stroke(egui::Stroke::new(1.0, egui::Color32::BLACK))
                                .show(ui, |ui| {
                                    ui.add(egui::Label::new(
                                        RichText::new(effectiveness.to_string())
                                            .strong()
                                            .size(20.0),
                                    ))
                                });
                        })
                    });

                    if (i + 1) % cols == 0 {
                        ui.allocate_space([ui.available_width(), 0.0].into());
                        ui.end_row();
                    }
                }
            });
    }
}

fn create_stats_section(ui: &mut egui::Ui, stats: &[(String, u32)]) {
    ui.vertical(|ui| {
        ui.label("Stats :");
        for (name, value) in stats {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [160.0, ui.spacing().interact_size.y],
                    egui::Label::new(format!("{}:", name)),
                );
                ui.add_sized(
                    [200.0, ui.spacing().interact_size.y],
                    egui::ProgressBar::new((*value as f32 / 255.0).min(1.0))
                        .fill(threshold_color_stats(*value)),
                );
                ui.add_sized(
                    [30.0, ui.spacing().interact_size.y],
                    egui::Label::new(format!("{}", value)),
                );
            });
        }
    });
}

fn threshold_color_stats(value: u32) -> egui::Color32 {
    if value >= 250 {
        egui::Color32::from_rgb(0, 168, 204)
    } else if value >= 200 {
        egui::Color32::GREEN
    } else if value >= 100 {
        egui::Color32::LIGHT_GREEN
    } else if value >= 80 {
        egui::Color32::YELLOW
    } else if value >= 50 {
        egui::Color32::ORANGE
    } else {
        egui::Color32::RED
    }
}

fn create_abilities_section(ui: &mut egui::Ui, abilities: &[(String, String)]) {
    ui.label("Talents :");
    for (name, description) in abilities {
        ui.label(format!("- {}", name)).on_hover_text(description);
    }
}

fn fetch_page_content(page: &str) -> Result<Page, Box<dyn std::error::Error>> {
    let base_url = format!("https://www.pokepedia.fr/{}", urlencoding::encode(page));
    let response = reqwest::blocking::get(&base_url)?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()).into());
    }
    let html = response.text()?;
    let document = Html::parse_document(&html);

    // Pokemon Image
    let (image_url, image_bytes) = document.image("#mw-content-text > div.mw-content-ltr.mw-parser-output > table.tableaustandard.ficheinfo > tbody > tr:nth-child(2) > td > span > a > img").expect("Image not found");

    // Pokemon English Name
    let english_name = document.text("#mw-content-text > div.mw-content-ltr.mw-parser-output > table.tableaustandard.ficheinfo > tbody > tr:nth-child(4) > td").expect("English name not present");

    // Pokemon Stats
    let stats_names = vec![
        "PV",
        "Attaque",
        "Défense",
        "Attaque Spéciale",
        "Défense Spéciale",
        "Vitesse",
    ];
    let mut stats = Vec::new();
    for i in 0..stats_names.len() {
        let stat_name = stats_names[i];
        let stat_value = document.text(format!(
            "div.mw-heading:has(#Statistiques) ~ div > table > tbody > tr:nth-child({}) > td:nth-child(2)",
            i + 4
        ).as_str()).expect(format!("Failed to retrieve stat {}", stat_name).as_str()).parse::<u32>().unwrap_or(0);
        stats.push((stat_name.to_string(), stat_value));
    }

    // Abilities
    let abilities = Some(
        document
            .texts("div:has(h3:is(#Talents, #Talent)) + ul > li")
            .expect("Couldn't fetch abilities")
            .iter()
            .map(|ability_str| {
                let parts: Vec<&str> = ability_str.splitn(2, ':').collect();
                if parts.len() == 2 {
                    (parts[0].trim().to_string(), parts[1].trim().to_string())
                } else {
                    (ability_str.trim().to_string(), String::new())
                }
            })
            .collect(),
    );

    // Types
    let types = document
        .hrefs("th:has(a[title='Type']) + td a")
        .unwrap_or_default()
        .into_iter()
        .filter_map(|href| {
            let raw = href
                .strip_prefix('/')
                .and_then(|s| s.strip_suffix("_(type)"))?;

            let decoded = urlencoding::decode(raw).ok()?.into_owned();
            Type::from_french_name(&decoded)
        })
        .collect::<Vec<Type>>();

    Ok(Page::Pokemon(PokemonPage {
        name: page.to_string(),
        url: base_url,
        image_url,
        english_name,
        image_bytes: if image_bytes.is_empty() {
            None
        } else {
            Some(image_bytes)
        },
        stats: Some(stats),
        abilities,
        types: Some(types),
    }))
}

fn fetch_search_results(query: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let api_endpoint = format!(
        "https://www.pokepedia.fr/rest.php/v1/search/title?q={}&limit=10",
        urlencoding::encode(query)
    );
    let response = reqwest::blocking::get(&api_endpoint)?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()).into());
    }
    let json: serde_json::Value = response.json()?;
    let titles = json
        .get("pages")
        .and_then(|p| p.as_array())
        .map(|pages| {
            pages
                .iter()
                .filter_map(|p| p.get("title").and_then(|t| t.as_str()).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    Ok(titles)
}

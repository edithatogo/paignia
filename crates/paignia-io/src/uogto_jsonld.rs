//! Deterministic UOGTO JSON-LD annotation export for finite normal-form games.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const UOGTO_CONTEXT_URL: &str = "https://w3id.org/uogto/core#";
pub const PAIGNIA_CONTEXT_URL: &str = "https://github.com/edithatogo/paignia#";
pub const DCTERMS_CONTEXT_URL: &str = "http://purl.org/dc/terms/";

/// Validation or serialization error when exporting UOGTO JSON-LD annotations.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum UogtoExportError {
    #[error("field `{field}` must be non-empty and free of ASCII control characters")]
    InvalidText { field: &'static str },
    #[error("field `{field}` must be a valid absolute IRI")]
    InvalidIri { field: &'static str },
    #[error("normal-form game annotation requires at least two players")]
    TooFewPlayers,
    #[error("duplicate player id `{id}`")]
    DuplicatePlayer { id: String },
    #[error("player `{player_id}` requires at least two actions")]
    TooFewActions { player_id: String },
    #[error("duplicate action id `{action_id}` for player `{player_id}`")]
    DuplicateAction {
        player_id: String,
        action_id: String,
    },
    #[error("JSON serialization failed: {0}")]
    Serialization(String),
}

/// One action belonging to a player in a finite normal-form game annotation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UogtoActionSpec {
    pub id: String,
    pub label: String,
}

/// One player and their finite action set in a normal-form game annotation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UogtoPlayerSpec {
    pub id: String,
    pub label: String,
    pub actions: Vec<UogtoActionSpec>,
}

/// Metadata required to emit a deterministic UOGTO `NormalFormGame` JSON-LD document.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UogtoNormalFormAnnotation {
    pub game_id: String,
    pub title: String,
    pub uogto_version: String,
    pub uogto_revision: String,
    pub epistemic_class: String,
    pub payoff_semantics: String,
    pub players: Vec<UogtoPlayerSpec>,
}

fn validate_text(value: &str, field: &'static str) -> Result<(), UogtoExportError> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err(UogtoExportError::InvalidText { field });
    }
    Ok(())
}

fn validate_iri(value: &str, field: &'static str) -> Result<(), UogtoExportError> {
    if value.is_empty()
        || value.chars().any(|ch| {
            ch.is_whitespace()
                || ch.is_control()
                || matches!(ch, '<' | '>' | '"' | '{' | '}' | '|' | '\\' | '^' | '`')
        })
    {
        return Err(UogtoExportError::InvalidIri { field });
    }
    let Some((scheme, rest)) = value.split_once(':') else {
        return Err(UogtoExportError::InvalidIri { field });
    };
    let mut chars = scheme.chars();
    let valid_scheme = chars.next().is_some_and(|ch| ch.is_ascii_alphabetic())
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'));
    if !valid_scheme || rest.is_empty() {
        return Err(UogtoExportError::InvalidIri { field });
    }
    Ok(())
}

/// Validate and construct a deterministic JSON-LD `Value` for a `uogto:NormalFormGame`.
///
/// Uses the canonical UOGTO namespace (`https://w3id.org/uogto/core#`) and
/// `uogto:hasPlayer` relationship; exporter-specific metadata is placed under
/// the explicit `paignia:` bridge namespace (`https://github.com/edithatogo/paignia#`).
///
/// # Errors
/// Returns [`UogtoExportError`] if any required text field is blank or contains
/// ASCII control characters, any identity field is not a valid absolute IRI,
/// fewer than two players are provided, player IDs repeat, any player has fewer
/// than two actions, or action IDs repeat within a player.
pub fn export_uogto_normal_form_value(
    annotation: &UogtoNormalFormAnnotation,
) -> Result<Value, UogtoExportError> {
    validate_iri(&annotation.game_id, "game_id")?;
    validate_text(&annotation.title, "title")?;
    validate_text(&annotation.uogto_version, "uogto_version")?;
    validate_text(&annotation.uogto_revision, "uogto_revision")?;
    validate_text(&annotation.epistemic_class, "epistemic_class")?;
    validate_text(&annotation.payoff_semantics, "payoff_semantics")?;

    if annotation.players.len() < 2 {
        return Err(UogtoExportError::TooFewPlayers);
    }

    let mut seen_players = BTreeSet::new();
    let mut players_json = Vec::with_capacity(annotation.players.len());
    for player in &annotation.players {
        validate_iri(&player.id, "player.id")?;
        validate_text(&player.label, "player.label")?;
        if !seen_players.insert(player.id.as_str()) {
            return Err(UogtoExportError::DuplicatePlayer {
                id: player.id.clone(),
            });
        }
        if player.actions.len() < 2 {
            return Err(UogtoExportError::TooFewActions {
                player_id: player.id.clone(),
            });
        }

        let mut seen_actions = BTreeSet::new();
        let mut actions_json = Vec::with_capacity(player.actions.len());
        for action in &player.actions {
            validate_iri(&action.id, "action.id")?;
            validate_text(&action.label, "action.label")?;
            if !seen_actions.insert(action.id.as_str()) {
                return Err(UogtoExportError::DuplicateAction {
                    player_id: player.id.clone(),
                    action_id: action.id.clone(),
                });
            }
            let mut action_obj = Map::new();
            action_obj.insert("@id".to_owned(), Value::String(action.id.clone()));
            action_obj.insert("@type".to_owned(), Value::String("uogto:Action".to_owned()));
            action_obj.insert(
                "paignia:label".to_owned(),
                Value::String(action.label.clone()),
            );
            actions_json.push(Value::Object(action_obj));
        }

        let mut player_obj = Map::new();
        player_obj.insert("@id".to_owned(), Value::String(player.id.clone()));
        player_obj.insert("@type".to_owned(), Value::String("uogto:Player".to_owned()));
        player_obj.insert(
            "paignia:label".to_owned(),
            Value::String(player.label.clone()),
        );
        player_obj.insert("paignia:actions".to_owned(), Value::Array(actions_json));
        players_json.push(Value::Object(player_obj));
    }

    let mut context = Map::new();
    context.insert(
        "dcterms".to_owned(),
        Value::String(DCTERMS_CONTEXT_URL.to_owned()),
    );
    context.insert(
        "paignia".to_owned(),
        Value::String(PAIGNIA_CONTEXT_URL.to_owned()),
    );
    context.insert(
        "uogto".to_owned(),
        Value::String(UOGTO_CONTEXT_URL.to_owned()),
    );

    let mut doc = Map::new();
    doc.insert("@context".to_owned(), Value::Object(context));
    doc.insert("@id".to_owned(), Value::String(annotation.game_id.clone()));
    doc.insert(
        "@type".to_owned(),
        Value::String("uogto:NormalFormGame".to_owned()),
    );
    doc.insert(
        "dcterms:title".to_owned(),
        Value::String(annotation.title.clone()),
    );
    doc.insert(
        "paignia:epistemicClass".to_owned(),
        Value::String(annotation.epistemic_class.clone()),
    );
    doc.insert(
        "paignia:payoffSemantics".to_owned(),
        Value::String(annotation.payoff_semantics.clone()),
    );
    doc.insert(
        "paignia:pinnedRevision".to_owned(),
        Value::String(annotation.uogto_revision.clone()),
    );
    doc.insert(
        "paignia:version".to_owned(),
        Value::String(annotation.uogto_version.clone()),
    );
    doc.insert("uogto:hasPlayer".to_owned(), Value::Array(players_json));

    Ok(Value::Object(doc))
}

/// Validate and serialize a deterministic UOGTO `NormalFormGame` JSON-LD string.
///
/// # Errors
/// Returns [`UogtoExportError`] on validation or JSON serialization failure.
pub fn export_uogto_normal_form_json(
    annotation: &UogtoNormalFormAnnotation,
) -> Result<String, UogtoExportError> {
    let value = export_uogto_normal_form_value(annotation)?;
    serde_json::to_string(&value).map_err(|err| UogtoExportError::Serialization(err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand_curie(ctx: &Value, term: &str) -> String {
        let (prefix, local) = term.split_once(':').expect("CURIE has colon");
        let base = ctx[prefix].as_str().expect("prefix in @context");
        format!("{base}{local}")
    }

    fn sample_annotation() -> UogtoNormalFormAnnotation {
        UogtoNormalFormAnnotation {
            game_id: "urn:example:game:cofunding".to_owned(),
            title: "Co-funding Game".to_owned(),
            uogto_version: "0.1.0".to_owned(),
            uogto_revision: "cc0c84201929996580bb4af98774cf2145b224ae".to_owned(),
            epistemic_class: "modelled_scenario".to_owned(),
            payoff_semantics: "interval_bounded_credal_hull".to_owned(),
            players: vec![
                UogtoPlayerSpec {
                    id: "urn:example:game:cofunding:player:row".to_owned(),
                    label: "Government".to_owned(),
                    actions: vec![
                        UogtoActionSpec {
                            id: "urn:example:game:cofunding:row:cofund".to_owned(),
                            label: "cofund".to_owned(),
                        },
                        UogtoActionSpec {
                            id: "urn:example:game:cofunding:row:defer".to_owned(),
                            label: "defer".to_owned(),
                        },
                    ],
                },
                UogtoPlayerSpec {
                    id: "urn:example:game:cofunding:player:col".to_owned(),
                    label: "Carrier".to_owned(),
                    actions: vec![
                        UogtoActionSpec {
                            id: "urn:example:game:cofunding:col:build".to_owned(),
                            label: "build".to_owned(),
                        },
                        UogtoActionSpec {
                            id: "urn:example:game:cofunding:col:hold".to_owned(),
                            label: "hold".to_owned(),
                        },
                    ],
                },
            ],
        }
    }

    #[test]
    fn exports_deterministic_uogto_jsonld_with_canonical_iris() {
        let ann = sample_annotation();
        let first = export_uogto_normal_form_json(&ann).expect("first export");
        let second = export_uogto_normal_form_json(&ann).expect("second export");
        assert_eq!(first, second);

        let parsed: Value = serde_json::from_str(&first).expect("valid json");
        let ctx = &parsed["@context"];
        assert_eq!(
            expand_curie(ctx, parsed["@type"].as_str().expect("type")),
            "https://w3id.org/uogto/core#NormalFormGame"
        );
        assert_eq!(
            expand_curie(ctx, "uogto:hasPlayer"),
            "https://w3id.org/uogto/core#hasPlayer"
        );
        assert_eq!(
            expand_curie(ctx, "paignia:epistemicClass"),
            "https://github.com/edithatogo/paignia#epistemicClass"
        );
        assert_eq!(parsed["@id"], ann.game_id);
        assert_eq!(parsed["uogto:hasPlayer"].as_array().map(Vec::len), Some(2));
        assert!(parsed.get("uogto:players").is_none());
    }

    #[test]
    fn rejects_invalid_text_and_invalid_iris() {
        let mut blank = sample_annotation();
        blank.title = "   ".to_owned();
        assert_eq!(
            export_uogto_normal_form_value(&blank),
            Err(UogtoExportError::InvalidText { field: "title" })
        );

        let mut space_id = sample_annotation();
        space_id.game_id = "urn:example:bad id".to_owned();
        assert_eq!(
            export_uogto_normal_form_value(&space_id),
            Err(UogtoExportError::InvalidIri { field: "game_id" })
        );

        let mut no_scheme = sample_annotation();
        no_scheme.players[0].id = "not-an-iri".to_owned();
        assert_eq!(
            export_uogto_normal_form_value(&no_scheme),
            Err(UogtoExportError::InvalidIri { field: "player.id" })
        );

        let mut ctrl = sample_annotation();
        ctrl.players[0].actions[0].id = "urn:bad\nid".to_owned();
        assert_eq!(
            export_uogto_normal_form_value(&ctrl),
            Err(UogtoExportError::InvalidIri { field: "action.id" })
        );
    }

    #[test]
    fn rejects_too_few_players_duplicates_and_too_few_actions() {
        let mut one_player = sample_annotation();
        one_player.players.pop();
        assert_eq!(
            export_uogto_normal_form_value(&one_player),
            Err(UogtoExportError::TooFewPlayers)
        );

        let mut dup_player = sample_annotation();
        dup_player.players[1].id = dup_player.players[0].id.clone();
        assert!(matches!(
            export_uogto_normal_form_value(&dup_player),
            Err(UogtoExportError::DuplicatePlayer { .. })
        ));

        let mut one_action = sample_annotation();
        one_action.players[0].actions.pop();
        assert!(matches!(
            export_uogto_normal_form_value(&one_action),
            Err(UogtoExportError::TooFewActions { .. })
        ));

        let mut dup_action = sample_annotation();
        dup_action.players[0].actions[1].id = dup_action.players[0].actions[0].id.clone();
        assert!(matches!(
            export_uogto_normal_form_value(&dup_action),
            Err(UogtoExportError::DuplicateAction { .. })
        ));
    }
}

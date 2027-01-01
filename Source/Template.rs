//! # Template: the Element index card for Air
//!
//! ## Contract
//!
//! - `Emoji: &str`: the emoji prefix for Air's index card.
//! - `Template(Model: &Model) -> impl View + use<'_>`: renders `Emoji` followed
//!   by ` [**<Name>**](<URL>)` using `Model.Name` and `Model.URL`.
//! - `MUST` export `Emoji` and `Template` at module scope; `Grammar::Template!`
//!   expands `LibraryAir::Emoji` and `LibraryAir::Template(Model)` by name
//!   (mechanism: macro expansion at compile time).
//!
//! ## Limits
//!
//! - The file is an Element template source scanned by `Maintain`'s
//!   `Grammar::Template!`; it is not part of Air's library crate and is
//!   compiled into Maintain's registry.
//! - It does not validate `Model.Name` or `Model.URL`, and it renders exactly
//!   one Markdown link.
//!
//! Because: each Element owns the shape of its index entry; `Maintain
//! Template` collects this file through `Grammar::Template!`, feeds it the
//! model and writes the index.

/// The emoji this Element's index card leads with.
pub const Emoji: &str = "🪁";

/// Render this Element's index card from `Model`.
pub fn Template(Model: &Model) -> impl View + use<'_> {

	let cx = Cx::new();

	view! {
		(Emoji) " [**" (Model.Name.clone()) "**](" (Model.URL.clone()) ")"
	}
}

use topcoat::{
	context::Cx,
	view::{View, view},
};

use ::TemplateCore::Model::TemplateCoreModelRow as Model;

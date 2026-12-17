//! # Air::Assembly: the Air Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Air: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Air into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

use Backplane::{Backplane as Graph_Type, Connection, Edge, Node};
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Air implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New(
			"Daemon",
			Division::Motion,
			"Invoke",
			"command",
			"status",
		),
		Material::New(
			"HealthCheck",
			Division::Evidence,
			"Verify",
			"probe",
			"verdict",
		),
		Material::New(
			"Metrics",
			Division::Evidence,
			"Measure",
			"sample",
			"series",
		),
		Material::New("Tracing", Division::Evidence, "Explain", "span", "trace"),
		Material::New(
			"Updates",
			Division::Survey,
			"Acquire",
			"channel",
			"artifact",
		),
		Material::New(
			"Authentication",
			Division::Evidence,
			"Verify",
			"credential",
			"identity",
		),
		Material::New("Indexing", Division::Archive, "Index", "tree", "index"),
		Material::New(
			"Plugins",
			Division::Formation,
			"Bind",
			"parts",
			"plugin",
		),
	]
}

/// The Division/Operation address of each material Air implements.
pub fn Addresses() -> Vec<String> {
	Materials().iter().filter_map(|Each| Each.Address()).collect()
}

/// Air's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	let mut Out = Declaration_Type::New("Air");

	for Each in Materials() {
		Out.Material(&Each.Name);
	}

	Out.Require("clock").Require("socket").Provide("daemon");

	Out
}

/// Fold Air's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let mut Nodes = vec![Node::Assembly("Air".to_string())];

	let mut Connections = Vec::new();

	for Each in Materials() {
		Each.Check()?;

		Nodes.push(Node::Material(Each.Name.clone()));

		Connections.push(Connection::New(
			Node::Assembly("Air".to_string()),
			Edge::Uses,
			Node::Material(Each.Name),
		));
	}

	let Declaration = Declaration();

	for Key in &Declaration.Requires {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly("Air".to_string()),
			Edge::Requires,
			Node::Provider(Key.clone()),
		));
	}

	for Key in &Declaration.Provides {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly("Air".to_string()),
			Edge::Provides,
			Node::Provider(Key.clone()),
		));
	}

	let Out = Graph_Type::Fold(Nodes, Connections)
		.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}